//! Markdown-as-source-of-truth memory store: atomic save, load, list, delete.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use time::OffsetDateTime;

use crate::config::paths::Paths;
use crate::domains::memories::frontmatter::{Frontmatter, Kind, References, Relations};
use crate::domains::memories::id::memory_id;
use crate::domains::memories::save_lock::SaveGuard;
use crate::domains::memories::slug::slug_from_body;
use crate::prelude::*;
use crate::utilities::digest::sha256_hex;

/// Caller-supplied inputs for [`MemoryStore::save`]. Grouped into a struct
/// (rather than a growing positional list) so new frontmatter knobs extend
/// one type instead of every call site, and the argument count stays within
/// clippy's `too_many_arguments` budget.
#[derive(Debug, Clone)]
pub struct SaveParams<'a> {
    /// Memory body (markdown). Trailing whitespace is trimmed before hashing.
    pub body: &'a str,
    /// Memory taxonomy kind.
    pub kind: Kind,
    /// Repo the memory belongs to. May be empty.
    pub repo: &'a str,
    /// Tag list (already de-duplicated by the caller).
    pub tags: &'a [String],
    /// Author identifier. May be empty.
    pub author: &'a str,
    /// Quality rating 1..=5.
    pub quality: u8,
    /// Cross-memory relations written verbatim into the frontmatter
    /// (`supersedes` / `conflicts_with` / `derived_from`); materialized as
    /// `edges` rows by `store::memory_row::insert`.
    pub relations: Relations,
    /// Version-anchored code references (`--ref-file` / `--ref-symbol`)
    /// written into the frontmatter and materialized to `edges` + `code_ref`
    /// rows by `store::memory_row::insert`.
    pub references: References,
    /// Creation timestamp. When `None`, [`MemoryStore::save`] stamps
    /// `now_utc()`. A re-save of an existing id must pass the prior file's
    /// value ([`MemoryStore::prior`]) so a replay never moves a memory's
    /// creation instant forward; `memories::save` does, `save` itself never
    /// looks it up.
    pub created: Option<OffsetDateTime>,
}

impl<'a> SaveParams<'a> {
    /// Minimal params: `body` + `kind` with empty repo/tags/author, default
    /// quality 3, and no relations. Test fixtures and simple callers extend
    /// via struct update syntax.
    pub fn new(body: &'a str, kind: Kind) -> Self {
        Self {
            body,
            kind,
            repo: "",
            tags: &[],
            author: "",
            quality: 3,
            relations: Relations::default(),
            references: References::default(),
            created: None,
        }
    }
}

/// One memory loaded from disk: parsed frontmatter, body string, the path
/// it lives at on disk, and the slug derived from the body.
#[derive(Debug, Clone)]
pub struct MemoryRecord {
    /// Parsed YAML frontmatter block.
    pub frontmatter: Frontmatter,
    /// Markdown body (frontmatter stripped).
    pub body: String,
    /// Absolute path to the memory file on disk.
    pub path: PathBuf,
    /// Filename-safe slug derived from the body's first non-empty line.
    /// Cached on the record so callers (notably the SQLite mirror in
    /// `cli::save`) don't recompute it from `body` after `save` already
    /// did the work.
    pub slug: String,
}

/// Filesystem-backed CRUD over `memories/{id}-{slug}.md`. Cheap to clone:
/// only `Paths` plus a small per-instance id→path cache populated on the
/// fly by `load` and `delete`. The cache is per-clone (not shared) — each
/// clone re-warms on first lookup, so cloning never leaks stale entries.
#[derive(Debug)]
pub struct MemoryStore {
    /// `pub(super)` for [`super::store_trash`], the other half of this same
    /// store's markdown tree — not for the domain at large.
    pub(super) paths: Paths,
    /// Memoised mapping from `frontmatter.id` to the on-disk path. Populated
    /// lazily by `find_by_id` on its first cache miss; entries persist for
    /// the lifetime of this `MemoryStore`. `save` does *not* update the
    /// cache (interior mutability would force a heavier API change for
    /// little benefit) — the next `load` for that id walks `read_dir`
    /// once and warms the cache. `delete` evicts the id when it moves the
    /// file into `.trash/`.
    /// `pub(super)` for the same reason as [`Self::paths`].
    pub(super) id_to_path: RefCell<HashMap<String, PathBuf>>,
}

impl Clone for MemoryStore {
    fn clone(&self) -> Self {
        // Don't carry the cache across clones — each clone re-warms on
        // demand so concurrent users never see a stale entry recorded by a
        // sibling clone.
        Self {
            paths: self.paths.clone(),
            id_to_path: RefCell::new(HashMap::new()),
        }
    }
}

