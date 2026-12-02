//! The plain `[git]` config section with no overlay logic of its own.
//!
//! Split out of `file.rs` so Binding Rule 3 (<= 300 code lines) stays green;
//! it is a value struct `Config` holds, overlaid field-by-field by
//! `Config::apply_file` rather than by an `apply` of its own.

use serde::{Deserialize, Serialize};

/// Best-effort git auto-sync of the markdown source of truth.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitConfig {
    /// Commit + push after a save when enabled. Env: `COMEMORY_GIT_AUTO_SYNC`.
    pub auto_sync: bool,
    /// Remote pushed to by the auto-sync; empty means the git default.
    pub remote: String,
}
