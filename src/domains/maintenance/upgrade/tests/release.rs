#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    clippy::too_many_lines
)]
//! Mirror test for `src/domains/maintenance/upgrade/release.rs`: which
//! `COMEMORY_RELEASES_URL` overrides are accepted.

use comemory::upgrade::release::validate_override;

#[test]
fn https_and_loopback_http_overrides_are_accepted() {
    for ok in [
        "https://example.com/releases/",
        "http://127.0.0.1:8080",
        "http://localhost:9/x",
    ] {
        assert!(validate_override(ok).is_ok(), "{ok} should be accepted");
    }
    assert_eq!(
        validate_override("http://127.0.0.1:8080/").unwrap(),
        "http://127.0.0.1:8080"
    );
}

#[test]
fn plain_http_to_a_remote_host_is_refused() {
    for bad in [
        "http://example.com/releases",
        "http://127.0.0.1.evil.com/x",
        "http://localhost.evil.com",
        "http://127.0.0.1:1@evil.example/x",
        "http://localhost@evil.example/",
        "http://localhost\\@evil.example/",
        "ftp://x",
        "",
    ] {
        assert!(
            matches!(
                validate_override(bad),
                Err(comemory::errors::Error::Config(_))
            ),
            "{bad} should be refused"
        );
    }
}
