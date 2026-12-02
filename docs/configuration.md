# Configuration

comemory's settings are layered: built-in defaults → an optional `config.toml`
→ environment variables (the last wins). The CLI also takes the global
`--data-dir` and `--json` flags (see [CLI reference](cli-reference.md)).

## Agent integration

`comemory install claude|codex` honors `CLAUDE_CONFIG_DIR` or `CODEX_HOME`,
respectively; `--config-dir` overrides that destination. Installed hooks read
`comemory.json` in the host configuration directory and the repository's
`.claude/` or `.codex/` directory, with project values taking precedence.
See [Agent skills and hooks](guides/agent-integration.md) for the disable controls,
project-skill settings, and migration from toolu.

## Environment variables

| Variable | Purpose | Default |
|----------|---------|---------|
| `COMEMORY_DATA_DIR` | Root data directory (`memories/` + `comemory.db`). | `~/.comemory` |
| `COMEMORY_API` | Platform API base for `comemory auth` (trailing slash stripped). Overridden by `auth login` / `auth status --api-url`. | `https://api.comemory.io` |
| `COMEMORY_API_KEY` | Optional override of the `auth.json` device secret (CI / scripting without writing the file). | unset |
| `COMEMORY_INDEXING_AUTO_REINDEX` | `lazy` \| `hook` \| `off` — the search-time code-index refresh. Installed git hooks, and the `sync --action auto` pass they fire, run in every mode. See [Keep the code index fresh](guides/auto-reindex.md). | `lazy` |
| `COMEMORY_RETRIEVAL_TOP_K` | Results returned by the hybrid router (also the default page size for `search` / `search-code` / `context`). | `12` |
| `COMEMORY_RETRIEVAL_MAX_PAGE_WINDOW` | Maximum depth pagination can reach into the ranked list; `has_more` is forced false at this ceiling. Validated `> 0`. | `200` |
| `COMEMORY_RETRIEVAL_MEMORY_THRESHOLD` | Minimum cosine similarity for the memory table; also floors document ANN hits, which have no threshold of their own. | `0.55` |
| `COMEMORY_RETRIEVAL_CODE_THRESHOLD` | Minimum cosine similarity for the code table (ANN leg of `search-code`, range `[0.0, 1.0]`). | `0.50` |
| `COMEMORY_RETRIEVAL_RRF_K` | RRF fusion constant for hybrid scoring. | `60.0` |
| `COMEMORY_RETRIEVAL_GRAPH_HOPS` | Maximum hop depth of the graph-expansion leg — the `edges` walk seeded from the provisional top hits of memory `search`. Validated `≤ 4`; `0` disables the leg. | `2` |
| `COMEMORY_RETRIEVAL_GRAPH_SEEDS` | How many provisional top hits seed that walk. Validated `≥ 1`. | `8` |
| `COMEMORY_RETRIEVAL_BM25_WEIGHTS` | `"body,tags"` BM25 column weights for `memory_fts` (both finite ≥ 0, at least one > 0). | `1.0,3.0` |
| `COMEMORY_RETRIEVAL_CODE_BM25_WEIGHTS` | `"symbol,snippet,path_tokens"` BM25 column weights for `code_fts` (all finite ≥ 0, at least one > 0). | `2.0,1.0,1.5` |
| `COMEMORY_RETRIEVAL_DOCUMENT_LEG_WEIGHT` | Weighted-RRF contribution of the document leg, relative to the memory and code legs (both fixed at `1.0`). Finite, in `(0.0, 10.0]`. Absent from `[tune]` grids — `tune`/`bandit` pin memory-only scope. | `0.5` |
| `COMEMORY_INDEXING_MAX_FILE_BYTES` | Ceiling (bytes) above which a candidate document file is recorded `too_large` and skipped by the `comemory index` document writer. Must be `> 0`. | `16777216` (16 MiB) |
| `COMEMORY_LEARNING_RETENTION_DAYS` | `comemory gc` retention window (days) for raw `retrieval_log`, `feedback_events` and `activity_log` rows; aggregated `feedback` counters and mined `query_expansions` never expire. | `90` |
| `COMEMORY_OBSERVATIONS_ENABLED` | Opt in to candidate observation capture: `comemory find` records its whole candidate pool and prints the `o-<yyyymmdd>-<8hex>` handle `comemory judge` takes. Off by default (capture stores passage snapshots); suppressed under read-only `serve` and `COMEMORY_DISABLE_ACCESS_TRACKING`; a failed capture never fails search (`[observations] enabled`). | `false` |
| `COMEMORY_OBSERVATIONS_MAX_TEXT_BYTES` | Per-candidate passage bound in bytes; the digest always covers the full passage. Validated `> 0` (`[observations] max_text_bytes`). | `4096` |
| `COMEMORY_OBSERVATIONS_MAX_CANDIDATES` | Ceiling on candidates persisted per captured query; raised when it would cut into the returned page, and a cut pool is recorded `truncated`. Validated `> 0` (`[observations] max_candidates`). | `100` |
| `COMEMORY_DISABLE_ACCESS_TRACKING` | Test hook (`true`/`false` only — parsed as a Rust `bool`, so `1` is an error) disabling `search` / `context` access tracking and `retrieval_log` writes for one run. Not a user knob. | `false` |
| `COMEMORY_ACTOR` | Caller label a terminal run reports as the `actor` of the rows it records in the activity feed (`GET /api/v1/activity`). Trimmed; blank means no actor. Env-only: it names the wrapper or agent invoking one process, which a shared config file cannot. | unset |
| `COMEMORY_ACTIVITY_ENABLED` | `false` turns the activity feed's recording off entirely; the routes still serve what is already stored. | `true` |
| `COMEMORY_ACTIVITY_SUMMARIES` | `false` records each run without its per-command summary, so no query text or memory title is persisted. | `true` |
| `COMEMORY_ACTIVITY_STREAM_POLL_MS` | How often `GET /api/v1/activity/events` polls for rows above its cursor. Validated `> 0`. | `500` |
| `COMEMORY_RELEASES_URL` | Test hook: the release base `comemory upgrade` and `install.sh` resolve `latest` and download assets from; the suite points it at a loopback stand-in. Not a user knob. Must be `https://`; plain `http://` is accepted only for `127.0.0.1` / `localhost`, anything else is a config error. | `https://github.com/Falconiere/comemory/releases` |
| `COMEMORY_TUNE_MIN_GOLDEN` | Test hook lowering `comemory tune` / `comemory bandit` minimum-golden-pairs floor; not a tuning knob. | `10` |
| `COMEMORY_REINFORCE_SEARCH_EDIT_DAYS` | Lookback (days) for search→edit auto-reinforcement: a memory that appeared on a recent `search`/`context` page earns `auto_search_edit` provenance when a referenced file is touched. Must be `≥ 1`. | `7` |
| `COMEMORY_GIT_AUTO_SYNC` | `true`/`1` to enable best-effort git commit + push after a save. Also settable as `[git] auto_sync` (with `[git] remote`) in `config.toml` — the console's `PATCH /api/v1/memory-stores/default` writes those keys; the env var still wins. Distinct from cloud `[sync]`. | `false` |
| `COMEMORY_API_KEY` | Overrides the device secret in `$COMEMORY_DATA_DIR/auth.json` for platform sync/auth clients. | unset |
| `COMEMORY_DAEMON_SUPERVISOR` | Force the required sync daemon's backend: `launchd` \| `systemd` \| `process` \| `external`. `process` is what a container or a headless host with no session bus falls back to on its own; `external` verifies only and never starts anything (bring your own supervisor). Unset picks the OS-native backend, except for a data directory under a temp root (`/tmp`, `/var/tmp`, `$TMPDIR`), which is throwaway and so always runs as `process` — no LaunchAgent or systemd unit is written for it; setting this variable explicitly overrides that. | unset |
| `COMEMORY_SYNC_DAEMON` | Test/CI hook: `0` skips every command's daemon preflight and keeps the pre-#257 in-process pass/pull paths. Not a user knob — leaving the required daemon out is not a supported mode. | unset |
| `COMEMORY_EMBED_HINT` | Free-form identifier of the embedder you used (e.g. `ollama:nomic-embed-text`). Surfaced by `comemory doctor`; never consumed as a switch. | unset |
| `COMEMORY_EMBED_CMD` | Embed command (`sh -c <cmd>`, text on stdin, `{"embedding":[..]}` on stdout) used for automatic memory saves and queries, and `POST /api/v1/doctor/reembed`. `serve --embed-cmd` overrides it. | unset |
| `COMEMORY_DOCUMENT_EMBED_CMD` | Command for 1024-dimensional document chunk and query embeddings. | unset |
| `COMEMORY_DOCUMENT_EMBED_HINT` | Document provider identity label, combined with its command and preprocessing version. | unset |
| `COMEMORY_CODE_EMBED_CMD` | Command for 768-dimensional managed code embeddings. | unset |
| `COMEMORY_CODE_EMBED_HINT` | Managed code provider identity label. | unset |
| `COMEMORY_RANK_DECAY` | ACT-R decay exponent `d` in `ln(n) − d·ln(days+1)`. Must be ≥ 0. Higher → older memories decay faster. | `0.5` |
| `COMEMORY_RANK_PRIOR_CLAMP` | `"lo,hi"` bounds applied to the activation, feedback, and quality boost multipliers (the fixed `0.2` supersede penalty bypasses the clamp). Both finite; lo > 0, lo ≤ hi. | `0.5,2.0` |
| `COMEMORY_RANK_MMR_LAMBDA` | MMR relevance-vs-diversity trade-off in `[0.0, 1.0]`. `1.0` = pure relevance; `0.0` = pure diversity. | `0.7` |
| `COMEMORY_RANK_NEAR_DUP_HAMMING` | SimHash Hamming radius for near-dup detection (save-time advisory + diversify collapse). Must be ≤ 64. | `8` |
| `COMEMORY_PRUNE_MIN_ACTIVATION` | Activation floor (ACT-R scale) below which a memory is prune-eligible. | `-2.0` |
| `COMEMORY_PRUNE_MIN_FEEDBACK` | Beta-feedback ceiling (range `[0.0, 1.0]`) at or below which a memory is prune-eligible. | `0.25` |
| `COMEMORY_PRUNE_BELOW_QUALITY` | Quality threshold (1..=5); memories at or below this value are prune candidates. | `2` |
| `COMEMORY_PRUNE_SUPERSEDED_GRACE_DAYS` | Grace window (days) before a superseded-and-never-accessed memory becomes prune-eligible. | `7` |
| `COMEMORY_SKIP_MIGRATION_BACKUP` | Truthy (`1`/`true`) skips the automatic pre-migration `VACUUM INTO` snapshot taken before any pending schema migration — a failed snapshot only refuses the upgrade when a pending migration is destructive, and merely warns otherwise. | `false` |

