//! Push local sync-log entries to the platform.
//!
//! Each entry must resolve to the platform's approved canonical GitHub
//! identity through its exact canonical label, an administrator-confirmed
//! mapping, or an unambiguous indexed checkout. The wire binds each memory id
//! to that identity without changing local frontmatter. `skip_repos` and the
//! secret scanner can withhold entries further.

use std::collections::BTreeMap;

use time::OffsetDateTime;
use time::format_description::well_known::Iso8601;

use crate::config::Paths;
use crate::domains::memories::MemoryStore;
use crate::domains::sync::drain::transport::{Answer, Transport};
use crate::domains::sync::exchange::changes::enrich_record;
use crate::domains::sync::exchange::{
    ImportEntry, ImportItemResult, ImportResponse, ImportStatus, SyncOp,
};
use crate::domains::sync::redact;
use crate::domains::sync::repository_policy::RepositoryPolicy;
use crate::domains::sync::skip_repos::SkipMatcher;
use crate::prelude::*;
use crate::store::sync_exchange::ExchangeKey;
use crate::store::{Connection, memory_repository, sync_binding, sync_log, sync_state};

const MAX_BATCH: usize = 500;

/// Counters surfaced by `comemory sync --status` and returned from push.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct PushStats {
    /// Entries accepted by the platform in this run.
    pub pushed: u32,
    /// Skipped — label matched `[sync] skip_repos`.
    pub skipped_config: u32,
    /// Withheld because no approved canonical GitHub identity could be
    /// established for the memory's local repository label.
    pub blocked_repo: u32,
    /// Blocked — secret rule hit without override.
    pub blocked_secrets: u32,
    /// Rejected by the platform allowlist gate (`repo_not_allowed`). A reject
    /// stops the push before its cursor advances.
    pub rejected_repo: u32,
    /// Refused by the platform as `invalid`, `id_collision` or
    /// `secret_detected`: counted and logged, not retried — only a new edit
    /// of that memory logs a new entry that can succeed.
    pub refused: u32,
    /// Highest local seq included in a successful batch.
    pub last_pushed_seq: i64,
    /// Highest local seq this run has read past: batches sent, and batches
    /// that offered nothing. The next batch reads above it, so a run moves on
    /// even where the stored cursor does not.
    #[serde(skip)]
    pub scanned_seq: i64,
}

/// Everything a legacy push batch sends through.
pub struct Wire<'a> {
    /// Legacy calls (managed when the origin is).
    pub transport: &'a Transport,
    /// The session key.
    pub key: &'a ExchangeKey,
    /// The session's policy.
    pub policy: &'a RepositoryPolicy,
    /// `[sync] skip_repos`.
    pub skip: &'a SkipMatcher,
}

/// Push one batch of local-origin log entries above `pushed_seq`; whether
/// the cursor moved (`false` once the log is drained).
///
/// # Errors
/// Propagates store and markdown failures, and a batch the upstream refused
/// under repository policy; the transport failure is the inner `Err`.
pub fn batch(
    paths: &Paths,
    conn: &mut Connection,
    wire: &Wire<'_>,
    stats: &mut PushStats,
) -> Result<Answer<bool>> {
    let workspace_id = wire.key.workspace_id.as_str();
    sync_state::ensure(conn, workspace_id, &wire.key.api_url)?;
    let row = sync_state::get(conn, workspace_id)?
        .ok_or_else(|| Error::Other("sync_state missing after ensure".into()))?;
    let since = row.pushed_seq.max(stats.scanned_seq);
    let rows = sync_log::local_entries_since(conn, since, MAX_BATCH)?;
    let Some(high) = rows.last().map(|r| r.seq) else {
        return Ok(Ok(false));
    };
    let store = MemoryStore::new(paths.clone());
    let mut entries: Vec<ImportEntry> = Vec::new();
    let mut repositories = BTreeMap::new();
    for log_row in rows {
        if let Some((entry, repository)) = build_import_entry(&store, conn, &log_row, wire, stats)?
        {
            repositories.insert(entry.id.clone(), repository);
            entries.push(entry);
        }
    }
    if entries.is_empty() {
        // The legacy rule: a batch that offers nothing moves the stored
        // cursor only while nothing has been pushed this run, so withheld
        // rows after a push are read again by the next run.
        stats.scanned_seq = high;
        if stats.pushed == 0 {
            sync_state::set_pushed(conn, workspace_id, high, &now_iso()?)?;
        }
        return Ok(Ok(true));
    }
    if let Err(failure) = send(wire, row.pulled_seq, (&entries, &repositories), high, stats)? {
        return Ok(Err(failure));
    }
    stats.scanned_seq = high;
    sync_state::set_pushed(conn, workspace_id, stats.last_pushed_seq, &now_iso()?)?;
    Ok(Ok(true))
}

/// The import body. The managed wire adds the canonical repository each
/// memory id is bound to; an unmanaged engine's import denies unknown fields,
/// so it never sees one.
#[derive(serde::Serialize)]
struct WireImportRequest<'a> {
    cursor: i64,
    entries: &'a [ImportEntry],
    #[serde(skip_serializing_if = "Option::is_none")]
    repositories: Option<&'a BTreeMap<String, String>>,
}

