//! `GET /api/v1/sync/{changes,manifest}` and `POST /api/v1/sync/import`
//! (memory-sync design spec), plus `GET /api/v1/sync/code/manifest` and
//! `POST /api/v1/sync/code/import` (code-graph sync design). Every route
//! answers `503 restore_unverified` while a restore of this engine is
//! unverified (`replica::restore_state`, #256).

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;

use crate::domains::sync::exchange::{self, CodeImportRequest, ImportRequest};
use crate::serve::AppState;
use crate::serve::routes::RouteEntry;
use crate::serve::routes::sync_handle::{Admission, Gate, handle};

const DEFAULT_CHANGES_LIMIT: usize = 100;

/// This resource's route-table entries, appended onto [`super::table`].
pub fn table_entries() -> &'static [RouteEntry] {
    &[
        RouteEntry {
            method: "GET",
            path: "/sync/changes",
            command: "sync.changes",
            mutating: false,
        },
        RouteEntry {
            method: "GET",
            path: "/sync/manifest",
            command: "sync.manifest",
            mutating: false,
        },
        RouteEntry {
            method: "POST",
            path: "/sync/import",
            command: "sync.import",
            mutating: true,
        },
        RouteEntry {
            method: "GET",
            path: "/sync/code/manifest",
            command: "sync.code.manifest",
            mutating: false,
        },
        RouteEntry {
            method: "POST",
            path: "/sync/code/import",
            command: "sync.code.import",
            mutating: true,
        },
    ]
}

/// This resource's routes, mounted under `/api/v1`. Each handler is a
/// closure over [`handle`] — the five differ only in the extractor they
/// take and the `domains::sync::exchange` core they call, and a named wrapper per route
/// would be five copies of the same three lines.
pub fn router(_state: AppState) -> Router<AppState> {
    Router::new()
        // `GET /sync/changes?since=&limit=` — pull log entries above a cursor.
        .route(
            "/api/v1/sync/changes",
            get(
                |State(state): State<AppState>,
                 headers: HeaderMap,
                 Query(q): Query<ChangesQuery>| {
                    let origin = state.http_origin(&headers);
                    handle(
                        state,
                        "sync.changes",
                        Gate::Read,
                        origin,
                        Admission::Memory,
                        move |ctx| exchange::changes::run(ctx, q.since, q.limit),
                    )
                },
            ),
        )
        // `GET /sync/manifest` — 256-bucket content-hash digest.
        .route(
            "/api/v1/sync/manifest",
            get(|State(state): State<AppState>, headers: HeaderMap| {
                let origin = state.http_origin(&headers);
                handle(
                    state,
                    "sync.manifest",
                    Gate::Read,
                    origin,
                    Admission::Memory,
                    exchange::manifest::run,
                )
            }),
        )
        // `POST /sync/import` — apply a batch of wire entries, stamping the
        // author `X-Comemory-Author` names.
        .route(
            "/api/v1/sync/import",
            post(
                |State(state): State<AppState>,
                 headers: HeaderMap,
                 Json(req): Json<ImportRequest>| {
                    let author = author_from_headers(&headers);
                    let origin = state.http_origin(&headers);
                    handle(
                        state,
                        "sync.import",
                        Gate::Write,
                        origin,
                        Admission::Memory,
                        move |ctx| exchange::import::run(ctx, req, author.as_deref()),
                    )
                },
            ),
        )
        // `GET /sync/code/manifest?repo=` — the per-file digest list.
        .route(
            "/api/v1/sync/code/manifest",
            get(
                |State(state): State<AppState>,
                 headers: HeaderMap,
                 Query(q): Query<CodeManifestQuery>| {
                    let origin = state.http_origin(&headers);
                    handle(
                        state,
                        "sync.code.manifest",
                        Gate::Read,
                        origin,
                        Admission::Memory,
                        move |ctx| exchange::code_manifest::run(ctx, &q.repo),
                    )
                },
            ),
        )
        // `POST /sync/code/import` — apply one code-projection batch.
        .route(
            "/api/v1/sync/code/import",
            post(
                |State(state): State<AppState>,
                 headers: HeaderMap,
                 Json(req): Json<CodeImportRequest>| {
                    let origin = state.http_origin(&headers);
                    handle(
                        state,
                        "sync.code.import",
                        Gate::Write,
                        origin,
                        Admission::Memory,
                        move |ctx| exchange::code_import::run(ctx, req),
                    )
                },
            ),
        )
}

/// Query params for `GET /api/v1/sync/changes`.
#[derive(Debug, Deserialize)]
struct ChangesQuery {
    #[serde(default)]
    since: i64,
    #[serde(default = "default_changes_limit")]
    limit: usize,
}

fn default_changes_limit() -> usize {
    DEFAULT_CHANGES_LIMIT
}

/// Query params for `GET /api/v1/sync/code/manifest`.
#[derive(Debug, Deserialize)]
struct CodeManifestQuery {
    repo: String,
}

/// Read optional author override from `X-Comemory-Author`.
fn author_from_headers(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-comemory-author")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
#[path = "tests/sync.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/sync_code.rs"]
mod tests_code;
