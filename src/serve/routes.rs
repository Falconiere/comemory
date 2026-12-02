//! The versioned `/api/v1` REST surface: one file per resource, merged by
//! this module's route [`table`] (source of truth for the read-only gate's
//! `mutating` flag and `GET /commands`, both later steps) and `v1_router`
//! assembly. Also owns the handler-layer helpers every resource reuses:
//! [`query_response`] (borrow the shared context and envelope a query result,
//! running it — and the connection lock it takes — on a blocking-pool thread
//! via [`crate::utilities::blocking::run_blocking`], never across an `.await`),
//! [`respond`] (envelope the result), and [`guard_mutating`] (the
//! read-only/write-permit gate every mutating route calls first).

use std::sync::Arc;
use std::time::Instant;

use axum::Router;
use axum::extract::State;
use axum::response::Response;
use axum::routing::get;
use serde::Serialize;
use serde_json::json;
use tokio::sync::OwnedSemaphorePermit;

use crate::prelude::*;
use crate::serve::AppState;
use crate::serve::envelope::Envelope;
use crate::serve::jobs::JobId;
use crate::serve::routes::mutate_response::with_ctx;
use crate::utilities::blocking::run_blocking;
use crate::utilities::context::Ctx;

/// `GET /activity` — the recorded-command feed.
pub mod activity;
/// `GET /activity/events` — the feed as an SSE stream.
pub mod activity_stream;
/// `GET|POST /code/search`.
pub mod code;
/// Selected-folder embedding jobs.
pub mod embedding;
/// `GET|POST /find`.
pub mod find;
/// `GET /graph`, `GET /edges`.
pub mod graph;
/// `GET|POST /hooks`.
pub mod hooks;
/// `GET /jobs`, `GET /jobs/{id}`, `GET /jobs/{id}/events` (SSE).
pub mod jobs;
/// `POST /eval`, `POST /tune`, `POST /bandit`.
pub mod learning;
/// `GET /doctor`, `GET /consolidate`, `GET /prune`.
pub mod maint;
/// `GET /memories`, `GET /memories/{id}`, `GET|POST /memories/search`.
pub mod memories;
/// `GET /completions`, `GET /commands`.
pub mod meta;
/// The shared tail of every mutating handler: gates, write permit, blocking
/// run, envelope.
pub mod mutate_response;
/// `GET /repos`.
pub mod repos;
/// `GET /sources`.
pub mod sources;
/// `GET /stats`.
pub mod stats;

// Console-api spec (2026-09-01) resources.

/// `GET|PUT /config/retrieval`.
pub mod config;
/// `GET /graph/nodes*`, `GET /graph/snapshot`, `POST /graph/recompute`.
pub mod graph_nodes;
/// `GET|POST /index/runs`.
pub mod index_runs;
/// `GET /learning/*`, `POST /learning/evals`, proposals,
/// `GET /learning/recall-status`.
pub mod learning_console;
/// `GET|POST|PATCH /memory-stores*`.
pub mod memory_stores;
/// `GET /overview`, `GET /overview/eval-series`.
pub mod overview;
/// `GET /projects/{id}/activity` (`domains::projects::activity_page`).
pub mod project_activity;
/// `POST|GET /projects/{id}/evidence` (`domains::projects::evidence_add`,
/// `evidence_page`).
pub mod project_evidence;
/// `POST /projects/{id}/{archive,restore,pause,resume}`
/// (`domains::projects::lifecycle`).
pub mod project_lifecycle;
/// `POST|GET /projects/{id}/proposals[/{proposalId}]` (`domains::projects`).
pub mod project_proposals;
/// Raw project request bodies and queries parsed into core requests, every
/// malformed input a `400 invalid_request` naming its field.
pub mod project_request;
/// `POST|GET /projects`, `GET /projects/{id}` (`domains::projects`).
pub mod projects;
/// `POST /repos`, `PATCH|DELETE /repos/{name}`, `POST /repos/{name}/archive`.
pub mod repos_admin;
/// `GET|POST /search`, `GET /search/suggest`, `POST /search/{query_id}/feedback`.
pub mod search;
/// The console search response's shape, split out of `search.rs`.
pub mod search_body;
/// `GET /sync/{changes,manifest}`, `POST /sync/import`.
pub mod sync;
/// Shared admission gate for [`sync`] and [`sync_replica`].
pub mod sync_handle;
/// `GET|POST /sync/replica/*` — the `replica-v1` journal surface.
pub mod sync_replica;
/// `GET /trash`, `POST /trash/{id}/restore`.
pub mod trash;

/// One `/api/v1` route's static metadata.
#[derive(Debug, Clone, Copy)]
pub struct RouteEntry {
    /// HTTP method as it appears in the route map (`"GET"`, `"POST"`, …).
    pub method: &'static str,
    /// Path under `/api/v1`, e.g. `"/health"`.
    pub path: &'static str,
    /// The CLI subcommand this route maps to, or a synthetic name for a
    /// route with no CLI counterpart (e.g. `"health"`).
    pub command: &'static str,
    /// Whether the read-only gate (§Security) rejects this route with
    /// `405 read_only` on a `--read-only` server.
    ///
    /// It is a statement about the STORE, not about the HTTP verb: a
    /// `POST` that writes nothing durable is `false` and keeps working on
    /// a read-only server. `POST /jobs/{id}/cancel` is the one to check
    /// this against — it stops an in-flight job, which writes nothing, so
    /// gating it would take away the only way to stop a job on exactly the
    /// server where a runaway one is least welcome.
    pub mutating: bool,
}