/// Send one batch's entries and fold the answer into `stats`; the transport
/// failure is the inner `Err`.
fn send(
    wire: &Wire<'_>,
    pulled_seq: i64,
    (entries, repositories): (&[ImportEntry], &BTreeMap<String, String>),
    high: i64,
    stats: &mut PushStats,
) -> Result<Answer<()>> {
    let body = WireImportRequest {
        cursor: pulled_seq,
        entries,
        repositories: wire.transport.is_managed().then_some(repositories),
    };
    match wire
        .transport
        .retrying(|t| t.post::<ImportResponse, _>("/v1/sync/import", &body))
    {
        Ok(response) => {
            apply_response(&response, high, stats)?;
            Ok(Ok(()))
        }
        Err(failure) => Ok(Err(failure)),
    }
}

fn apply_response(resp: &ImportResponse, batch_high_seq: i64, stats: &mut PushStats) -> Result<()> {
    let accepted = with_status(
        resp,
        &[
            ImportStatus::Accepted,
            ImportStatus::Exists,
            ImportStatus::Deleted,
        ],
    )
    .count();
    let rejected = with_status(resp, &[ImportStatus::RepoNotAllowed]).collect::<Vec<_>>();
    let rejected_count = u32::try_from(rejected.len())
        .map_err(|_| Error::Other("repository rejection count exceeds u32".into()))?;
    stats.rejected_repo = stats.rejected_repo.saturating_add(rejected_count);
    // `Stale` (the server holds a newer tombstone) is dropped, as pull does.
    // A permanent refusal must not block every later entry, so it is counted
    // and named instead of silently passed.
    for refused in with_status(
        resp,
        &[
            ImportStatus::Invalid,
            ImportStatus::IdCollision,
            ImportStatus::SecretDetected,
        ],
    ) {
        tracing::warn!(
            id = %refused.id,
            status = ?refused.status,
            reason = refused.reason.as_deref().unwrap_or("no reason given"),
            "platform refused memory entry; it will not sync until edited"
        );
        stats.refused = stats.refused.saturating_add(1);
    }
    if let Some(first) = rejected.first() {
        return Err(Error::Other(format!(
            "platform rejected {rejected_count} memory entries under repository policy (first: {})",
            first.id
        )));
    }
    let accepted = u32::try_from(accepted)
        .map_err(|_| Error::Other("accepted import count exceeds u32".into()))?;
    stats.pushed = stats.pushed.saturating_add(accepted);
    stats.last_pushed_seq = batch_high_seq;
    Ok(())
}

/// The results of `resp` whose status is one of `statuses`.
fn with_status<'a>(
    resp: &'a ImportResponse,
    statuses: &'a [ImportStatus],
) -> impl Iterator<Item = &'a ImportItemResult> + 'a {
    resp.results
        .iter()
        .filter(move |result| statuses.contains(&result.status))
}

fn build_import_entry(
    store: &MemoryStore,
    conn: &Connection,
    log_row: &sync_log::SyncLogRow,
    wire: &Wire<'_>,
    stats: &mut PushStats,
) -> Result<Option<(ImportEntry, String)>> {
    let label = memory_repository::label(conn, &log_row.memory_id)?.unwrap_or_default();
    if wire.skip.is_skipped(&label) {
        stats.skipped_config += 1;
        return Ok(None);
    }
    let Some(repository) = wire.policy.memory_repository(&label).map(str::to_owned) else {
        stats.blocked_repo += 1;
        return Ok(None);
    };
    if log_row.op != SyncOp::Tombstone {
        let loaded = match store.load(&log_row.memory_id) {
            Ok(rec) => Some(rec),
            Err(Error::NotFound(_)) => None,
            Err(e) => return Err(e),
        };
        if matches!(log_row.op, SyncOp::Upsert | SyncOp::Restore)
            && let Some(rec) = loaded.as_ref()
            && redact::scan_record_with_override(
                conn,
                &log_row.memory_id,
                &rec.body,
                &(
                    &rec.frontmatter.tags,
                    &rec.frontmatter.references,
                    &rec.frontmatter.relations,
                ),
            )?
            .is_some()
        {
            stats.blocked_secrets += 1;
            return Ok(None);
        }
    }
    sync_binding::bind_first(conn, &log_row.memory_id, &wire.key.workspace_id)?;
    let record = match log_row.op {
        SyncOp::Tombstone => None,
        SyncOp::Upsert | SyncOp::Restore => enrich_record(store, conn, &log_row.memory_id)?,
    };
    Ok(Some((
        ImportEntry {
            op: log_row.op,
            id: log_row.memory_id.clone(),
            content_hash: log_row.content_hash.clone(),
            at: log_row.at.clone(),
            record,
        },
        repository,
    )))
}

fn now_iso() -> Result<String> {
    OffsetDateTime::now_utc()
        .format(&Iso8601::DEFAULT)
        .map_err(|e| Error::Other(format!("timestamp: {e}")))
}

#[cfg(test)]
#[path = "tests/push.rs"]
mod tests;
