//! The dynamic, paginated file→file edge query behind `comemory graph` /
//! `GET /api/v1/graph`: the local `edges` table unioned with the shared half
//! of the graph ([`crate::store::remote_code_view::SHARED_EDGES`]), filtered
//! by relation set, weight floor, and an optional repo scope, windowed by
//! `(limit, offset)`, plus the `total` count of edges matching the same
//! filters (pre-window) so the caller can compute an exact `has_more`.
//!
//! Kept out of [`crate::store::edges`] — the CRUD + graph-algorithm home —
//! because the dynamic `WHERE`-builder plus this query's own row mapping
//! would push that file past the 300-line ceiling, the same split already
//! made for [`crate::store::edges_retrieval`]. Node aggregation for the same
//! command lives in the sibling [`crate::store::code_graph_nodes`].

use rusqlite::Connection;

use crate::prelude::*;
use crate::store::edges::{GraphEdgeRow, file_node_id, file_node_prefix};
use crate::store::remote_code_view::SHARED_EDGES;

/// Remove derived file-to-file edges touching a deleted source file.
pub(crate) fn delete_file_edges(conn: &Connection, repo: &str, path: &str) -> Result<()> {
    let node = file_node_id(repo, path);
    conn.execute(
        "DELETE FROM edges WHERE rel IN ('imports', 'co_changed') \
         AND ((src_kind = 'file' AND src_id = ?1) OR (dst_kind = 'file' AND dst_id = ?1))",
        [&node],
    )?;
    Ok(())
}

/// What the window and its count are taken over: the local `edges` table plus
/// the shared half of the graph.
///
/// A pulled generation's edges are real edges of the same graph — a machine
/// with no checkout has nothing else to answer with — so they belong in the
/// same window, the same total and the same ordering rather than being
/// stitched on afterwards, which would make `has_more` and every offset lie.
/// [`SHARED_EDGES`] already drops a pair the local index states, so the union
/// cannot double one.
fn edge_source() -> String {
    format!("(SELECT src_id, dst_id, rel, weight FROM edges UNION ALL {SHARED_EDGES})")
}

/// Bound filter + window parameters for [`fetch_page`].
pub struct EdgeQuery<'a> {
    /// `edges.rel` values to include (e.g. `["imports"]` or both kinds).
    pub rels: &'a [&'a str],
    /// Restrict both edge endpoints to this repo's `file:<repo>:` prefix.
    pub repo: Option<&'a str>,
    /// Drop `co_changed` edges below this accumulated weight (`imports`
    /// edges always carry weight 1 and are never dropped by this floor).
    pub min_weight: i64,
    /// Row cap; `0` means "all" (`LIMIT -1`).
    pub limit: usize,
    /// Rows to skip before the window starts.
    pub offset: usize,
}

/// Fetch a `(limit, offset)` window of file→file edges for the selected
/// relations, scoped to one repo's source side and dropping low-weight
/// `co_changed` links, plus the `total` count of edges matching those same
/// scope filters (pre-window). Edges sort by the stable `weight DESC, rel
/// ASC, src_id ASC, dst_id ASC` order, so a bounded export keeps the
/// strongest links deterministically.
pub fn fetch_page(conn: &Connection, q: &EdgeQuery<'_>) -> Result<(Vec<GraphEdgeRow>, usize)> {
    let (where_clause, mut binds) = where_clause_and_binds(q.rels, q.repo, q.min_weight);
    // The COUNT carries only the filter params — never the window.
    let source = edge_source();
    let count_sql = format!("SELECT count(*) FROM {source}{where_clause}");
    let mut count_stmt = conn.prepare(&count_sql)?;
    let count: i64 = count_stmt.query_row(
        rusqlite::params_from_iter(binds.iter().map(std::convert::AsRef::as_ref)),
        |r| r.get(0),
    )?;
    let total = usize::try_from(count).unwrap_or(0);

    // SQLite forbids a bare `OFFSET`, so `limit == 0` ("all") uses `LIMIT -1`.
    let limit_param: i64 = if q.limit == 0 {
        -1
    } else {
        i64::try_from(q.limit).unwrap_or(i64::MAX)
    };
    binds.push(Box::new(limit_param));
    binds.push(Box::new(i64::try_from(q.offset).unwrap_or(i64::MAX)));
    let sql = format!(
        "SELECT src_id, dst_id, rel, weight FROM {source}{where_clause} \
          ORDER BY weight DESC, rel ASC, src_id ASC, dst_id ASC LIMIT ? OFFSET ?"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt
        .query_map(
            rusqlite::params_from_iter(binds.iter().map(std::convert::AsRef::as_ref)),
            map_edge,
        )?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok((rows, total))
}

/// Map one `edges` row into a [`GraphEdgeRow`].
fn map_edge(r: &rusqlite::Row<'_>) -> rusqlite::Result<GraphEdgeRow> {
    Ok(GraphEdgeRow {
        src_id: r.get(0)?,
        dst_id: r.get(1)?,
        rel: r.get(2)?,
        weight: r.get(3)?,
    })
}

/// The `WHERE` clause (relation set + weight floor + optional repo scope)
/// and its bound params, in placeholder order: the `rels` names occupy
/// `?1..?N`, `min_weight` is `?{N+1}`, and `repo` — when present — is
/// `?{N+2}`, reused by both endpoint prefix tests. The returned `binds`
/// vector is pushed in exactly that order.
fn where_clause_and_binds(
    rels: &[&str],
    repo: Option<&str>,
    min_weight: i64,
) -> (String, Vec<Box<dyn rusqlite::ToSql>>) {
    // Relation names are BOUND, not spliced. Every caller passes `&'static`
    // literals today (`rels_of` matches a closed `Rel` enum), so nothing
    // hostile can reach this — but the parameter is `&[&str]`, which the
    // type system lets any runtime string satisfy. Binding makes the
    // guarantee structural instead of conventional.
    let in_list = (1..=rels.len())
        .map(|i| format!("?{i}"))
        .collect::<Vec<_>>()
        .join(",");
    let weight_ph = rels.len() + 1;
    let mut binds: Vec<Box<dyn rusqlite::ToSql>> = rels
        .iter()
        .map(|r| Box::new((*r).to_owned()) as Box<dyn rusqlite::ToSql>)
        .collect();
    binds.push(Box::new(min_weight));
    // Both endpoints share the `file:<repo>:` prefix gate, so SQLite rejects
    // cross-repo edges directly. Built as its own fragment rather than pushed
    // onto the clause, so the whole WHERE is one `format!`.
    let repo_clause = match repo {
        Some(r) => {
            let repo_ph = rels.len() + 2;
            binds.push(Box::new(file_node_prefix(r)));
            format!(
                " AND substr(src_id, 1, length(?{repo_ph})) = ?{repo_ph} \
                   AND substr(dst_id, 1, length(?{repo_ph})) = ?{repo_ph}"
            )
        }
        None => String::new(),
    };
    let where_clause = format!(
        " WHERE rel IN ({in_list}) \
            AND (rel <> 'co_changed' OR weight >= ?{weight_ph}){repo_clause}"
    );
    (where_clause, binds)
}

#[cfg(test)]
#[path = "tests/code_graph_edges.rs"]
mod tests;