impl MemoryStore {
    /// Construct a fresh store rooted at `paths`. The id→path cache starts
    /// empty and is populated lazily by `find_by_id`.
    pub fn new(paths: Paths) -> Self {
        Self {
            paths,
            id_to_path: RefCell::new(HashMap::new()),
        }
    }

    /// Where [`save`](Self::save) will place `body`'s markdown.
    ///
    /// Derived from the body alone — the content-addressed id and the slug —
    /// so a caller can record what it is about to write BEFORE the write
    /// happens. `save` uses this same function, which is the point: a write
    /// intent that named a different path than the file that landed would
    /// send recovery looking in the wrong place.
    #[must_use]
    pub fn planned_path(&self, body: &str) -> PathBuf {
        let id = memory_id(body);
        let slug = slug_from_body(body);
        self.paths.memories_dir().join(format!("{id}-{slug}.md"))
    }

    /// Save a memory atomically: write to `.{id}.tmp`, then rename to
    /// `{id}-{slug}.md`. On any failure between staging and rename, the tmp
    /// file is removed so no orphaned `.tmp` files are left behind (both
    /// `fs::write` and `fs::rename` failure paths trigger cleanup).
    ///
    /// The id is content-derived, so a same-body re-save lands on the same
    /// filename and overwrites it: this is the idempotent replay
    /// `memories::save` promises. The three replay rules — refuse a same-id
    /// different-body collision, carry the prior `created`, report
    /// `created: bool` — are the caller's, over [`MemoryStore::prior`].
    ///
    /// `guard` (#256, B-6) is compiler-checked proof the caller holds
    /// `memory-save.lock`, so forgetting to acquire one is a compile error.
    pub fn save(&self, guard: &SaveGuard, p: SaveParams<'_>) -> Result<MemoryRecord> {
        let body = p.body;
        let id = memory_id(body);
        let slug = slug_from_body(body);
        let final_path = self.planned_path(body);
        let tmp_path = self.paths.memories_dir().join(format!(".{id}.tmp"));

        let content_hash = sha256_hex(body.trim_end().as_bytes());
        let fm = Frontmatter {
            id: id.clone(),
            kind: p.kind,
            repo: p.repo.to_string(),
            tags: p.tags.to_vec(),
            author: p.author.to_string(),
            created: p.created.unwrap_or_else(OffsetDateTime::now_utc),
            quality: p.quality,
            schema: 1,
            content_hash,
            references: p.references,
            relations: p.relations,
        };

        let rendered = fm.render(body.trim_end())?;
        write_atomic(&tmp_path, &final_path, &rendered)?;
        // A re-save of a deleted body brings its id back to life: the stale
        // `.trash/` copy would otherwise keep shadowing it in the trash
        // listing (and gc accounting) even though the memory is live again.
        self.purge_trash_copy(guard, &id);

        // Warm the cache so a follow-up `load` for the same id hits without
        // a `read_dir` scan.
        self.id_to_path.borrow_mut().insert(id, final_path.clone());

        Ok(MemoryRecord {
            frontmatter: fm,
            body: body.trim_end().to_string(),
            path: final_path,
            slug,
        })
    }

    /// Load a memory by id. Returns `Error::NotFound` when no file matches.
    pub fn load(&self, id: &str) -> Result<MemoryRecord> {
        let path = self.find_by_id(id)?;
        let raw = fs::read_to_string(&path)?;
        let (fm, body) = Frontmatter::split(&raw)?;
        let slug = slug_from_body(&body);
        Ok(MemoryRecord {
            frontmatter: fm,
            body,
            path,
            slug,
        })
    }

    /// Rewrite an already-loaded record in place: re-render its frontmatter +
    /// body and atomically replace the file at `record.path` (stage to
    /// `.{id}.tmp`, then rename), exactly as [`MemoryStore::save`] writes a
    /// new one.
    ///
    /// The filename is `{id}-{slug}.md` and both halves derive from the body,
    /// so a metadata-only edit (`PATCH /api/v1/memories/{id}`, the
    /// reference-refresh re-pin) keeps the same path — this never renames and
    /// never re-derives the id. A caller changing the *body* must go through
    /// `save` instead, which mints the new content-derived id.
    pub fn rewrite(&self, _guard: &SaveGuard, record: &MemoryRecord) -> Result<()> {
        let tmp_path = self
            .paths
            .memories_dir()
            .join(format!(".{}.tmp", record.frontmatter.id));
        let rendered = record.frontmatter.render(record.body.trim_end())?;
        write_atomic(&tmp_path, &record.path, &rendered)
    }

    /// Enumerate every saved memory under `memories/`. Skips hidden files
    /// (e.g. `.{id}.tmp`) and the `.trash/` directory. A single unreadable or
    /// malformed `.md` file is logged and skipped rather than aborting the
    /// whole listing. Results are sorted by `frontmatter.created` descending,
    /// with `frontmatter.id` ascending as a tie-breaker, so output is
    /// deterministic regardless of filesystem iteration order.
    pub fn list(&self) -> Result<Vec<MemoryRecord>> {
        Ok(self.list_counting_skipped()?.0)
    }

