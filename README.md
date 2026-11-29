# PgLens

**A local-first PostgreSQL workbench that explains _why_ your query is slow — safely.**

[![CI](https://github.com/htooaunglin97/pglens/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/htooaunglin97/pglens/actions/workflows/ci.yml)
[![Security](https://github.com/htooaunglin97/pglens/actions/workflows/security.yml/badge.svg?branch=main)](https://github.com/htooaunglin97/pglens/actions/workflows/security.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

> **Status:** pre-alpha · Step 0 skeleton. Not usable yet.
> The first slice only proves the transport → use case → port wiring.

## What it is

A database **client** (not a storage engine) for PostgreSQL 15–18. Rust core,
Angular UI, delivered as a local web app first and a Tauri v2 desktop app later.
It is designed around a diagnostics loop: safe bounded execution, visual
`EXPLAIN` plans, live activity/lock views, and an optional local LLM that
explains queries without ever executing generated SQL.

## Design commitments

- **Read-only by default.** Enforcement lives in PostgreSQL grants + session
  GUCs — never in a SQL parser.
- **Loopback is not a security boundary.** Every HTTP and WebSocket request
  carries a startup-generated bearer token; Host/Origin checks land in Step 2.
- **Nothing unbounded.** Pool size, fetch batch, cursor lifetime, transport
  credits, and LLM tokens all have explicit limits.
- **Degrade, don't fail.** Unknown type OIDs render a placeholder cell; a
  missing LLM provider changes nothing.
- **Never lose user text.** Tabs and buffers survive refresh, reconnect, crash.
- **The app never escalates privileges** and never auto-executes generated SQL.

## Architecture (ports & adapters)

```text
Angular (web/) ──HTTP/WS──> adapter-http (Axum, thin) ─┐
                                                       ├──> core-application
Tauri (later)  ──IPC─────> adapter-tauri (thin)      ──┘         │
                                                                v
                                                          core-domain
                                                                ^
                        infra-postgres / infra-secrets / infra-state
```

Dependency arrows point inward. `core-application` compiles with **zero**
SQLx/Axum/Tauri imports; adapters contain no business logic. Wiring happens
once in `app-cli`.

## Repository layout

| Path | Purpose |
|---|---|
| `crates/core-domain` | Entities, `Cell` wire codec, error taxonomy. No I/O. |
| `crates/core-application` | Use cases + port traits. No framework deps. |
| `crates/infra-postgres` | SQLx adapter (stub in this step). |
| `crates/adapter-http` | Axum adapter + bearer-token guard. |
| `crates/app-cli` | Composition root (`pglens` binary). |
| `web/` | Angular UI + `DbmsTransport` seam. |
| `docker/` | Lab PostgreSQL + read-only role bootstrap. |
| `docs/decisions/` | Architecture Decision Records. |
| `ml/` | Python telemetry / anomaly-detection workspace (later). |
| `scripts/` | Smoke tests and GitHub setup helpers. |

## Quickstart

Prerequisites: Rust 1.99 (pinned via `rust-toolchain.toml`), Node 24+, npm 11+,
Docker (optional, for the lab database).

```bash
# 1. Start the Rust API (prints a URL containing the bearer token)
cargo run -p pglens-cli
# -> open http://127.0.0.1:7878/#token=...

# 2. In another terminal, start the Angular dev server
cd web
npm install
npm start
# -> open http://localhost:4200/#token=<paste-token-from-step-1>
```

The token is read from the URL fragment, stripped from the address bar, and
kept in memory only — never in `localStorage` and never in a request log.

### Smoke test

```bash
./scripts/smoke.sh
```

Verifies `/healthz` is public, `/api/v1/probe` rejects missing tokens with
`401`, and accepts a valid token.

### Lab PostgreSQL

```bash
docker compose -f docker/compose.yml up -d
# postgres 18 on 127.0.0.1:5433, database pglens_lab
# read-only role: pglens_ro / pglens_ro
```

## Branching model

```text
main       ●──────────────●────────────●   (releases only, protected)
            \            /            /
develop      ●──●──●──●──●──●──●──●──●     (integration, protected)
                \    /       \  /
feature/*        ●──●         ●●           (short-lived, PR -> develop)
```

- `main` — always releasable. Only updated by a reviewed release PR from
  `develop` (or a hotfix branch). Tagged `vX.Y.Z`.
- `develop` — integration branch. All feature work merges here.
- `feature/<slice>`, `fix/<issue>`, `chore/<topic>`, `docs/<topic>` — branched
  from `develop`, merged back via squash-merged PR.

See [CONTRIBUTING.md](CONTRIBUTING.md) for the full workflow.

## CI / CD

| Workflow | Trigger | What it does |
|---|---|---|
| `ci.yml` | push to `main`/`develop`, all PRs | `fmt`, `clippy -D warnings`, Rust tests, Angular build/tests, compose validation |
| `security.yml` | push, PR, weekly schedule | `cargo audit`, dependency review, production `npm audit` |
| `release.yml` | tag `v*.*.*` | builds release binaries on Linux/macOS/Windows, publishes a GitHub Release |

Dependabot keeps Cargo, npm, and Actions up to date weekly.

## Documentation

- [Product requirements](docs/PRD.md)
- [Pinned versions](docs/VERSIONS.md)
- [Architecture decisions](docs/decisions/)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)

## License

Dual-licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option. Unless you explicitly state otherwise, any contribution
intentionally submitted for inclusion in this project shall be dual-licensed
as above, without any additional terms or conditions.
