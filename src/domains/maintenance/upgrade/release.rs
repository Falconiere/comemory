//! Talking to GitHub Releases without an HTTP client in the binary:
//! `comemory upgrade` shells out through [`crate::utilities::fetch`] (`curl`, falling
//! back to `wget`), the same tools the shell installer itself needs, so the
//! upgrade path adds no TLS stack to the crate. Two operations: resolve the
//! `latest` redirect to a tag, and download one asset to a file.

use std::path::Path;

use crate::config::env::env_parse;
use crate::prelude::*;
use crate::utilities::fetch;

/// Where releases live. `COMEMORY_RELEASES_URL` overrides it — a test hook
/// so the suite can point at a loopback fixture server, not a user knob.
pub const DEFAULT_RELEASES_URL: &str = "https://github.com/Falconiere/comemory/releases";

/// The release base URL, trailing slash trimmed. An override is checked by
/// [`validate_override`].
pub fn releases_url() -> Result<String> {
    match env_parse::<String>("COMEMORY_RELEASES_URL")? {
        Some(url) => validate_override(&url),
        None => Ok(DEFAULT_RELEASES_URL.to_string()),
    }
}

/// Accept `https://…`, or `http://` to exactly `127.0.0.1` / `localhost` (the
/// test stand-in), trimming a trailing slash. The downloaded installer is
/// executed, so plain HTTP to any other host is an [`Error::Config`].
pub fn validate_override(url: &str) -> Result<String> {
    let url = url.trim_end_matches('/');
    let loopback = url.strip_prefix("http://").is_some_and(|rest| {
        // The whole authority must be the loopback host plus an optional numeric
        // port: `127.0.0.1:1@evil.example` names `evil.example`.
        let authority = rest.split_once(['/', '?', '#']).map_or(rest, |(a, _)| a);
        let (host, port) = authority.split_once(':').unwrap_or((authority, ""));
        matches!(host, "127.0.0.1" | "localhost") && port.bytes().all(|b| b.is_ascii_digit())
    });
    if url.starts_with("https://") || loopback {
        Ok(url.to_string())
    } else {
        Err(Error::Config(format!(
            "COMEMORY_RELEASES_URL must be https:// (or http://127.0.0.1 / http://localhost), got `{url}`"
        )))
    }
}

/// The tag `<base>/latest` redirects to (`v0.19.0`).
pub fn latest_tag(base: &str) -> Result<String> {
    let url = format!("{base}/latest");
    let landed = fetch::final_url(&url)?;
    let tag = landed
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("");
    let looks_like_tag = tag
        .strip_prefix('v')
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
    if looks_like_tag {
        Ok(tag.to_string())
    } else {
        Err(Error::Unavailable(format!(
            "could not resolve the latest release from {url} (landed on {landed})"
        )))
    }
}

/// Download `url` to `dest`, failing on any non-2xx status.
pub fn download(url: &str, dest: &Path) -> Result<()> {
    fetch::download(url, dest)
}

#[cfg(test)]
#[path = "tests/release.rs"]
mod tests;