    /// [`Self::list`], plus how many `.md` files were skipped as unreadable
    /// or unparsable, so a caller that rebuilds from disk can say so.
    pub fn list_counting_skipped(&self) -> Result<(Vec<MemoryRecord>, usize)> {
        let mut skipped = 0;
        let mut out = Vec::new();
        for entry in fs::read_dir(self.paths.memories_dir())? {
            let entry = entry?;
            let name = entry.file_name().into_string().unwrap_or_default();
            let is_md = std::path::Path::new(&name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
            if !is_md || name.starts_with('.') {
                continue;
            }
            let raw = match fs::read_to_string(entry.path()) {
                Ok(s) => s,
                Err(e) => {
                    tracing::warn!("memory load skipped: {} ({})", entry.path().display(), e);
                    skipped += 1;
                    continue;
                }
            };
            match Frontmatter::split(&raw) {
                Ok((fm, body)) => {
                    let slug = slug_from_body(&body);
                    out.push(MemoryRecord {
                        frontmatter: fm,
                        body,
                        path: entry.path(),
                        slug,
                    });
                }
                Err(e) => {
                    tracing::warn!("memory parse skipped: {} ({})", entry.path().display(), e);
                    skipped += 1;
                }
            }
        }
        out.sort_by(|a, b| {
            b.frontmatter
                .created
                .cmp(&a.frontmatter.created)
                .then_with(|| a.frontmatter.id.cmp(&b.frontmatter.id))
        });
        Ok((out, skipped))
    }

    /// Look up the on-disk path for `id`. Cache-first: hits return without
    /// touching the filesystem; misses fall back to a `read_dir` scan and
    /// insert the resolved entry so subsequent lookups are O(1). A missing
    /// `memories/` directory surfaces as the scan's `Error::Io(NotFound)`.
    /// `pub(crate)` for [`MemoryStore::prior`]'s live-tree probe.
    pub(crate) fn find_by_id(&self, id: &str) -> Result<PathBuf> {
        if let Some(p) = self.id_to_path.borrow().get(id) {
            // Cache hit. We don't re-validate that the file still exists on
            // disk — `delete` evicts entries and `load`'s subsequent
            // `read_to_string` surfaces any external removal as `io::Error`.
            return Ok(p.clone());
        }
        let prefix = format!("{id}-");
        for entry in fs::read_dir(self.paths.memories_dir())? {
            let entry = entry?;
            let name = entry.file_name().into_string().unwrap_or_default();
            if matches_prefix(&name, &prefix) {
                let path = entry.path();
                self.id_to_path
                    .borrow_mut()
                    .insert(id.to_string(), path.clone());
                return Ok(path);
            }
        }
        Err(Error::NotFound(id.to_string()))
    }
}

/// Whether directory entry `name` is the markdown file behind a memory id,
/// given that id's `{id}-` filename prefix. Shared by the live lookup
/// ([`MemoryStore::find_by_id`]) and the trash lookup
/// ([`MemoryStore::find_in_trash`]) so the two cannot disagree on what counts
/// as a memory file.
pub(super) fn matches_prefix(name: &str, prefix: &str) -> bool {
    let is_md = Path::new(name)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
    is_md && name.starts_with(prefix)
}

/// Set `path`'s mtime to now. `fs::rename` keeps the original mtime, but the
/// trash readers (`maintenance::gc::sweep_trash`, `trash::days_until_gc`) treat
/// a trashed file's mtime as its deletion instant — without this stamp a
/// memory last written 45 days ago and deleted today would be reaped by the
/// next gc under a 30-day window, with no undo window at all. Best-effort:
/// the move is the delete, so a failed stamp is logged, not fatal.
pub(super) fn stamp_deleted_now(path: &Path) {
    let stamped = fs::File::options()
        .write(true)
        .open(path)
        .and_then(|f| f.set_modified(SystemTime::now()));
    if let Err(e) = stamped {
        tracing::warn!(
            path = %path.display(),
            error = %e,
            "could not stamp the trashed file's mtime; gc retention counts from its last write"
        );
    }
}

/// Stage `contents` at `tmp_path`, then durably rename it onto `final_path`
/// (fsync of file and directory). On failure the staged file is removed, so no
/// orphaned `.tmp` is left behind. The one write path shared by [`MemoryStore::save`] (new file)
/// and [`MemoryStore::rewrite`] (in-place replacement).
fn write_atomic(tmp_path: &Path, final_path: &Path, contents: &str) -> Result<()> {
    crate::utilities::durable_write::write_durable(tmp_path, final_path, contents.as_bytes())
}

#[cfg(test)]
#[path = "tests/store.rs"]
mod tests;
