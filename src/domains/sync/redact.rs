//! Secret scan on the sync push path, plus the per-memory override.
//!
//! The rule set itself lives in [`crate::utilities::secret_scan`] — shared,
//! because the documents capability scans extracted text through the same
//! rules and neither capability may depend on the other. Re-exported here so
//! every existing caller keeps its import.

pub use crate::utilities::secret_scan::{Finding, RULE_SET_VERSION, findings, redact, scan};

use crate::prelude::*;
use crate::store::Connection;
use crate::store::sync_binding;

/// Scan `body` unless `sync_binding` records an explicit `--allow-secret` override.
pub fn scan_with_override(
    conn: &Connection,
    memory_id: &str,
    body: &str,
) -> Result<Option<String>> {
    if sync_binding::has_secret_override(conn, memory_id)? {
        return Ok(None);
    }
    Ok(scan(body))
}

/// [`scan_with_override`] over the whole pushed record: `body` joined with the
/// JSON of the other fields that leave the machine (tags, references, relations).
///
/// # Errors
/// Propagates store failures and an unserializable `extras`.
pub fn scan_record_with_override(
    conn: &Connection,
    memory_id: &str,
    body: &str,
    extras: &impl serde::Serialize,
) -> Result<Option<String>> {
    let text = format!("{body}\n{}", serde_json::to_string(extras)?);
    scan_with_override(conn, memory_id, &text)
}

#[cfg(test)]
#[path = "tests/redact.rs"]
mod tests;
