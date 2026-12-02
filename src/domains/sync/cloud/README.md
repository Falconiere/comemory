# `domains/sync/cloud/`

**What belongs here:** the cloud-platform client for login — API base URL
resolution, RFC 8628 device code / token poll, `POST /v1/device/mint-org-key`,
and the key probe behind `comemory auth status`.
`src/domains/sync/cloud.rs` beside this folder re-exports the public surface
and the `comemory-cli` client id. HTTP goes through in-process reqwest
(`client::http_client`) with the `rustls` feature, like sync and capture, so
https platform origins (`api.comemory.io`) are reachable and no bearer token
appears in a child process's argv.

**What does NOT belong here:** the `auth.json` schema — that is
[`auth_file::AuthFile`](../auth_file.rs), the one file both `auth login` and
`sync` read. Nor the sequence around the device flow — saving the credential,
the opt-in daemon, the status precedence — which is
[`login`](../login.rs). Nor opening a browser, remote key revoke on logout, or
an `/api/v1` route: `auth` is CLI-only (`serve::routes::meta::CLI_ONLY`). Nor
the first sync that follows a successful login: that is
[`initial`](../initial.rs).

## Contents

| File | Primary item | Purpose |
| --- | --- | --- |
| `api_url.rs` | `resolve` | `--api-url` > `COMEMORY_API` > `https://api.comemory.io`; strip trailing slash |
| `device.rs` | `login` | Device code → poll (pending / slow_down) → `mint-org-key` with Bearer access_token; `org_status` |

Tests live beside the module under `tests/`. End-to-end CLI coverage is
`tests/cli__auth.rs` against a loopback device-auth fixture.

When you add a file here, add its row above so the index stays current. No
`mod.rs` barrel — submodules are declared from `src/domains/sync/cloud.rs`.
