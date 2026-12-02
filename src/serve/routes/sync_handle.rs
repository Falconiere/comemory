//! The request gate shared by the memory-sync and `replica-v1` route files.
//!
//! Both open the store off the runtime, hold the write permit for a mutating
//! route, and envelope the core's result. They differ in admission:
//! memory sync only refuses an unverified restore, and replica routes also
//! check the database against the stream identity.

use std::time::Instant;

use axum::response::Response;
use serde::Serialize;

use crate::prelude::*;
use crate::serve::AppState;
use crate::serve::routes::{guard_mutating, respond};
use crate::utilities::activity::Origin;
use crate::utilities::blocking::run_blocking;
use crate::utilities::context::Ctx;

/// Whether a route writes to the store — a write takes the read-only /
/// write-permit gate first and holds the permit for the whole batch.
#[derive(Clone, Copy)]
pub(super) enum Gate {
    /// A read. No write permit.
    Read,
    /// A write. Holds the permit until the core returns.
    Write,
}

/// Which restore check runs before the core.
#[derive(Clone, Copy)]
pub(super) enum Admission {
    /// Memory sync: refuse while a restore is unverified.
    Memory,
    /// Replica routes: that refusal, then the stream-identity check.
    Replica,
}

/// One request: gate it, open the shared connection off the runtime, run
/// `admission`, run `work` over a borrowed [`Ctx`], and envelope the result.
pub(super) async fn handle<T, F>(
    state: AppState,
    command: &'static str,
    gate: Gate,
    origin: Origin,
    admission: Admission,
    work: F,
) -> Response
where
    T: Serialize + Send + 'static,
    F: FnOnce(&mut Ctx<'_>) -> Result<T> + Send + 'static,
{
    let started = Instant::now();
    let permit = match gate {
        Gate::Read => None,
        Gate::Write => match guard_mutating(command, &state) {
            Ok(permit) => Some(permit),
            Err(resp) => return *resp,
        },
    };
    let result = run_blocking(move || {
        let _permit = permit;
        let cfg = state.cfg();
        let mut conn = state.conn()?;
        match admission {
            Admission::Memory => {
                crate::domains::sync::replica::restore_state::refuse_unverified(
                    state.paths(),
                    &conn,
                )?;
            }
            Admission::Replica => {
                crate::domains::sync::replica::restore_state::admit(state.paths(), &cfg, &mut conn)
                    .map(|_| ())?;
            }
        }
        let mut ctx = Ctx::borrowed(state.paths(), &cfg, &mut conn).with_origin(origin);
        work(&mut ctx)
    })
    .await;
    respond(command, result, started)
}
