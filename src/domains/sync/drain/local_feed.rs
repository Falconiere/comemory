//! One page of local-origin feed rows copied into the outbox.
//!
//! `adopt` and `adopt_seeds` both walk `replica_read::page` and enqueue a
//! `NewOperation` for each local row the caller has not already queued. The
//! absence check differs; the copy does not.

use crate::prelude::*;
use crate::store::replica_journal::{NewOperation, PayloadRef, ReplicaOrigin};
use crate::store::replica_read::{self, FeedRow};
use crate::store::{Connection, replica_outbox};

/// Feed positions read per adoption page.
pub(super) const PAGE: usize = 500;

/// Queue local rows of `kind` above `since` that `already_queued` reports as
/// present. `None` when the feed has nothing above `since`; otherwise how
/// many were queued and the last position read (the cursor covers the page
/// even when every row was skipped).
///
/// # Errors
/// Propagates SQLite failures from the feed read, `already_queued`, or the enqueue.
pub(super) fn enqueue_absent<F>(
    conn: &Connection,
    since: i64,
    kind: &str,
    at: &str,
    mut already_queued: F,
) -> Result<Option<(usize, i64)>>
where
    F: FnMut(&FeedRow) -> Result<bool>,
{
    let rows = replica_read::page(conn, since, PAGE, Some(kind))?;
    let Some(through) = rows.last().map(|row| row.sequence) else {
        return Ok(None);
    };
    let mut queued = 0;
    for row in rows {
        if row.origin != ReplicaOrigin::Local || already_queued(&row)? {
            continue;
        }
        let payload = row
            .payload_digest
            .as_deref()
            .map(|digest| PayloadRef { digest, bytes: "" });
        replica_outbox::enqueue(
            conn,
            &NewOperation {
                operation_id: &row.operation_id,
                entity_kind: &row.entity_kind,
                entity_key: &row.entity_key,
                op: row.op,
                payload,
                schema_version: row.schema_version,
                repository: row.repository.as_deref(),
                origin: ReplicaOrigin::Local,
                at,
            },
            None,
        )?;
        queued += 1;
    }
    Ok(Some((queued, through)))
}