/// This module's own routes, prepended to every resource's `table_entries`.
const BASE: &[RouteEntry] = &[RouteEntry {
    method: "GET",
    path: "/health",
    command: "health",
    mutating: false,
}];

/// The full `/api/v1` route table: this module's own entries plus every
/// resource module's, growing one entry per route as each later step mounts
/// one. A fresh `Vec` per call (not a `'static` slice) since it is a small,
/// infrequent aggregation over per-resource `const` arrays — concatenating
/// `const` slices at compile time buys nothing here.
pub fn table() -> Vec<RouteEntry> {
    let mut entries: Vec<RouteEntry> = BASE.to_vec();
    entries.extend_from_slice(memories::table_entries());
    entries.extend_from_slice(memories::write::table_entries());
    entries.extend_from_slice(code::table_entries());
    entries.extend_from_slice(graph::table_entries());
    entries.extend_from_slice(jobs::table_entries());
    entries.extend_from_slice(learning::table_entries());
    entries.extend_from_slice(maint::table_entries());
    entries.extend_from_slice(maint::prune::table_entries());
    entries.extend_from_slice(maint::admin::table_entries());
    entries.extend_from_slice(sources::table_entries());
    entries.extend_from_slice(embedding::table_entries());
    entries.extend_from_slice(stats::table_entries());
    entries.extend_from_slice(repos::table_entries());
    entries.extend_from_slice(find::table_entries());
    entries.extend_from_slice(hooks::table_entries());
    entries.extend_from_slice(meta::table_entries());
    entries.extend_from_slice(memories::edit::table_entries());
    entries.extend_from_slice(maint::doctor::table_entries());
    entries.extend_from_slice(maint::gc::table_entries());
    entries.extend_from_slice(maint::erase::table_entries());
    entries.extend_from_slice(config::table_entries());
    entries.extend_from_slice(graph_nodes::table_entries());
    entries.extend_from_slice(index_runs::table_entries());
    entries.extend_from_slice(learning_console::table_entries());
    entries.extend_from_slice(memory_stores::table_entries());
    entries.extend_from_slice(overview::table_entries());
    entries.extend_from_slice(repos_admin::table_entries());
    entries.extend_from_slice(search::table_entries());
    entries.extend_from_slice(trash::table_entries());
    entries.extend_from_slice(sync::table_entries());
    entries.extend_from_slice(sync_replica::table_entries());
    entries.extend_from_slice(activity::table_entries());
    entries.extend_from_slice(activity_stream::table_entries());
    entries.extend_from_slice(projects::table_entries());
    entries.extend_from_slice(project_proposals::table_entries());
    entries
}

/// Mount the `/api/v1` surface. `state` is threaded through so per-resource
/// route construction can depend on it (e.g. conditionally mounting
/// mutating routes in a later step).
pub fn v1_router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/api/v1/health", get(health))
        .merge(memories::router(state.clone()))
        .merge(code::router(state.clone()))
        .merge(graph::router(state.clone()))
        .merge(jobs::router(state.clone()))
        .merge(learning::router(state.clone()))
        .merge(maint::router(state.clone()))
        .merge(sources::router(state.clone()))
        .merge(embedding::router(state.clone()))
        .merge(stats::router(state.clone()))
        .merge(repos::router(state.clone()))
        .merge(find::router(state.clone()))
        .merge(hooks::router(state.clone()))
        .merge(meta::router(state.clone()))
        .merge(config::router(state.clone()))
        .merge(graph_nodes::router(state.clone()))
        .merge(index_runs::router(state.clone()))
        .merge(learning_console::router(state.clone()))
        .merge(memory_stores::router(state.clone()))
        .merge(overview::router(state.clone()))
        .merge(repos_admin::router(state.clone()))
        .merge(search::router(state.clone()))
        .merge(trash::router(state.clone()))
        .merge(activity::router(state.clone()))
        .merge(activity_stream::router(state.clone()))
        .merge(projects::router(state.clone()))
        .merge(project_proposals::router(state.clone()))
        .merge(sync::router(state.clone()))
        .merge(sync_replica::router(state))
}

/// `GET /api/v1/health` — the capability probe: read-only mode, the binary
/// version, and whether an embed command is configured (so a console can
/// tell up front whether `POST /doctor/reembed` will answer `503`).
async fn health(State(state): State<AppState>) -> Response {
    Envelope::ok(
        "health",
        json!({
            "read_only": state.read_only(),
            "version": env!("CARGO_PKG_VERSION"),
            "embed_cmd_configured": state.embed_cmd().is_some(),
        }),
        0,
    )
}