The ranking knobs (`COMEMORY_RANK_*`, `COMEMORY_RETRIEVAL_*`) are explained in
[Measure and tune ranking](guides/ranking-and-eval.md); the `COMEMORY_PRUNE_*`
floors in [Prune, rebuild, and gc](guides/prune-and-gc.md);
`COMEMORY_SKIP_MIGRATION_BACKUP` in [Upgrading comemory](guides/upgrading.md).
`COMEMORY_API` / `COMEMORY_API_KEY` back device login — see
[CLI reference: auth](cli-reference.md#comemory-auth) and README § Cloud auth.

## Sync daemon on install and upgrade

Every managed install or upgrade (`install.sh`, `scripts/dev-install.sh`,
`comemory upgrade`) finishes by running the newly placed binary's own `sync
daemon ensure` and requires a ready coordinator on that exact file before it
reports success. What that means for the four cases worth knowing about
ahead of time:

- **`COMEMORY_DAEMON_SUPERVISOR=external`.** `ensure` evicts a mismatched
  operator-run coordinator gracefully, then waits for the operator's own
  restart policy — a container's `restart:`, a systemd unit's
  `Restart=always` — to relaunch `sync daemon run` from the stable path,
  which is now the new file. Without a restart within the bound, the result
  is not ready, so the install rolls back (or, on a first install, keeps the
  new file) and the message says: `restart your comemory sync daemon run`
  under your supervisor so it runs this binary. A container whose main
  process *is* `sync daemon run` restarts as a whole when that process
  exits, so inside such a container install from the image build, not by
  running the installer via `docker exec` into a live container — a
  `docker exec` install can place the new file but nothing then restarts the
  main process onto it.
- **An exported `COMEMORY_API_KEY` is not inherited** by the resident
  daemon. `spawn` (the `process` supervisor) strips it from the child's
  environment before starting the coordinator, and the native launchd/
  systemd units never carry it at all; the resident daemon reads the
  protected `auth.json` file only, so an installer shell's exported key never
  becomes its credential.
- **Package uninstall.** Run `comemory sync daemon uninstall`, then remove
  the binary. It removes only this data directory's service (unit file,
  socket, `daemon.json`) — never memories, `comemory.db`, or any other data
  directory's own service.
- **Homebrew kegs.** When the binary is Homebrew's linked install (`opt`
  resolves to it), the launchd/systemd unit runs the stable
  `<prefix>/opt/comemory/bin/comemory` link instead of the versioned keg
  file. This keeps the unit valid after `brew cleanup` deletes old kegs.
  `brew upgrade` keeps the old keg on macOS, so its file still exists. Even
  so, the next ordinary command replaces a coordinator still running any keg
  that `opt` no longer names. A command run from an old keg never evicts the
  linked one ([homebrew-tap#1](https://github.com/Falconiere/homebrew-tap/issues/1)).
- **Unmanaged placement.** A bare `cargo install` or a binary copied into
  place by hand starts nothing: no installer ran `sync daemon ensure` for it.
  The next ordinary command's own startup preflight repairs the daemon
  lazily, or run `comemory sync daemon ensure` yourself right after.

See [Upgrading comemory](guides/upgrading.md) for the JSON `daemon` report
and the install.sh rollback text in full, and
[Sync daemon (required)](guides/cloud-sync.md#sync-daemon) for the command
table.

## Config-file-only knobs

Set these in `config.toml`; they have **no** environment override.

Every `sync.*` duration (`daemon_interval`, `verify_every`,
`push_on_save_timeout`, `pause_wait`, `request_timeout`, `pass_budget`) is a
number followed by exactly one unit — `ms`, `s`, `m`, `h` or `d`,
case-insensitive (`500ms`, `5s`, `2m`, `1h`, `7d`). Any other suffix (`5sec`,
`5min`, `5 s`) is refused with a config error rather than read by its first
letter.

| Knob | Purpose | Default |
|------|---------|---------|
| `prune.trash_retention_days` | Days a soft-deleted memory stays in `memories/.trash/` before `comemory gc` reaps it. Must be ≥ 1. Editable live through `PUT /api/v1/gc/policy`. | `30` |
| `indexing.auto_reindex_threshold_ms` | Debounce (ms) that suppresses spawning bursts of `lazy` auto-reindex processes during rapid successive searches: a new background `index-code` is only spawned if at least this long elapsed since the last trigger. | `200` |
| `tune.rrf_k_grid` / `tune.decay_grid` / `tune.mmr_lambda_grid` / `tune.bm25_grid` / `tune.graph_hops_grid` / `tune.graph_seeds_grid` | The six `[tune]` grid-search axes consumed by `comemory tune` and `comemory bandit` — 729 candidates at defaults. File-only, no env override. | — |
| `tune.samples` | How many distinct grid candidates `comemory tune` scores, drawn by a derived-or-`--seed`-pinned PRNG; `0` restores the exhaustive cartesian sweep. `comemory bandit` ignores it — its arms stay the full grid. | `64` |
| `bandit.enabled` | When `false`, `comemory bandit --apply` refuses; report still works. | `true` |
| `reinforce.search_edit_days` | File overlay for the search→edit lookback (same as `COMEMORY_REINFORCE_SEARCH_EDIT_DAYS`). | `7` |
| `reinforce.enabled` | On/off bit for search→edit auto-reinforcement, toggled by `comemory hooks --enable\|--disable search-edit-reinforcement`. File-only, no env override: the lookback window is validated `≥ 1`, so it cannot express "off". | `true` |
| `sync.push_on_save` | Push the outbox inline after `save` / `delete`, so continuous sync needs no resident process. Env: `COMEMORY_SYNC_PUSH_ON_SAVE`. | `true` |
| `sync.push_on_save_timeout` | Budget for that inline push only — far below the 30s every other platform call takes, because a save must return on a captive-portal network. Validated `> 0`; disable the hook with `push_on_save = false` rather than a zero budget. Env: `COMEMORY_SYNC_PUSH_ON_SAVE_TIMEOUT`. | `"2s"` |
| `sync.after_save` | **Deprecated, ignored.** Superseded by `sync.push_on_save`. | `false` |
| `sync.pull_before_context_after` | **Deprecated, ignored.** Use `comemory watch` for live pulls. | `""` |
| `sync.daemon_interval` | Sleep between the required resident coordinator's reconciliation ticks (#257; every ordinary command's preflight ensures one). Re-read every tick, so a change takes effect on the next one with no restart. A tick whose pass ends with `more` runs the next pass at once instead of sleeping. | `"5s"` |
| `sync.request_timeout` | Budget for every sync request except the inline push after a save (which keeps `push_on_save_timeout`). A request that times out, cannot connect or answers `5xx` is retried at most twice within the pass, then the key backs off. | `"30s"` |
| `sync.pass_budget` | Time after which an unattended pass (a git or agent hook, the daemon, `comemory watch`) starts no new batch and reports `more: true`, so the next pass runs at once and a busy machine keeps yielding. A person's `comemory sync` has no budget. | `"30s"` |
| `sync.max_request_bytes` | Largest serialized push request on `replica-v1`. A batch stops before it would exceed this; a single operation larger than it crosses through the staged `stage`/`activate` upload. Lower it behind a proxy with a small request-body limit. | `4194304` |
| `sync.verify_every` | Interval hint for `comemory sync --action verify` and the daemon. | `"7d"` |
| `sync.skip_repos` | Globs over the trimmed, lowercased local `repo` label; a match keeps that memory and code index local in addition to the platform's repository approval policy. An invalid glob fails at config load. | `[]` |
| `sync.code_index` | Push the code index of every indexed repo alongside memories: file paths and blob OIDs, symbol names with kinds and line ranges, the `imports` and `co_changed` edges — never source text. On by default so the console's code graph fills in right after `comemory auth login`; `false` keeps every index on this machine. Env: `COMEMORY_SYNC_CODE_INDEX`. | `true` |
| `sync.allowlist_ttl`, `sync.repos`, `sync.default_workspace` | **Deprecated, parsed and ignored**, each with a warning naming it. Kept declared for one release because `[sync]` is `deny_unknown_fields`, so deleting them outright would stop every existing `config.toml` that sets them from loading at all. Remove them. | — |
| `sync.pause_wait` | How long a markdown write (`save`, `update`, `delete`, `restore`, a sync import or pull) waits for `memory-save.lock` — held by another writer, or by an in-place `comemory rebuild` pausing writers — before failing `Error::Busy` (HTTP `503 busy`, CLI exit 75). Validated `> 0`. Env: `COMEMORY_SYNC_PAUSE_WAIT`. | `"5s"` |
| `embed.model` | Model id recorded for sync vector import compatibility. | `""` |

## Vector dimensions (not configurable)

Memory (`1024`) and code (`768`) vector dimensions are baked into the
`memory_vec` / `code_vec` `vec0` DDL (`migrations/0002_v2_tables.sql`) at
migration time. Document vectors also require `1024` dimensions. None are
env-configurable; mismatches fail validation. See
[Bring your own vectors](guides/byo-vectors.md).

## Pagination envelope

Data-returning commands accept `--limit` / `--offset` (retrieval commands —
`search`, `search-code`, `context` — alias `--limit` to `--k`). With `--json`
they emit a shared `Page` envelope:

```json
{ "items": [ ], "limit": 50, "offset": 0, "total": 123, "has_more": true }
```

- `limit: 0` is the sentinel for "all" (no slicing).
- `total` may be `null` when not counted; for retrieval commands it is the
  in-window ranked count, not a global match count.
- `has_more` is `false` at the end of the window. Ranked retrieval pages stably
  within `COMEMORY_RETRIEVAL_MAX_PAGE_WINDOW` — see the
  [architecture notes](architecture.md) on the retrieval pipeline.

## Automatic embedding commands

`COMEMORY_EMBED_CMD` configures automatic 1024-dimensional memory embeddings.
`COMEMORY_DOCUMENT_EMBED_CMD` and `COMEMORY_DOCUMENT_EMBED_HINT` configure a
separate document provider and model identity; `COMEMORY_CODE_EMBED_CMD` and
`COMEMORY_CODE_EMBED_HINT` configure the 768-dimensional code provider. Blank
values are treated as unset. Commands inherit the process environment; restart
GUI/MCP hosts to apply changes. `serve --embed-cmd` overrides the memory command.
See [automatic embeddings](guides/byo-vectors.md#configure-automatic-memory-embeddings)
for failures, compatibility and explicit backfill.
