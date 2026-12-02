#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    clippy::too_many_lines
)]
//! Test mirror for `src/domains/memories/frontmatter.rs` — YAML round-trip and
//! `Kind` parsing.

use comemory::domains::memories::frontmatter::{Frontmatter, Kind, References, Relations};
use time::OffsetDateTime;

#[test]
fn round_trips_yaml() {
    let fm = Frontmatter {
        id: "a1b2c3d4".into(),
        kind: Kind::Decision,
        repo: "qwick-backend".into(),
        tags: vec!["postgres".into(), "migration".into()],
        author: "falconiere".into(),
        created: OffsetDateTime::from_unix_timestamp(1_734_700_000).unwrap(),
        quality: 4,
        schema: 1,
        content_hash: "a1b2c3d4e5f6".into(),
        references: References::default(),
        relations: Relations::default(),
    };
    let yaml = fm.to_yaml().unwrap();
    let back = Frontmatter::from_yaml(&yaml).unwrap();
    assert_eq!(back.id, fm.id);
    assert_eq!(back.kind, Kind::Decision);
    assert_eq!(back.tags, vec!["postgres".to_string(), "migration".into()]);
    assert_eq!(back.schema, 1);
}

#[test]
fn split_separates_frontmatter_and_body() {
    let raw = "---\nid: a1b2c3d4\nkind: note\nrepo: r\ntags: []\nauthor: a\ncreated: 2026-05-17T00:00:00Z\nquality: 3\nschema: 1\ncontent_hash: x\nreferences: {symbols: [], files: []}\nrelations: {supersedes: [], conflicts_with: [], derived_from: []}\n---\nhello body\n";
    let (fm, body) = Frontmatter::split(raw).unwrap();
    assert_eq!(fm.id, "a1b2c3d4");
    assert_eq!(body.trim(), "hello body");
}

#[test]
fn kind_as_str_round_trips() {
    // Pair (variant, wire form) for every Kind. Adding a variant without
    // updating Kind::as_str will fail the round-trip below.
    let cases: &[(Kind, &str)] = &[
        (Kind::Decision, "decision"),
        (Kind::Bug, "bug"),
        (Kind::Convention, "convention"),
        (Kind::Discovery, "discovery"),
        (Kind::Pattern, "pattern"),
        (Kind::Note, "note"),
    ];
    for (variant, expected) in cases {
        assert_eq!(variant.as_str(), *expected, "as_str for {variant:?}");
        assert_eq!(
            Kind::parse_or_note(expected),
            *variant,
            "parse_or_note for {expected}"
        );
    }

    // Unknown strings fall through to Note instead of panicking.
    assert_eq!(Kind::parse_or_note(""), Kind::Note);
    assert_eq!(Kind::parse_or_note("DECISION"), Kind::Note); // case-sensitive
    assert_eq!(Kind::parse_or_note("preference"), Kind::Note);
}

#[test]
fn split_accepts_crlf_line_endings() {
    let raw = "---\r\nid: a1b2c3d4\r\nkind: note\r\nrepo: r\r\ntags: []\r\nauthor: a\r\ncreated: 2026-05-17T00:00:00Z\r\nquality: 3\r\nschema: 1\r\ncontent_hash: x\r\nreferences: {symbols: [], files: []}\r\nrelations: {supersedes: [], conflicts_with: [], derived_from: []}\r\n---\r\nhello body\r\n";
    let (fm, body) = Frontmatter::split(raw).unwrap();
    assert_eq!(fm.id, "a1b2c3d4");
    assert_eq!(body, "hello body\n");
}

#[test]
fn split_keeps_a_crlf_body_under_an_lf_fence() {
    let raw = "---\nid: a1b2c3d4\nkind: note\nrepo: r\ntags: []\nauthor: a\ncreated: 2026-05-17T00:00:00Z\nquality: 3\nschema: 1\ncontent_hash: x\nreferences: {symbols: [], files: []}\nrelations: {supersedes: [], conflicts_with: [], derived_from: []}\n---\nline one\r\nline two\r\n";
    let (_, body) = Frontmatter::split(raw).unwrap();
    assert_eq!(body, "line one\r\nline two\r\n");
}
