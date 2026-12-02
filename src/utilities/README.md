# `utilities/`

**What belongs here:** transport-neutral shared primitives — anything a
capability, `cli`, and `serve` may all need, with exactly one implementation
each. One concern per file, named after it, so a caller reaches the concern
directly instead of through a technical-layer barrel. Created by
[#166](https://github.com/Falconiere/comemory/issues/166) as part of the
[domain-first migration](../../docs/designs/2026-09-17-domain-first-migration.md).

**What does NOT belong here:** anything owned by one capability, and anything
that belongs to a delivery adapter. Nothing in this folder may import `cli`,
`serve`, or `output`: clap argument structs, stdin/stdout handling, JSON/TTY
emission, and HTTP status/envelope mapping all stay in delivery, and a
command's result model stays with the capability that produces it.

Four helpers still name a capability-owned *type* whose owner is deliberately
not moving here — `id_list` delegates memory-id policy to
`memory::id::is_valid_memory_id`, `when` returns `retrieval::scope::TimeScope`
and formats bounds through `store::memory_row`, and `ref_args` builds
`memory::References` from `git_utils` lookups. Those owners move under
`domains::` in #167/#169/#171; the direction (shared → capability) stays legal
for a shared utility under the final tree.

Two files here reach into a capability and are declared for it in
`scripts/architecture-policy.json`'s `shared_domain_dependencies` (#178):
`id_list` validates a memory id through `domains::memories::id`, and
`ref_args` resolves blob OIDs through `domains::code::git_utils` and produces
`domains::memories::{Ref, References}` — the parsed value *is* a memories
model. Anything not on that list is a gate failure (`shared layer
dependency`), so a new one cannot appear unnoticed.

## Contents

One line per file, named after its primary item:

| File | Primary item | Owns |
| --- | --- | --- |
| `activity.rs` | `Origin`, `Outcome`, `record`, `finish`, `source`, `command` | The activity feed's writer: who ran a command, the command vocabulary shared with `RouteEntry::command`, and the best-effort insert every instrumented core calls when it finishes — warns and returns on any failure, exactly as `retrieval::pipeline::log_retrieval` does. `finish` is that insert wrapped around a core `Result` |
| `blocking.rs` | `run_blocking` | Run a closure on the blocking-thread-pool, flattening a task panic into `crate::Error`; the connection-lock bridge `serve` and `mcp` both call so a guard never crosses an `.await` |
| `canonical_json.rs` | `to_bytes`, `bytes_and_digest`, `digest_of` | Sorted-key JSON encoding and its SHA-256 digest — the one form a replicated payload is hashed and stored under, so two machines that build the same payload in different key orders agree on its digest |
| `context.rs` | `Ctx` | The execution context every command core runs against: `Paths` + `Config` plus a borrowed or lazily opened connection, so conn-free commands never touch the database and a job worker gets exactly one connection |
| `dated_id.rs` | `dated_id` | The shared `<prefix>-<yyyymmdd>-<8hex>` id shape, minted and validated in one place, so the `q-` retrieval query id and the `o-` observation id keep one form |
| `digest.rs` | `sha256_hex` | SHA-256 hex digests and `is_lower_hex`, the shape check the memory-id and query-id contracts share |
| `embed.rs` | `embed_query` | The `COMEMORY_EMBED_CMD` shell-out, bounded by a 120-second whole-invocation deadline, concurrent pipes, 1 MiB stdout and 4 KiB stderr capture, process-group cleanup, parsing the child's JSON payload through `embedding_input` |
| `embedding_input.rs` | `parse_payload` | Pure decoding of a `--vector` CSV list and a `{"embedding":[..]}` JSON payload — no process I/O |
| `error_code.rs` | `classify` | The transport-neutral `Error → (code, Class)` mapping: the code words and classes `serve::envelope::status_and_code` emits today, extracted so `serve` (`Class → StatusCode`) and `mcp` (`Class → tool-level error`, `Internal` excepted) share one exhaustive match; `classify_project` is its nested arm for the twenty-two project codes |
| `exit_code.rs` | `exit_code` | The sysexits code `main.rs` exits with for a returned `Error` (moved out of `main.rs` so it is testable); a project refusal's code follows its `Class` through `exit_for_class` |
| `fetch.rs` | `download` | `curl` (falling back to `wget`) release-asset HTTP for `comemory upgrade`: `download`, `final_url`; no in-process TLS stack |
| `file_lock.rs` | `FileLock` | Exclusive advisory lock over a sibling lock file, held by the source registry's read-modify-write cycle, by `store::migrate`'s preflight snapshot, and by the sync pass (`sync.lock`); `try_acquire` answers "already held" without waiting, for the `--action auto` queue slot |
| `http_error.rs` | `map_reqwest` | Outbound `reqwest` transport errors mapped into `crate::Error` with the source chain preserved |
| `id_list.rs` | `csv_unique` | Comma-separated flag values split, trimmed, de-duplicated in first-mention order, plus the memory-id and symbol-id list parsers built on it |
| `ordered_details.rs` | `OrderedDetails` | An error `details` object serialized in insertion order, so a project refusal's bytes match the platform's without enabling `serde_json`'s `preserve_order` crate-wide |
| `pagination.rs` | `Page` | The requested `PageWindow`, the generic `{items, limit, offset, total, has_more}` envelope, the retrieval `PageMeta` cursor, and the `page_window` / `page_meta` builders — the single home of the `limit == 0` means "all" rule |
| `platform_envelope.rs` | `parse_data` | The platform `{ok, data, error}` body shared by capture and sync. Each caller keeps its own HTTP status policy |
| `path_containment.rs` | `resolve_within` | Canonicalize-and-contain checks: `resolve_within` for a repo-relative `file:<repo>:<path>` id and `contain_abs` for a caller-supplied absolute path; both reject `..`, absolute, NUL, and symlink escapes |
| `durable_write.rs` | `write_durable` | Replace a file durably: write and fsync a staged temp file, rename it over the target, fsync the parent directory; the staged file is removed on failure. Shared by memory saves and the Claude settings hook rewrite |
| `private_file.rs` | `write_atomically` | A file only its owner can read (`0600`), written to a sibling temp file and renamed over the target, so a reader sees the old file or the whole new one and a failed write leaves no partial file; used for project transfer bundles |
| `progress.rs` | `ProgressSink` | The progress / cancellation contract a long-running walk reports through and a job worker consumes |
| `project_body.rs` | `body` | A raw project request body (or, via `from_value`, a parsed one) as its core request; every malformed input a schema-edge `400 invalid_request` naming its field (`body must be an object`, `<field> is required\|invalid`). Shared by the HTTP routes and `project proposal submit` |
| `project_error.rs` | `ProjectError` | The twenty-two project refusal codes shared with the platform's `project-errors.ts`: its messages, its ordered `details`, and `RequestEdge` (one `invalid_request` code, `400` at the schema edge and `422` for an invariant) |
| `query_id.rs` | `generate_query_id` | The `q-<yyyymmdd>-<8hex>` retrieval-log id: mint and validate, kept out of the learning capability so retrieval does not depend on it |
| `repo_root.rs` | `resolve_root` | Resolve a `file:<repo>:<path>` node id to an absolute file on disk, and the `RootOverrides` map a caller may layer over the stored `repo_marker` roots — the one repository resolver `cli`, `serve`, `retrieval::code_ref_fetch` and `domains::memories::refresh_refs` share |
| `ref_args.rs` | `collect` | The `--ref-file` / `--ref-symbol` values qualified, rewritten repo-root-relative, and anchored to the HEAD blob into a `References` block |
| `simhash.rs` | `simhash64` | 64-bit SimHash, Hamming distance, and the `NEAR_DUP_HAMMING` near-duplicate radius |
| `shared_text.rs` | `for_share`, `label_for_share`, `Shared` | The free-text policy for anything shared with another machine (#254): a secret-rule match anywhere in the raw text withholds the field — a query entirely, a caller label by dropping it — and absolute machine paths in what may leave become `<path>`. Never logs the value |
| `telemetry.rs` | `PROV_MANUAL` | The persisted vocabularies: `retrieval_log.source`, `feedback_events.target_kind`, the four `provenance` values, and the two auto-reinforcement sentinel query ids |
| `uuid.rs` | `new_v4` | Version-4 UUID minting from the shared `/dev/urandom` helper, and `canonical`, the case-insensitive 8-4-4-4-12 check that lowercases a client-supplied id |
| `vector_stdin.rs` | `read_optional` | Acquiring a caller-supplied vector from the flag pair and process stdin, under the 8 MiB payload cap — the only file here that reads stdin |
| `when.rs` | `parse_when` | `--since` / `--until` / `--as-of` value parsing, including the bare-date day-edge expansion. Building the window from three parsed instants is `domains::retrieval::scope::scope_from_flags` — `TimeScope` is the retrieval capability's, and a shared module must not reach into one (#178) |

`src/lib.rs` re-exports `embed`, `fetch`, `http_error` and `simhash` at the
crate root so `comemory::<name>` keeps resolving for external consumers; in-crate
code names `crate::utilities::<name>` directly.

Colocated unit tests live in `tests/` beside this file and are reached through
each module's `#[path]` bridge.
