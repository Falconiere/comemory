//! The `memories` scan behind `GET /api/v1/trash`: a window of the soft-deleted
//! rows, newest deletion first. On-disk join and day-countdown math stay in
//! `domains::memories::trash` (spec
//! `docs/toolu/specs/2026-09-07-store-layer-chokepoint-design.md`).

use rusqlite::Connection;

use super::{
    orm,
    schema_memory::{Memories, memories},
};
use crate::prelude::*;
use toolu_orm::core::query_column::CommonOps;

/// The `memories` columns `domains::memories::trash` reads, before the on-disk join.
pub struct DeletedMemoryRow {
    /// 8-hex memory id.
    pub id: String,
    /// Stored body (title is derived from this).
    pub body: String,
    /// Canonical lowercase kind string.
    pub kind: String,
    /// Owning repo, or `None`.
    pub repo: Option<String>,
    /// RFC 3339 timestamp the memory was soft-deleted at.
    pub deleted_at: String,
}

/// One `LIMIT`/`OFFSET` window of the soft-deleted `memories` rows plus the
/// total count of soft-deleted rows. Ordered newest deletion first with the
/// id as a stable tie-breaker (so paging is deterministic when a batch of
/// memories was deleted in the same run). `limit == 0` means "all".
pub fn deleted_memories_page(
    conn: &Connection,
    limit: usize,
    offset: usize,
) -> Result<(Vec<DeletedMemoryRow>, usize)> {
    let total: i64 = conn.query_row(
        "SELECT COUNT(*) FROM memories WHERE deleted_at IS NOT NULL",
        [],
        |r| r.get(0),
    )?;
    let limit = if limit == 0 {
        -1
    } else {
        i64::try_from(limit).unwrap_or(i64::MAX)
    };
    let query = Memories::select()
        .columns_typed(&[
            &memories::id,
            &memories::body,
            &memories::kind,
            &memories::repo,
            &memories::deleted_at,
        ])
        .filter(memories::deleted_at.is_not_null())
        .order_by(memories::deleted_at.desc())
        .order_by(memories::id.asc())
        .limit(limit)
        .offset(i64::try_from(offset).unwrap_or(i64::MAX));
    let rows = orm::query_all(conn, query.to_sql(), |r| {
        Ok(DeletedMemoryRow {
            id: r.get(0)?,
            body: r.get(1)?,
            kind: r.get(2)?,
            repo: r.get(3)?,
            deleted_at: r.get(4)?,
        })
    })?;
    Ok((rows, usize::try_from(total).unwrap_or(0)))
}

#[cfg(test)]
#[path = "tests/trash_list.rs"]
mod tests;
