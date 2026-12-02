//! Replace a file durably: stage the bytes at a temp path, fsync them, rename
//! over the target, then fsync the parent directory so the rename survives a
//! crash. A failure removes the staged file and leaves the target untouched.

use std::fs;
use std::io::Write as _;
use std::path::Path;

use crate::prelude::*;

/// Write `bytes` to `tmp_path`, then atomically rename it onto `final_path`.
pub fn write_durable(tmp_path: &Path, final_path: &Path, bytes: &[u8]) -> Result<()> {
    let staged = fs::File::create(tmp_path).and_then(|mut f| {
        f.write_all(bytes)?;
        sync(&f)
    });
    if let Err(e) = staged.and_then(|()| fs::rename(tmp_path, final_path)) {
        let _ = fs::remove_file(tmp_path);
        return Err(e.into());
    }
    // Directories cannot be opened for sync off unix; the rename is still done.
    #[cfg(unix)]
    {
        let dir = final_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        sync(&fs::File::open(dir)?)?;
    }
    Ok(())
}

/// Plain `fsync(2)`, the level SQLite's own default uses. std's `sync_all`
/// is `F_FULLFSYNC` on macOS, which made a bulk pull several times slower.
#[cfg(unix)]
fn sync(file: &fs::File) -> std::io::Result<()> {
    nix::unistd::fsync(file).map_err(std::io::Error::from)
}

#[cfg(not(unix))]
fn sync(file: &fs::File) -> std::io::Result<()> {
    file.sync_all()
}

#[cfg(test)]
#[path = "tests/durable_write.rs"]
mod tests;
