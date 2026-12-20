# deploy-units: what it is and why it is leftover

## Why leftover

- The deployed Worker's manifests do not mention the process these units run: the word `pgrust` occurs zero
  times in `workers/api/Cargo.toml` and `workers/api/wrangler.toml`. In the kernel it is an optional feature
  (`kernel/Cargo.toml:59-64`), and the Worker enables only `json-api` (`workers/api/Cargo.toml:29`).
- The gate `tools/gates/no-sql.sh` asserts zero SQL in the product's code.
- `tools/deploy/deploy.sh` does not read `deploy/` or `docker/`.

## Nouns

| Noun | Where | What |
|---|---|---|
| the database unit | `deploy/pgrust.service`, `deploy/pgrust.env`, `deploy/pgrust.toml` | a systemd unit and its settings for a native, non-container process (`deploy/README.md`) |
| the clean-up units | `deploy/deep-clean.service`, `deploy/deep-clean.timer`, `deploy/deep-clean-audit.service`, `deploy/deep-clean-audit.timer` | timers for a clean-up tool on a server |
| the no-container check | `deploy/check-no-docker.sh` | a script that checks no container runtime is used |
| a web-server config | `docker/nginx-default.conf` | one file, the only one left in `docker/` |

Read from `deploy/README.md` and file names.

## What still touches it

Nothing found: no gate, workflow step in `ci.yml`, or script names these files.

## Names that mislead

| Name | Here | Also |
|---|---|---|
| `deploy/` | server units for something the product does not run | `tools/deploy/`, the product's real deploy |
| "deep clean" | timers here | `tools/deep-clean/`, the tool they would run, in [tools-misc](../tools-misc/AGENTS.md) |
