# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.62.0] - 2026-12-02

### Changed

- share five helpers, measure cargo-dupes on prod code ([#417](https://github.com/Falconiere/comemory/pull/417))

## [0.61.0] - 2026-11-18

### Changed

- remove redundant quality-gate work ([#415](https://github.com/Falconiere/comemory/pull/415))

## [0.60.0] - 2026-10-31

### Added

- unify automatic embeddings and folder indexing ([#412](https://github.com/Falconiere/comemory/pull/412))

### Changed

- consolidate indexing and vector helpers

### Fixed

- update libz-sys to patched build script
- keep diagnostics out of release notes
- bound Linux compiler memory

## [0.59.0] - 2026-10-28

### Changed

- name the seconds-per-day divisor shared by day-age math

## [0.58.0] - 2026-10-27

### Added

- install and setup support for muse, cursor-agent and hermes ([#408](https://github.com/Falconiere/comemory/pull/408))

## [0.57.2] - 2026-10-27

### Added

- resume, cross-compiled Linux builds and release-plz notes; pin Rust 1.99.1 ([#406](https://github.com/Falconiere/comemory/pull/406))

### Fixed

- never archive a slash-command project skill; rename manual-deploy to /deploy ([#405](https://github.com/Falconiere/comemory/pull/405))
- stop refusing glibc hosts that have musl installed ([#403](https://github.com/Falconiere/comemory/pull/403))

## [0.57.1] - 2026-10-25

### Fixed

- run the sync daemon under a process supervisor, not a persistent LaunchAgent or systemd unit, when its data directory is under a temporary root ([#397](https://github.com/Falconiere/comemory/pull/397))
- emit Codex-valid PreCompact hook output, so compaction under Codex no longer fails with "invalid PreCompact hook JSON output" ([#400](https://github.com/Falconiere/comemory/pull/400))

## [0.57.0] - 2026-10-06

### Added

- export and import one project bundle between two data directories ([#392](https://github.com/Falconiere/comemory/pull/392))

## [0.56.0] - 2026-10-02

### Added

- submit, list and show plan proposals over CLI, HTTP and MCP ([#390](https://github.com/Falconiere/comemory/pull/390))

## [0.55.0] - 2026-09-29

### Added

- attach and page typed evidence over CLI, HTTP and MCP ([#393](https://github.com/Falconiere/comemory/pull/393))

## [0.54.0] - 2026-09-29

### Added

- archive, restore, pause and resume a project over CLI and HTTP ([#391](https://github.com/Falconiere/comemory/pull/391))
- page a project's activity log over CLI, HTTP and MCP ([#389](https://github.com/Falconiere/comemory/pull/389))
- read a project's committed plan over CLI, HTTP and MCP ([#387](https://github.com/Falconiere/comemory/pull/387))
- make every project mutation idempotent with command receipts ([#388](https://github.com/Falconiere/comemory/pull/388))
- emit body-free project change notifications from a durable change feed ([#386](https://github.com/Falconiere/comemory/pull/386))
- require an actor and capability envelope at every project core ([#385](https://github.com/Falconiere/comemory/pull/385))
- create, show and list a project charter offline over CLI, HTTP and MCP ([#383](https://github.com/Falconiere/comemory/pull/383))

## [0.53.3] - 2026-09-28

### Added

- declare the fourteen project tables, migration 0031 and their rebuild copy ([#381](https://github.com/Falconiere/comemory/pull/381))

## [0.53.2] - 2026-09-28

### Fixed

- count a peer's shared code symbols in code_symbols ([#373](https://github.com/Falconiere/comemory/pull/373))

## [0.53.1] - 2026-09-28

### Fixed

- use repository policy protocol for managed replica requests ([#359](https://github.com/Falconiere/comemory/pull/359))

## [0.53.0] - 2026-09-28

### Added

- port the 22-code project error vocabulary through classify ([#358](https://github.com/Falconiere/comemory/pull/358))

## [0.52.1] - 2026-09-28

### Added

- gate the HTTP API guide against the route table ([#355](https://github.com/Falconiere/comemory/pull/355))

## [0.52.0] - 2026-09-28

### Added

- preserve replica state through bootstrap, rebuild, purge and recovery ([#307](https://github.com/Falconiere/comemory/pull/307))

### Fixed

- wait for launchd to drop a booted-out job before re-bootstrapping ([#314](https://github.com/Falconiere/comemory/pull/314))
- follow the linked Homebrew keg after brew upgrade ([#312](https://github.com/Falconiere/comemory/pull/312))

## [0.51.0] - 2026-09-27

### Added

- start and verify the required daemon after every managed install or update ([#308](https://github.com/Falconiere/comemory/pull/308))

## [0.50.0] - 2026-09-27

### Added

- make the sync daemon required, resident and self-healing ([#303](https://github.com/Falconiere/comemory/pull/303))

### Changed

- reduce test-suite turnaround ([#302](https://github.com/Falconiere/comemory/pull/302))

## [0.49.1] - 2026-09-25

### Fixed

- handle stale v2-stamped auth credentials ([#299](https://github.com/Falconiere/comemory/pull/299))

## [0.49.0] - 2026-09-25

### Added

- drain durable push/pull backlogs over replica-v1 ([#295](https://github.com/Falconiere/comemory/pull/295))

### Fixed

- recover historical repository approval databases ([#297](https://github.com/Falconiere/comemory/pull/297))

## [0.48.0] - 2026-09-24

### Added

- replicate feedback and activity as events counted once ([#293](https://github.com/Falconiere/comemory/pull/293))

## [0.47.0] - 2026-09-24

### Added

- keep every hooked repo indexed and synced from any cwd ([#292](https://github.com/Falconiere/comemory/pull/292))
- replicate document revisions under a portable identity ([#289](https://github.com/Falconiere/comemory/pull/289))

## [0.46.0] - 2026-09-23

### Added

- replicate a code index as whole generations, never as source ([#287](https://github.com/Falconiere/comemory/pull/287))

## [0.45.0] - 2026-09-22

### Added

- capture every memory mutation and recover an interrupted write ([#274](https://github.com/Falconiere/comemory/pull/274))

## [0.44.0] - 2026-09-22

### Added

- add the replica-v1 journal, receipts and server-ordered protocol ([#272](https://github.com/Falconiere/comemory/pull/272))

## [0.43.2] - 2026-09-21

### Added

- add the real-process replication harness ([#259](https://github.com/Falconiere/comemory/pull/259))

## [0.43.1] - 2026-09-21

### Fixed

- reserve the writer before the index-code walk ([#246](https://github.com/Falconiere/comemory/pull/246))

## [0.43.0] - 2026-09-21

### Added

- record every agent-visible command run and serve it as a live feed ([#244](https://github.com/Falconiere/comemory/pull/244))

## [0.42.1] - 2026-09-20

### Added

- expose architecture model tools ([#241](https://github.com/Falconiere/comemory/pull/241))

## [0.42.0] - 2026-09-20

### Added

- enforce repository policy ([#237](https://github.com/Falconiere/comemory/pull/237))

## [0.41.0] - 2026-09-20

### Added

- model a repo's components as drawable, synced JSON ([#238](https://github.com/Falconiere/comemory/pull/238))

## [0.40.0] - 2026-09-20

### Added

- install shell completions automatically ([#236](https://github.com/Falconiere/comemory/pull/236))
- add agent transport with safe concurrent sessions ([#233](https://github.com/Falconiere/comemory/pull/233))

### Fixed

- never offer a worktree row as a repository to the platform ([#234](https://github.com/Falconiere/comemory/pull/234))

## [0.39.0] - 2026-09-19

### Removed

- remove external reranking, keep the retrieval-quality instrumentation ([#231](https://github.com/Falconiere/comemory/pull/231))

## [0.38.0] - 2026-09-19

### Added

- export reviewed relevance datasets with grouped splits ([#210](https://github.com/Falconiere/comemory/pull/210)) ([#225](https://github.com/Falconiere/comemory/pull/225))
- optional learned reranking across every search surface ([#226](https://github.com/Falconiere/comemory/pull/226))

## [0.37.0] - 2026-09-18

### Added

- persist candidate observations and version-bound judgments ([#224](https://github.com/Falconiere/comemory/pull/224))
- optional Python reference reranker backend ([#223](https://github.com/Falconiere/comemory/pull/223))
- domain-aware retrieval benchmark and candidate observation contract ([#220](https://github.com/Falconiere/comemory/pull/220))
- versioned reranker command protocol and bounded process runner ([#219](https://github.com/Falconiere/comemory/pull/219))

## [0.36.0] - 2026-09-18

### BREAKING

- build supported runtime queries with toolu-orm ([#216](https://github.com/Falconiere/comemory/pull/216))

## [0.35.1] - 2026-09-18

### Fixed

- paged search is non-deterministic on tied scores ([#203](https://github.com/Falconiere/comemory/pull/203))

### Fixed

- paged search no longer returns a different row across identical runs: a
  tracked retrieval bumps ACT-R access counts only for a page at the head of
  the ranking, so a page past the head no longer reinforces itself
  ([#201](https://github.com/Falconiere/comemory/issues/201))

## [0.35.0] - 2026-09-18

### Changed

- retire legacy layers and enforce the final domain structure ([#198](https://github.com/Falconiere/comemory/pull/198))

## [0.34.0] - 2026-09-18

### Changed

- remove storage callbacks into domain services ([#197](https://github.com/Falconiere/comemory/pull/197))
- separate agent installation and setup from CLI delivery ([#196](https://github.com/Falconiere/comemory/pull/196))
- group health, retention, rebuild and upgrade operations ([#195](https://github.com/Falconiere/comemory/pull/195))
- consolidate feedback, evaluation and ranking learning ([#194](https://github.com/Falconiere/comemory/pull/194))
- group search, context and unified retrieval ([#193](https://github.com/Falconiere/comemory/pull/193))
- move graph algorithms and query assembly out of adapters ([#188](https://github.com/Falconiere/comemory/pull/188))
- isolate session capture and distillation ([#191](https://github.com/Falconiere/comemory/pull/191))
- consolidate authentication, sync and workspace watching ([#190](https://github.com/Falconiere/comemory/pull/190))
- consolidate memory lifecycle and reference handling ([#189](https://github.com/Falconiere/comemory/pull/189))
- consolidate document extraction and source indexing ([#187](https://github.com/Falconiere/comemory/pull/187))
- group code indexing, repositories and Git hooks ([#186](https://github.com/Falconiere/comemory/pull/186))
- extract transport-neutral context and shared primitives ([#184](https://github.com/Falconiere/comemory/pull/184))
- define staged architecture guardrails ([#182](https://github.com/Falconiere/comemory/pull/182))

## [0.33.0] - 2026-09-17

### Added

- add the comemory setup onboarding command ([#163](https://github.com/Falconiere/comemory/pull/163))

### Fixed

- stop stale reindex hooks from registering every worktree as a repo ([#162](https://github.com/Falconiere/comemory/pull/162))

## [0.32.4] - 2026-09-16

### Fixed

- optimize graph and listing queries ([#160](https://github.com/Falconiere/comemory/pull/160))

## [0.32.3] - 2026-09-16

### Added

- serve indexed source and make AGENTS.md canonical ([#158](https://github.com/Falconiere/comemory/pull/158))

## [0.32.2] - 2026-09-16

### Fixed

- carry the pipeline score onto every bundled memory row ([#155](https://github.com/Falconiere/comemory/pull/155))
- never cite a file: URL or dot-relative path as a code reference ([#156](https://github.com/Falconiere/comemory/pull/156))

## [0.32.1] - 2026-09-16

### Fixed

- file every linked worktree under its main repo's label ([#151](https://github.com/Falconiere/comemory/pull/151))

## [0.32.0] - 2026-09-15

### Added

- push the code index to the workspace, right after login ([#150](https://github.com/Falconiere/comemory/pull/150))
- install standalone Claude Code and Codex integrations ([#148](https://github.com/Falconiere/comemory/pull/148))

## [0.31.0] - 2026-09-15

### Added

- sync every memory, push inline, and follow changes live ([#146](https://github.com/Falconiere/comemory/pull/146))

## [0.30.0] - 2026-09-14

### Fixed

- keep pushed_seq on gate rejects and backfill sync_log ([#144](https://github.com/Falconiere/comemory/pull/144))

## [0.29.0] - 2026-09-14

### Added

- near-RT 5s poll + wake-on-save ([#142](https://github.com/Falconiere/comemory/pull/142))
- require user-level OS daemon for auto-sync ([#141](https://github.com/Falconiere/comemory/pull/141))

## [0.28.2] - 2026-09-14

### Fixed

- enable reqwest rustls for https platforms ([#139](https://github.com/Falconiere/comemory/pull/139))

## [0.28.1] - 2026-09-12

### Added

- declare the schema with toolu-orm and move migrations to migrations/ ([#136](https://github.com/Falconiere/comemory/pull/136))

## [0.28.0] - 2026-09-12

### Added

- store caller-supplied feedback provenance ([#133](https://github.com/Falconiere/comemory/pull/133))

## [0.27.0] - 2026-09-12

### Added

- state the content-addressed save contract and report insert vs overwrite ([#132](https://github.com/Falconiere/comemory/pull/132))

## [0.26.0] - 2026-09-10

### Added

- client session capture for Slice 3 ([#127](https://github.com/Falconiere/comemory/pull/127))

## [0.25.0] - 2026-09-10

### Added

- distill explicit saves into platform candidates ([#122](https://github.com/Falconiere/comemory/pull/122))
- expose memory author on list and show ([#123](https://github.com/Falconiere/comemory/pull/123)) ([#125](https://github.com/Falconiere/comemory/pull/125))

## [0.24.0] - 2026-09-10

### BREAKING

- scope the cloud key to an organization and sync at login

### Fixed

- report the save before waiting on its push; cover off_runtime

## [0.23.0] - 2026-09-10

### Fixed

- mint a device key on `comemory auth login`

## [0.22.1] - 2026-09-10

### Fixed

- repair a clock-derived flake; refactor(store): extract chokepoint duplication ([#116](https://github.com/Falconiere/comemory/pull/116))

## [0.22.0] - 2026-09-09

### Changed

- move the last api SQL behind store::, closing the leak ([#112](https://github.com/Falconiere/comemory/pull/112))
- move api indexing and search SQL behind store:: ([#111](https://github.com/Falconiere/comemory/pull/111))
- move api reporting and lifecycle SQL behind store:: ([#110](https://github.com/Falconiere/comemory/pull/110))
- move rebuild's ATTACH copy and history reads behind store:: ([#109](https://github.com/Falconiere/comemory/pull/109))
- move cli, prune and eval SQL behind store:: helpers ([#108](https://github.com/Falconiere/comemory/pull/108))
- move retrieval SQL behind store:: helpers ([#107](https://github.com/Falconiere/comemory/pull/107))
- move stats table CRUD behind store:: ([#106](https://github.com/Falconiere/comemory/pull/106))
- move graph algorithm SQL behind store:: helpers ([#105](https://github.com/Falconiere/comemory/pull/105))
- move the edges table CRUD into store::edges ([#104](https://github.com/Falconiere/comemory/pull/104))
- move SQLITE_BUSY and repo_marker reads behind store:: ([#103](https://github.com/Falconiere/comemory/pull/103))
- re-export Connection so callers stop naming rusqlite ([#102](https://github.com/Falconiere/comemory/pull/102))

## [0.21.0] - 2026-09-07

### Added

- add Slice 2 cloud sync for org workspaces

### Fixed

- move fixture MAX_BODY to module scope
- hoist MemoryStore and harden platform fixture
- harden sync platform fixture per review
- silence clippy on loopback platform tests
- wire sync.import into AC-4 mutating sweep
- bump schema version pins for v16 sync
- clear clippy denials in Slice 2 tests
- unbreak Slice 2 test compiles and CLI docs

## [0.20.0] - 2026-09-07

### Added

- add workspace-key device login CLI

### Fixed

- tighten auth asserts and header validation
- drop redundant cmk_ length assert
- harden fetch tempfile exclusivity
- tighten fetch argv/headers per review
- harden fetch tempfile and address review

## [0.19.0] - 2026-09-07

### Added

- add a hand-written installer and `comemory upgrade`

### Fixed

- track install.sh and harden the upgrade download path

## [0.18.2] - 2026-09-06

### BREAKING

- parse the severity gate with awk, and catch breaking footers

### Fixed

- stop the await-review gate from skipping every build job

## [0.18.1] - 2026-09-04

### Added

- publish a multi-arch container image to GHCR on every tag

### Fixed

- drop the unreachable leg-count guard in the manifest job
- address PR review feedback on the container image

## [0.18.0] - 2026-09-02

### BREAKING

- remove the interactive terminal explorer
- implement the console API spec and drop the embedded web viewer

### Changed

- read the marker join by column name
- make the repo scope's precedence the expression itself
- make the reviewer's recurring findings structurally impossible

### Fixed

- state the EPIPE mechanism exactly, close stdin explicitly in the test
- tolerate a command that never reads its stdin
- address PR review feedback, round 2
- address PR review feedback
- run the index-running pre-check on the async side
- address PR review feedback
- do not let a failed symbol count look like an empty repo
- report the stale index from update and restore too
- carry the derived-staleness signal through apply
- keep the repos inventory when its overlay fails
- report the delete's stale index, and pin the canonical hook name
- act on the five findings from the last round
- clear the last of the review's real findings
- address the PR #82 review round 2
- address the PR #82 review round
- use Duration::from_mins for the two job-poll deadlines
- finish the console-api review fixes and their tests

### Internal

- plan the agent token-efficiency benchmark
- scenario catalog with CLI and HTTP journeys; drop pointless tests
- switch the PR reviewer to MiniMax-M3
- update every dependency to its latest release
- keep agent scratch out of the reviewed diff
- state the two rules the reviewer keeps misreading
- refuse a review that did not finish
- say what the `/api/*` guard actually does
- stop paying for runs nobody will read
- gate the other workflows on a review with zero findings
- run the other workflows only after the code review succeeds
- cover what `--mode full` actually costs
- assert the NotFound id and the single co_activated edge
- make the read-only "no memory written" check non-vacuous
- pin the ladder tier, the history allowlist, and the patch document
- pin the SSE terminal payload and the detail-less error
- swap the reviewer to x-ai/grok-4.3
- stop AC-18's survival check riding a poisoned connection
- make the code review advisory (FAIL_ON: none)
- tighten four more assertions from the round-4 review
- tighten the assertions the round-3 review named
- ignore .claude local files

## [0.17.0] - 2026-09-01

### Added

- close the CLI/API gaps behind the comemory.io console design

### Changed

- gate every retrieval leg at the call site, uniformly

### Fixed

- make --lang actually narrow the code leg
- make the reinforcement toggle actually gate reinforcement
- address the CI review's actionable findings

### Internal

- assert the seeded id, not just a non-empty result
- add the colocated api-layer suite
- prove domain exclusion against a NON-EMPTY corpus
- trim an over-explained comment on the two id shapes
- make the document leg's domain guard visible at the call site
- drop a leftover unused binding in the underscore regression test
- name the serve hooks test for what it actually asserts

## [0.16.1] - 2026-08-27

### Fixed

- document why the concurrency group and raw tag inputs are safe
- address PR review feedback
- call release-finalize from release.yml instead of on:release
- trigger release-finalize on the Release workflow, not on:release
- address PR review feedback (round 2)
- address PR review feedback

### Internal

- add the get.comemory.io one-liner, fix the checksum asset name

## [0.16.0] - 2026-08-08

### Added

- guarantee data survives a schema change across releases

### Fixed

- address PR review feedback
- resolve 8 re-review findings on migration safety
- resolve 14 pre-push review findings on migration safety

## [0.15.0] - 2026-08-07

### Added

- HTTP API parity for comemory serve — every CLI subcommand as /api/v1 ([#71](https://github.com/Falconiere/comemory/pull/71))

### Changed

- adopt the toolu-conventions Rust stack (colocated tests, no mod.rs barrels, vendored guardrails) ([#72](https://github.com/Falconiere/comemory/pull/72))

## [0.14.3] - 2026-08-06

### Internal

- mint release-plz tokens from the publish App ([#69](https://github.com/Falconiere/comemory/pull/69))

## [0.14.2] - 2026-08-06

### Internal

- read the tap App credentials from HOMEBREW_APP_* secrets ([#67](https://github.com/Falconiere/comemory/pull/67))

## [0.14.1] - 2026-08-03

### Fixed

- make days_since phase-independent ([#62](https://github.com/Falconiere/comemory/pull/62))

## [0.14.0] - 2026-08-02

### Added

- lexical document domain — registry, extraction, unified search (increment 1) ([#59](https://github.com/Falconiere/comemory/pull/59))

## [0.13.2] - 2026-08-01

### Internal

- upgrade code-review action v3 -> v6

## [0.13.1] - 2026-08-01

### Internal

- restore Linux build targets

## [0.13.0] - 2026-07-29

### Added

- advisory near-duplicate cluster report
- bootstrap CIs + edge-linked golden corpus + preflight guard
- widened tune pools + seeded sampled search + bandit arm-id v2
- comemory edges — lexical search over the relation graph
- edge_fts triplet index + unified derived-artifact refresh
- memory PageRank as fifth rerank prior + refresh triggers
- memory PageRank — migration 0011 + memory_rank module + shared boost helpers
- --since/--until/--as-of on search and context + docs
- created-date scoping across all legs + as-of supersede semantics
- graph-expansion candidate leg (third RRF leg)
- graph-leg retrieval knobs + sub-50-line helper split

### Changed

- drop the unused async and record the SQL audit note
- split memory FTS ladder into fts_memory + scope/when modules

### Fixed

- index the bootstrap resample and widen the empty-pool test
- address PR review feedback

### Internal

- prove read-only per row and per file
- explain how the golden floors are chosen
- pin bm25 weights and extract the applied-config assertion
- assert applied tune config through the real parser
- tighten ScoreKey and sample_seed doc comments
- address PR review feedback — injection invariant + benign-race note
- pin iso_format <-> datetime() contract in live_superseder doc
- address PR review feedback — error echo + Copy invariant
- address PR review feedback — SQL-safety invariants
- graph-leg e2e coverage + docs sync
- baseline SMOKE_QUERIES ids+order snapshot

## [0.12.1] - 2026-07-21

### Internal

- drop HOMEBREW_TAP_TOKEN, document GitHub App tap auth
- mint homebrew-tap token via GitHub App instead of PAT

## [0.12.0] - 2026-07-20

### Added

- search→edit auto-reward and eval-gated bandit

### Changed

- rustfmt import order for SplitMix64

### Fixed

- disable access tracking in context pagination harness
- end ranked borrow before confirm eval
- make sample_beta always return a finite [0,1] draw
- clamp non-finite Thompson draws to 0.5
- expect schema v10 after bandit migration

### Internal

- assert DB schema version in v10 bandit test

## [0.11.1] - 2026-06-21

### Fixed

- deterministically disable tracking in pagination-stability test

## [0.11.0] - 2026-06-21

### Added

- versioned-pointer code references for memories
- 3D graph, NL file search, read-only editor, navigable search JSON
- automate releases via release-plz Release-PR bot

### Fixed

- enable release-plz git_only so it cuts releases
- match release-plz tag pattern to v* tag history
- surface git faults in ref anchor capture
- align v8 migration test with v9 schema version
- address code-review findings on /api/search + nav metadata
- stop ignoring the tracked .claude/tmp/.gitkeep
- use the secret name RELEASE_PLZ_TOKEN that is actually set

### Internal

- ignore .serena/ MCP project cache
- pin code-review action to @v3
- use openrouter deepseek-v4-pro provider
- use direct MiniMax M3 provider + 15m timeout
- pin code-review action to @v2 (was @main, hung without a timeout)
- code review via toolu-ghactions/code-review@main

## [0.10.1] - 2026-06-17

_Patch: read commands no longer fail with `database is locked`._

### Fixed

- **`sqlite: database is locked` on `comemory search` (and other read
  commands).** Every `connection::open` ran a schema-version UPSERT
  unconditionally, so a nominally read-only command took SQLite's single
  WAL write lock and could fail against a concurrent writer (e.g. a
  detached `maintain`). The version write is now skipped when the schema
  is already current, so an open on a current schema performs zero
  writes. `busy_timeout` is also now set before the `journal_mode=WAL`
  pragma so the WAL conversion on a fresh DB waits instead of racing to a
  lock error.

## [0.10.0] - 2026-06-15

_Interactive TUI explorer._

### Added

- **`comemory tui` — read-only interactive terminal explorer.** A ratatui front
  end over the existing retrieval pipeline: live lexical search as you type
  (FTS5, no embedder) across the Memory and Code tabs, a preview pane, and
  optional Memory-tab semantic enrich (`Ctrl-S`) via a configured embed command
  (`--embed-cmd` / `COMEMORY_EMBED_CMD`, run as `sh -c`, query on stdin →
  `{"embedding":[..]}` on stdout). Results match `search` / `search-code`; the
  TUI adds no ranking. A dedicated worker thread owns the SQLite connection and
  the async loop discards stale results by generation `seq`. Querying is
  read-only (`track=false` — no `retrieval_log` / `access_count` writes). The UI
  renders to stderr and reserves stdout for the Enter-selected id
  (`id=$(comemory tui)`); `--json` and a non-interactive terminal are rejected
  with `EX_CONFIG`.

### Internal

- **Criterion perf suite + committed golden eval gate.** A real `criterion`
  benchmark harness and a checked-in golden eval set so `comemory eval`'s
  retrieval quality (recall@k, MRR) and end-to-end performance are guarded in
  CI against regressions.

## [0.9.0] - 2026-06-15

_Auto-reinforcement + pagination._

### Added

- **Auto-reinforcement (Phase 0+1).** comemory now learns from git activity:
  commits that touch files a memory references reinforce that memory
  automatically — no manual `comemory feedback`. During `index-code` a
  triple-channel reward is harvested deterministically — a weighted
  `co_activated` edge, an ACT-R activation bump, and a confidence-gated
  (crossing-once at edge weight ≥ 2) Bayesian `used` increment — idempotent via
  the existing co-change `last_mined_commit` cursor. Implicit feedback is
  provenance-tagged (`auto_coactivation`, sentinel query id) and excluded from
  the golden-set harvest. Migration `0008` adds the `co_activated` edge kind +
  `feedback_events.provenance`; `comemory rebuild` preserves the earned state.
  `context` now also reinforces code-ref `access_count` (parity with
  `search-code`), via a de-duplicated `code_row::record_access`.
- **Pagination across data-returning commands.** `--limit`/`--offset` on
  `search`, `search-code`, `context`, `list`, `graph`, `prune`, `ast`. Ranked
  retrieval pages stably within a bounded window
  (`retrieval.max_page_window`, env `COMEMORY_RETRIEVAL_MAX_PAGE_WINDOW`,
  default 200): the pipeline diversifies over a prefix-sized pool then slices
  `[offset, offset+limit]`, so pages never drift (RRF/MMR top-prefix is
  stable as the pool grows). `list` now reads the SQLite mirror with
  pushed-down repo/kind filters + SQL `LIMIT/OFFSET` instead of scanning every
  markdown file.

### Changed

- > **BREAKING (`--json` output shape).** Data-returning commands now emit a
  > paginated envelope:
  >
  > - `ast` and `list` change from a bare JSON array to a `Page` envelope
  >   `{items, limit, offset, total, has_more}`.
  > - `search`/`search-code` keep `{hits, query_id?}` and gain
  >   `limit, offset, has_more, total` (the in-window ranked count).
  > - `graph` gains `{nodes, edges, limit, offset, total, has_more}` (edge-windowed,
  >   nodes derived from the page); `prune` wraps `stale_code_files` /
  >   `low_value_memories` as `Page` envelopes (`orphan_edges` stays a count).
  > - `serve` `GET /api/graph` returns the full graph when `limit`/`offset` are
  >   absent (unchanged) and a paginated subgraph when either is present.
  > - `prune --apply` still acts on the full candidate set regardless of
  >   `--limit`/`--offset`.
- `--k` on retrieval commands gains a `--limit` alias; `--k 0` / `--limit 0`
  now means "all within the window" (previously `--k 0` was rejected).

### Fixed

- **`index-code` no longer aborts on duplicate symbol keys.** Minified/bundled
  sources (e.g. a tracked `web/dist` SPA bundle) pack many one-letter
  `function` expressions onto a single physical line; two such symbols share an
  identifier *and* a start line, which is indistinguishable under the
  `code_symbols` UNIQUE(repo, path, symbol, line_start) key. Extraction now
  collapses same-`(name, line_start)` symbols to the first occurrence, so a
  whole-repo `index-code` over such a tree completes instead of failing the
  transaction with `UNIQUE constraint failed: code_symbols…`.
- **`lazy` auto-reindex is now wired.** `0.8.3` reported the `lazy`
  `COMEMORY_INDEXING_AUTO_REINDEX` mode as unwired (behaving like `off`); it is
  now fully wired — `search-code` / `context` spawn a detached, non-blocking
  `index-code` when the repo HEAD moved since the last index, then search the
  current index immediately, debounced by `auto_reindex_threshold_ms`
  (default 200 ms). See [`docs/guides/auto-reindex.md`](docs/guides/auto-reindex.md).

## [0.8.4] - 2026-06-14

_Test-confidence + lang-quality migration. Internal test infrastructure, CI,
and conventions. The published binary is functionally unchanged from 0.8.3 —
the two `src/` changes are behavior-preserving (a panic-free
`graph::cross_link` regex and a `tty::write_header` extraction)._

### Added

- **Test-confidence program.** Measure-first tooling —
  `scripts/{coverage-check,mutation-check,eval-check}.sh` (a cargo-llvm-cov
  line-coverage floor, diff-scoped/nightly cargo-mutants, lexical eval) with
  `just coverage|mutation|eval` and committed baselines (85% line coverage,
  the mutant-survivor list), plus real-data tests that kill 12 of 14 baseline
  survivors in graph/memory/output.

### Changed

- **Adopted the lang-quality Rust standard repo-wide.** Flattened the nested
  test layout to flat dunder mirrors (`tests/<a>__<b>.rs`, 100 binaries) with
  every test file ≤300 code lines; re-pointed the gate scripts
  (`tests-mirror-check` flat mapping, `module-size-check` 300-code-line `src/`
  cap, `no-bypass-check` full `.expect()` ban) and `CLAUDE.md`. Limits set via
  `.claude/claudness.config.json`.
- Purged the one `src/` `.expect()` (the `cross_link` regex now compiles into a
  non-panicking `Lazy<Option<Regex>>`); no behavior change.
- Extracted `output::tty::write_header` from `header()` — a behavior-preserving
  seam that lets the header path be tested without a TTY.

### Internal

- **CI gates.** `test.yml` (check-all → coverage floor → eval) and
  `mutation.yml` (diff-scoped report-only on PRs + a nightly full run).

## [0.8.3] - 2026-06-13

_Docs only. The published binary is unchanged from 0.8.0–0.8.2._

### Fixed

- **Documentation audit.** Corrected stale/misleading docs: `architecture.md`
  §8 now states the `lazy` auto-reindex mode is unwired (behaves like `off`)
  and drops the false `comemory doctor` staleness-report claim; added the v7
  `serve`/`graph` subsystems and `repo_marker.root_path` to the component
  map; removed two dead `docs/superpowers/` links. Rewrote `docs/bench/`
  (it described a removed v0.1 LanceDB/nomic harness). Fixed `CLAUDE.md`
  (`[workspace.metadata.dist]`, dropped the non-existent `auto-lint.sh`
  hook, `just qa` + machete, unpublished `cargo install comemory` →
  `cargo install --path .`). `README.md` install-hooks wording + a measured
  v0.8 binary-size row.

## [0.8.2] - 2026-06-13

_Remove Claude Code plugin. Repo tooling only. The published binary is
unchanged from 0.8.0/0.8.1._

### Removed

- **Claude Code plugin** (`integrations/claude-code/`) and its
  `just claude-plugin-*` recipes. comemory is a standalone CLI again and
  carries no editor/agent integration. The 0.8.1 plugin remains available
  at the `v0.8.1` tag for anyone who wants it.

## [0.8.1] - 2026-06-12

_Claude Code plugin. Repo tooling only. The published binary is unchanged
from 0.8.0 — the plugin lives entirely under `integrations/` and is not
compiled into the crate._

### Added

- **Claude Code plugin** (`integrations/claude-code/`) wrapping the
  `comemory` CLI: a single `comemory.sh` wrapper (sole authority for
  git-repo scoping + missing-binary fail-soft), a SessionStart auto-recall
  hook, `save` / `recall` / `search-code` skills, an `uninstall.sh` with a
  typed-confirmation data purge, and `bats` tests against the real binary.
  `just claude-plugin-*` recipes install/remove/test it.

### Changed

- Documented the plugin in `docs/architecture.md`, `docs/cli-reference.md`,
  and the README.

## [0.8.0] - 2026-06-12

_Edition 2024 + leaner release builds. Build, packaging, and toolchain
hardening. No CLI behavior changes._

### Changed

- **`[profile.dist]` now uses fat LTO** (was thin), so prebuilt release
  tarballs and the Homebrew bottle match local `cargo build --release`
  codegen quality (`codegen-units = 1`, `strip = "symbols"`,
  `panic = "abort"`, all inherited from `[profile.release]`). Trade-off:
  release CI is slower per target.
- Migrated the crate to **Rust edition 2024** (`rust-version = "1.95"`
  clears the edition's 1.85 rustc floor). Mechanical migration only:
  import reordering, let-chains, and `unsafe { … }` around
  `std::env::set_var/remove_var` in tests as edition 2024 requires.

### Removed

- **Dropped the `x86_64-apple-darwin` (Intel macOS) prebuilt target.**
  Supported prebuilt targets are now `aarch64-apple-darwin`,
  `x86_64-unknown-linux-gnu`, and `aarch64-unknown-linux-gnu`. Intel-Mac
  users install from source via `cargo install --path .`.

## [0.7.0] - 2026-06-12

_Interactive web viewer + editor. Adds `comemory serve`: a loopback-only
web app for exploring the code graph and viewing, editing, and saving
indexed source files — a live complement to the static `graph --format
html` export, served from a single binary with no Node toolchain or
network at runtime._

### Added

- **`comemory serve`.** An axum server bound to `127.0.0.1` on an
  ephemeral port (override with `--port`), hosting a React/Vite/Tailwind
  single-page app embedded in the binary via `rust-embed`. The graph
  payload reuses a shared `cli::graph::build_code_graph`, so the served
  and static renderers cannot drift. The access URL (carrying a
  per-session token) prints via the output module — visible without
  `RUST_LOG`, machine-readable under `--json`. `--open` launches a
  browser; `--read-only` disables writes (PUT → 405).
- **In-browser editing.** CodeMirror 6 editor with `If-Match` optimistic
  concurrency keyed on the git blob OID, an editable-extension allowlist,
  a 5 MiB size cap, and atomic temp-file writes that preserve the original
  file's permissions.
- **`--root <repo>=<path>`** on `serve` overrides the persisted working-tree
  root (and covers pre-v7 repos whose root is `NULL`).

### Changed

- **v7 migration:** a nullable `repo_marker.root_path` column persisting the
  absolute working-tree root at index time (`canonicalize(--path)`) — the
  exact base `code_symbols.path` is relative to, so `serve` can resolve
  `file:<repo>:<path>` ids back to on-disk files. Idempotent; pre-v7 repos
  read `NULL` and rely on `--root`.

### Security

- Loopback-only bind, a 256-bit per-session token required on `/` and
  `/api/*` (compared in constant time), a `Host`-header guard
  (DNS-rebinding defense), default-deny CORS, and a single
  canonicalize-and-contain chokepoint (`id_to_abs_path`) that rejects
  `..`/absolute/symlink escapes. The token is set as an HttpOnly
  `SameSite=Strict` cookie and stripped from the URL after first load
  (`history.replaceState` + `Referrer-Policy: no-referrer`) so it does not
  persist in history or `Referer`. The raw embedded shell (with its
  `__COMEMORY_TOKEN__` sentinel) is never served — `GET /index.html`
  redirects to the token-substituted `/`.

### Internal

- Embedded frontend assets are `rust-embed` gzip-compressed
  (`compression` feature) to offset the bundle's contribution to binary
  size.

## [0.6.0] - 2026-06-12

_WebGL graph viewer. Replaces the `comemory graph --format html` viewer
with a WebGL-rendered stack for smooth interaction on larger graphs. No
CLI, schema, or data change — same JSON payload inlined into the page._

### Changed

- **HTML graph viewer → sigma.js v3 + graphology + ForceAtlas2.** WebGL
  rendering (pan/zoom/hover stay at 60fps with headroom to ~100k nodes)
  replaces the cytoscape.js Canvas viewer. ForceAtlas2 runs on
  `requestAnimationFrame` so layout animates without blocking the main
  thread. WebGL2 is chosen over WebGPU libraries (still browser-gated)
  and over GPU-sim libraries that trade away styling/labels/interaction.
  The `imports`/`co_changed` toggles, click-to-focus neighborhood
  dimming, and PageRank-scaled node sizing are preserved. The Rust
  `to_html` path is unchanged — the graph JSON is still inlined at
  `__GRAPH_DATA__` with the same `</`, U+2028/U+2029 escaping.
- `co_changed` edges now render solid orange rather than dashed (sigma
  core has no dashed-edge program); layout force-animates then settles
  over a fixed frame budget instead of laying out instantly.

### Security

- The three CDN `<script>` tags now carry Subresource Integrity
  (`integrity` sha384 + `crossorigin="anonymous"`): a tampered or cached
  bundle fails the integrity check instead of executing arbitrary JS.

### Fixed

- ForceAtlas2 is loaded from the `graphology-library` UMD bundle
  (`graphologyLibrary.layoutForceAtlas2`); the standalone
  `graphology-layout-forceatlas2` package ships no UMD build, so its
  `dist/` URL 404'd and the viewer fell through to the error overlay.
- The viewer surfaces a clear `#err` overlay (and logs via
  `console.error`) on a CDN-load failure or a mid-render Sigma/WebGL
  init error, instead of leaving a blank canvas.

## [0.5.0] - 2026-06-12

_Code-graph export. Surfaces the code-connection graph mined by
`index-code` (the `imports` + `co_changed` edges, with file nodes
weighted by the materialized PageRank) as a first-class export. Pure
read over `comemory.db` — no re-indexing, no schema change._

### Added

- **`comemory graph`** — export the file-level code-connection graph as
  machine-readable JSON, Graphviz DOT (`dot -Tsvg`), or an interactive
  HTML viewer (cytoscape.js, loaded from a CDN). Flags: `--repo` (scope
  to one repo label, gating both edge endpoints in SQL), `--rel`
  (`all` | `imports` | `co-changed`), `--format` (`json` | `dot` |
  `html`), and `--min-weight` (drop weak `co_changed` links; `imports`
  are untouched). The global `--json` flag forces JSON output.
  Edge endpoints with no `code_symbols` row (stale edges to deleted
  files) still render as zero-rank nodes so edges are never orphaned.
  DOT labels and the inlined HTML JSON payload are escaped (`\`, `"`,
  newlines for DOT; `</`, U+2028/U+2029 for HTML) so paths can never
  break the output.

### Internal

- `docs/cli-reference.md` gains a generated `## comemory graph` section.

## [0.4.0] - 2026-06-11

_M3 code graph + code-aware retrieval. The code layer becomes a graph. A
v6 migration adds code-graph edges, PageRank/chunk columns, and a
`code_feedback` table; the database auto-migrates v5 → v6 on first open
and markdown files are untouched._

### Added

- **`comemory search-code`** — ranked code search (weighted BM25 + a
  thresholded ANN leg fused with RRF, chunk→parent coalesce) reranked
  by four graph priors (PageRank, recency, working-set affinity,
  feedback), with per-query logging and a `query_id` for feedback.
- **Code-graph edges**: `co_changed` (mined from git history with a
  sliding window, mega-commit guard, and resumable cursor) and
  `imports` (conservative per-language import resolution for rust /
  typescript / javascript / python / go).
- **Deterministic weighted PageRank** over the code graph, materialized
  onto `code_symbols.rank_score` by `comemory index-code`.
- **cAST chunking**: oversized symbols split into child rows at AST
  boundaries so large definitions stay retrievable.
- `comemory feedback` accepts code targets and records per-query
  provenance for code results.
- `comemory context` ranks referenced code symbols by graph priors.
- `comemory ast` / the extractor now capture `pub` / `export`-modified
  definitions.
- Config: code BM25 weights and `COMEMORY_RETRIEVAL_CODE_THRESHOLD`
  (re-consumed for the `search-code` ANN leg), plus configurable
  rank / prune / tune constants and matching `COMEMORY_*` env vars.

### Changed

- `comemory eval` replays each golden query's originating repo / kind
  filters so measurement matches production retrieval.
- The learning loop logs search filters and source; mining ignores
  code searches so reformulation expansions stay memory-scoped.
- `comemory index-code` mines co-change + imports and materializes
  PageRank as part of the indexing pass.

### Fixed

- Retrieval skips working-set discovery when the context query returns
  no hits.
- Feedback resolves chunk ids to their parent symbol identity.
- PageRank edge load is ordered by logical graph keys for determinism.

## [0.3.0] - 2026-06-11

_Rank-blend retrieval + learning loop. Two milestones in one release: M1
(rank-blend core, PR #4) and M2 (learning loop, PR #5). The database
auto-migrates v2/v3/v4 → v5 on first open; markdown files are untouched._

### Changed

- > **BREAKING:** `comemory feedback` requires the `q-<yyyymmdd>-<8hex>` query id
  > printed by `comemory search` / `comemory context`; free-form ids are
  > rejected.
- > **BREAKING:** `score_parts.rrf` in `--json` output is now max-normalized relevance
  > in `[0, 1]` (pool max → 1.0), no longer the raw fused score. The
  > product invariant `final_score == rrf × activation × feedback ×
  > quality × supersede` still holds.
- > **BREAKING:** `comemory prune` reports by default; pass `--apply` to soft-delete.
- > **BREAKING:** The unused `search_stats` table is dropped and the unconsumed
  > `COMEMORY_RETRIEVAL_CODE_THRESHOLD` knob is removed.
- > **BREAKING:** `comemory gc` now loads the layered config and errors on invalid
  > values, like every other subcommand.

### Added

- **Learning loop**: every search logs to `retrieval_log` and emits a
  `query_id`; `comemory feedback <query_id>` records per-query
  provenance in `feedback_events`.
- `comemory eval` — recall@k / MRR against golden pairs harvested from
  feedback and/or a `--golden` YAML file (runs with tracking off, so
  measurement never pollutes its own signal).
- `comemory mine` — mines failed→reworded query pairs into
  `query_expansions`; the lexical ladder gains a learned-expansion
  tier (support ≥ 2, ≤ 2 expansions per term), surfaced via the new
  `tier` field.
- `comemory tune` — deterministic 81-point grid search over rrf_k,
  decay, MMR lambda, and BM25 weights; `--apply` rewrites config.toml
  atomically only on strict improvement (requires ≥ 10 golden pairs).
- `comemory search --kind` filters results to one memory kind.
- `comemory save --supersedes` records supersession; superseded
  memories rank with a 0.2 penalty and prune respects a 7-day grace.
- Save-time near-duplicate warning (64-bit SimHash, Hamming ≤ 8).
- Config: `[retrieval] bm25_weights` (body, tags), `[rank]` decay /
  prior_clamp / mmr_lambda, `[prune]` learning_retention_days, plus
  matching `COMEMORY_*` env vars.

### Changed

- Custom FTS5 `identifier` tokenizer: camelCase / snake_case / digit
  splitting with colocated whole tokens and diacritic folding —
  `VecDimMismatch` and "dim mismatch" reach each other.
- Retrieval is two-stage: weighted-BM25/ANN candidates (tiered
  relaxation ladder) → deterministic rerank (ACT-R activation,
  Beta-smoothed feedback, quality, supersede priors on a normalized
  relevance scale) → SimHash near-dup collapse + MMR diversity.
- `comemory rebuild` preserves learning state (feedback counters,
  events, query log, mined expansions) alongside the code index.
- `comemory gc` evicts learning telemetry older than 90 days
  (configurable); counters and expansions never expire.

## [0.2.0-rc.1] - 2026-06-09

_Pre-release exercising the cargo-dist release pipeline before the final
0.2.0 cut. No source changes vs. 0.2.0. Pre-release tag does not update
the Homebrew tap._

## [0.2.0] - 2026-06-09

_Lightweight refactor._

### Changed

- > **BREAKING:** Dropped `comemory serve` (axum web UI).
- > **BREAKING:** Dropped the in-process embedder. Embedding is now the caller's
  > responsibility; pass vectors via `--vector` or `--vector-stdin`.
- > **BREAKING:** `~/.comemory/lancedb/` and `~/.comemory/kuzu/` directories are
  > ignored. Run `comemory rebuild` to populate `~/.comemory/comemory.db`
  > from `memories/*.md`.
- > **BREAKING:** `--lang` on `comemory ast` now accepts only `rust`, `typescript`,
  > `javascript`, `python`, `go`.

### Added

- `comemory ingest-code` reads pre-embedded JSONL into `code_symbols`
  and `code_vec`.
- `comemory rebuild` drops and reconstructs `comemory.db` from
  markdown.
- `scripts/comemory-embed.sh` — sample Ollama wrapper for the BYO
  contract.

### Changed

- Single `~/.comemory/comemory.db` SQLite file backs all storage
  (memories, FTS5, sqlite-vec, edges, stats).
- Release binary size: 117 MB → ~8 MB (after dropping the in-process
  embedder/lancedb/kuzu and trimming `ast-grep-language` to the
  rust/typescript/javascript/python/go tree-sitter parsers).

[Unreleased]: https://github.com/Falconiere/comemory/compare/v0.10.0...HEAD
[0.10.0]: https://github.com/Falconiere/comemory/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/Falconiere/comemory/compare/v0.8.4...v0.9.0
[0.8.4]: https://github.com/Falconiere/comemory/compare/v0.8.3...v0.8.4
[0.8.3]: https://github.com/Falconiere/comemory/compare/v0.8.2...v0.8.3
[0.8.2]: https://github.com/Falconiere/comemory/compare/v0.8.1...v0.8.2
[0.8.1]: https://github.com/Falconiere/comemory/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/Falconiere/comemory/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/Falconiere/comemory/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/Falconiere/comemory/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/Falconiere/comemory/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/Falconiere/comemory/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Falconiere/comemory/compare/v0.2.0...v0.3.0
[0.2.0-rc.1]: https://github.com/Falconiere/comemory/compare/v0.2.0-rc.1...v0.2.0-rc.1
[0.2.0]: https://github.com/Falconiere/comemory/releases/tag/v0.2.0
