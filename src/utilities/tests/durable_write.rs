#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    clippy::too_many_lines
)]
//! Test mirror for `src/utilities/durable_write.rs`.

use comemory::utilities::durable_write::write_durable;

#[test]
fn replaces_the_target_and_leaves_no_temp_file() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("a.json");
    let tmp = dir.path().join("a.json.tmp");
    std::fs::write(&target, "old").unwrap();

    write_durable(&tmp, &target, b"new").unwrap();

    assert_eq!(std::fs::read_to_string(&target).unwrap(), "new");
    assert!(!tmp.exists());
}

#[test]
fn a_failed_rename_removes_the_staged_file() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("missing_dir").join("a.json");
    let tmp = dir.path().join("a.json.tmp");

    assert!(write_durable(&tmp, &target, b"new").is_err());
    assert!(!tmp.exists());
}