/// Run a query with the shared connection and envelope its owned result.
/// Configuration and connection guards stay on the blocking thread; callers
/// resolve request scope first and keep any specialized validation ordering.
pub(crate) async fn query_response<T, F>(state: AppState, command: &str, query: F) -> Response
where
    F: FnOnce(&mut Ctx<'_>) -> Result<T> + Send + 'static,
    T: Serialize + Send + 'static,
{
    let started = Instant::now();
    let result = run_blocking(move || with_ctx(&state, None, query)).await;
    respond(command, result, started)
}

/// Gate a confirm-required mutating route: `Ok(())` when `confirmed`, else
/// `Err(Error::ConfirmationRequired)` (`400 confirmation_required`).
/// Transport-agnostic — POST routes source `confirmed` from `"confirm":
/// true` on their own `Request` struct, DELETE routes from `?confirm=true`.
///
/// **Ordering (AC-19):** a `mutating` + confirm-gated route MUST check
/// `state.read_only()` first (→ `405 read_only`) and only call this when
/// not read-only — read-only outranks a missing confirm.
pub fn require_confirm(confirmed: bool) -> Result<()> {
    if confirmed {
        Ok(())
    } else {
        Err(Error::ConfirmationRequired(
            "this operation requires explicit confirmation".into(),
        ))
    }
}

/// Guard a mutating route before the write: `405 read_only` on a
/// `--read-only` server (checked FIRST — AC-19, read-only outranks a
/// missing confirm and outranks the write permit too), else a
/// `try_acquire` on the single write permit (§Concurrency), `503 busy` with
/// a `Retry-After` header on contention (AC-17). `Ok(permit)` must be held
/// for the duration of the blocking write — move it into the
/// `run_blocking` closure; dropping it releases the permit to the next
/// queued request/job.
///
/// Every mutating route calls this first, so both gates live in one place
/// (Binding Rule 1) rather than each handler re-deriving the read-only/busy
/// envelope on its own. The read-only half is [`guard_job`]'s check, shared
/// rather than repeated; this guard only adds the permit.
pub(crate) fn guard_mutating(
    command: &str,
    state: &AppState,
) -> std::result::Result<OwnedSemaphorePermit, Box<Response>> {
    guard_job(command, state)?;
    Arc::clone(state.write_permit())
        .try_acquire_owned()
        .map_err(|_| Box::new(Envelope::busy(command)))
}

/// Guard a job-creating mutating route: `405 read_only` on a `--read-only`
/// server — but, unlike [`guard_mutating`], never touches the write permit.
/// A job-creating `POST` always answers `202` immediately regardless of
/// permit contention; contention only delays when the job itself starts
/// (`serve::jobs::spawn_job` awaits the permit FIFO once running).
///
/// This is also the read-only gate [`guard_mutating`] runs before taking the
/// permit, so the `405 read_only` envelope has exactly one home.
pub(crate) fn guard_job(command: &str, state: &AppState) -> std::result::Result<(), Box<Response>> {
    if state.read_only() {
        return Err(Box::new(Envelope::read_only(command)));
    }
    Ok(())
}

/// Whether a search-shaped route should record access counts /
/// `retrieval_log` rows: never on a read-only server (§Security "Read-only
/// side-effect degradation"), else the same `COMEMORY_DISABLE_ACCESS_TRACKING`
/// test hook the CLI honors — shared by `search`, `search-code`, and
/// `context` so the three cannot drift.
pub(crate) fn track_for(state: &AppState) -> Result<bool> {
    Ok(!state.read_only() && crate::config::env::access_tracking_enabled()?)
}

/// Envelope a route result: `on_ok` builds the success response from the
/// payload, [`Envelope::err`] (status/code derived from the crate `Error`)
/// covers every failure. `started` feeds `meta.elapsed_ms`. Shared by
/// [`respond`] and [`accepted`], which differ only in the success envelope.
fn envelope_result<T>(
    command: &str,
    result: Result<T>,
    started: Instant,
    on_ok: impl FnOnce(&str, T, u64) -> Response,
) -> Response {
    let elapsed = elapsed_ms(started);
    match result {
        Ok(data) => on_ok(command, data, elapsed),
        Err(e) => Envelope::err(command, &e, elapsed),
    }
}

/// Envelope a blocking route's result: [`Envelope::ok`] on success,
/// [`Envelope::err`] (status/code derived from the crate `Error`)
/// otherwise. `started` feeds `meta.elapsed_ms`.
pub(crate) fn respond<T: Serialize>(
    command: &str,
    result: Result<T>,
    started: Instant,
) -> Response {
    envelope_result(command, result, started, Envelope::ok)
}

/// Envelope a job-creating route's result: [`Envelope::accepted`] (`202`)
/// on success, [`Envelope::err`] otherwise — the shape every job-creating
/// `POST` handler (`serve::jobs::spawn_job`'s `Result<JobId>`) reduces to.
pub(crate) fn accepted(command: &str, job: Result<JobId>, started: Instant) -> Response {
    envelope_result(command, job, started, |command, id, elapsed| {
        Envelope::accepted(command, &id, elapsed)
    })
}

/// Milliseconds elapsed since `started`, saturating rather than
/// overflowing/panicking on an implausibly long request.
fn elapsed_ms(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}
