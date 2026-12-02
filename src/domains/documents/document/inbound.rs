//! Inbound Markdown link resolution for a newly created document: links
//! from documents indexed EARLIER are not stored, so they are re-extracted
//! from the chunk text of every Markdown document that mentions this file's
//! name and resolved again, completing edges whose target did not exist yet.

use std::path::Path;

use super::extract::extract_markdown_links;
use super::fingerprint::FileStat;
use crate::domains::graph::doc_link;
use crate::prelude::*;
use crate::store::Connection;
use crate::store::documents;

/// Re-resolve the links of every other Markdown document that names
/// `stat.relative_path`'s file, so an edge to the new `document_id` appears
/// regardless of indexing order.
pub(super) fn resolve(conn: &Connection, stat: &FileStat<'_>, document_id: &str) -> Result<()> {
    let Some(name) = Path::new(stat.relative_path)
        .file_name()
        .and_then(|n| n.to_str())
    else {
        return Ok(());
    };
    for doc in documents::markdown_documents_mentioning(conn, name, document_id)? {
        doc_link::resolve_markdown_links(
            conn,
            &doc.source_id,
            doc.repo.as_deref(),
            &doc.relative_path,
            &doc.document_id,
            &extract_markdown_links(&doc.text),
        )?;
    }
    Ok(())
}
