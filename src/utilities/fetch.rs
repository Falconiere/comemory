//! Shell out to `curl` (falling back to `wget`) for HTTP downloads — no TLS
//! stack in the crate. Used only by
//! [`crate::domains::maintenance::upgrade::release`] (asset download +
//! redirect resolve); the device login uses in-process reqwest.

use std::path::Path;
use std::process::{Command, Stdio};

use crate::prelude::*;

/// Download `url` to `dest`, failing on any non-2xx status.
pub fn download(url: &str, dest: &Path) -> Result<()> {
    let mut cmd = match tool()? {
        Tool::Curl => {
            let mut c = Command::new("curl");
            c.args(tls_args(url))
                .args(["-fsSL", "--retry", "2", "-o"])
                .arg(dest)
                .arg(url);
            c
        }
        Tool::Wget => {
            let mut c = Command::new("wget");
            c.args(["-q", "-O"]).arg(dest).arg(url);
            c
        }
    };
    run_ok(&mut cmd, url).map(drop)
}

/// Follow redirects from `url` and return where they end.
pub fn final_url(url: &str) -> Result<String> {
    match tool()? {
        Tool::Curl => {
            let mut c = Command::new("curl");
            c.args(tls_args(url))
                .args(["-fsSLI", "-o", "/dev/null", "-w", "%{url_effective}"])
                .arg(url);
            Ok(run_ok(&mut c, url)?.trim().to_string())
        }
        Tool::Wget => {
            // `--spider -S` prints every response's headers to stderr; the
            // last `Location:` is the final hop, and none means no redirect.
            let out = Command::new("wget")
                .args(["-q", "-S", "--spider"])
                .arg(url)
                .stdin(Stdio::null())
                .output()
                .map_err(|e| unreachable(url, &e.to_string()))?;
            let text = String::from_utf8_lossy(&out.stderr);
            if !out.status.success() {
                return Err(unreachable(url, text.trim()));
            }
            let last = text.lines().filter_map(location_header).next_back();
            Ok(last.unwrap_or_else(|| url.to_string()))
        }
    }
}

/// The URL out of a `Location:` header line, matched case-insensitively.
fn location_header(line: &str) -> Option<String> {
    let line = line.trim();
    let (name, value) = line.split_once(':')?;
    name.eq_ignore_ascii_case("location")
        .then(|| value.trim().to_string())
}

/// TLS-hardening flags curl gets for an `https://` URL. Plain `http`
/// (loopback fixtures) gets none, or curl would refuse it.
pub fn tls_args(url: &str) -> &'static [&'static str] {
    if url.starts_with("https://") {
        &["--proto", "=https", "--proto-redir", "=https", "--tlsv1.2"]
    } else {
        &[]
    }
}

fn run_ok(cmd: &mut Command, url: &str) -> Result<String> {
    let out = cmd
        .stdin(Stdio::null())
        .output()
        .map_err(|e| unreachable(url, &e.to_string()))?;
    if !out.status.success() {
        return Err(unreachable(
            url,
            String::from_utf8_lossy(&out.stderr).trim(),
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn unreachable(url: &str, detail: &str) -> Error {
    Error::Unavailable(format!("could not fetch {url}: {detail}"))
}

#[derive(Clone, Copy)]
enum Tool {
    Curl,
    Wget,
}

/// `curl` if it runs, else `wget`, else an error. Probed per call: two
/// `--version` executions are cheap next to the request that follows.
fn tool() -> Result<Tool> {
    if probe("curl") {
        return Ok(Tool::Curl);
    }
    if probe("wget") {
        return Ok(Tool::Wget);
    }
    Err(Error::Unavailable(
        "neither curl nor wget is on PATH; install one to reach the network".into(),
    ))
}

fn probe(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}
