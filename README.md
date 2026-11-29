# PgLens

A PostgreSQL client for local development. Rust backend, Angular frontend,
with a local web shell now and a Tauri desktop shell planned.

PgLens is built around query diagnostics: paged results, visual `EXPLAIN`
plans, and an optional local LLM that explains a query. It connects to an
existing PostgreSQL server; it is not a database engine.

Current state: pre-alpha skeleton. The Angular app can reach one probe endpoint
through the full stack. Query execution, schema browsing, and `EXPLAIN` are not
implemented yet.

[![CI](https://github.com/htooaunglin97/pglens/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/htooaunglin97/pglens/actions/workflows/ci.yml)
[![Security](https://github.com/htooaunglin97/pglens/actions/workflows/security.yml/badge.svg?branch=main)](https://github.com/htooaunglin97/pglens/actions/workflows/security.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

## Working today

- Axum server on `127.0.0.1` with a bearer token generated at startup.
- Angular 22 shell and a transport interface (`DbmsTransport`).
- PostgreSQL 18 lab container with a SELECT-only role.
- CI for Rust, Angular, and the lab database.

## Design constraints

- Connections are read-only by default. A SELECT-only role, `READ ONLY`
  transactions, and statement timeouts enforce it. The SQL parser is used for
  editor features, not access control.
- Every route except `/healthz` requires the startup token. Binding to loopback
  is not treated as authentication.
- Result pages, pool size, cursor lifetime, and LLM requests have fixed limits.
- Unknown PostgreSQL types render as a placeholder instead of failing the
  query.
- The app does not run SQL that an LLM generates.

## Layout

| Path | Contents |
|---|---|
| `crates/core-domain` | Error types, result cells, column metadata |
| `crates/core-application` | Use cases and port traits |
| `crates/infra-postgres` | SQLx adapter (stub for now) |
| `crates/adapter-http` | Axum routes and token check |
| `crates/app-cli` | Binary entry point and adapter wiring |
| `web/` | Angular app and transport layer |
| `docker/` | Local PostgreSQL lab |
| `docs/` | PRD, version pins, ADRs |
| `ml/`, `fixtures/` | Reserved for later slices |

Dependencies point inward: `core-application` does not import SQLx, Axum, or
Tauri. The adapters call it, and `app-cli` wires everything together.

## Run it

You need Rust 1.99 (pinned in `rust-toolchain.toml`), Node 24, and npm 11.

```bash
# Terminal 1: API server. Prints a URL with the token in the fragment.
cargo run -p pglens-cli

# Terminal 2: frontend
cd web
npm ci
npm start
```

Open `http://localhost:4200/#token=<token-from-terminal-1>` and click
**Probe backend**.

## Smoke test

```bash
./scripts/smoke.sh
```

The script starts the server on a temporary port and checks four things:
`/healthz` is public, a missing token gets `401`, a wrong token gets `401`, and
the correct token returns the probe JSON.

## Lab database

```bash
docker compose -f docker/compose.yml up -d
```

This starts PostgreSQL 18 on `127.0.0.1:5433` with database `pglens_lab` and a
read-only login (`pglens_ro` / `pglens_ro`). The container is disposable:

```bash
docker compose -f docker/compose.yml down -v
```

## Branches

| Branch | Purpose |
|---|---|
| `main` | Release history. Updated from `develop` by PR, then tagged |
| `develop` | Integration branch. Feature PRs target this branch |
| `feature/<name>` | One slice, branched from `develop` |
| `fix/<name>` | Bug fix, branched from `develop` |
| `chore/<name>` | Tooling, dependencies, CI |

`main` and `develop` are protected and require the `rust`, `web`, and `docker`
checks. See [CONTRIBUTING.md](CONTRIBUTING.md) for the full flow.

## CI and releases

| Workflow | Trigger | Runs |
|---|---|---|
| `ci.yml` | Push to `main`/`develop`, all PRs | Format, clippy, Rust tests, smoke test, Angular build and tests, compose checks |
| `security.yml` | Push, PR, weekly | `cargo audit`, `npm audit` for production deps, dependency review |
| `release.yml` | Tag `v*.*.*` | Builds Linux, macOS, and Windows binaries, then creates a GitHub Release |

Dependabot opens weekly PRs for Cargo, npm, and Actions updates.

## Docs

- [PRD](docs/PRD.md)
- [Pinned versions](docs/VERSIONS.md)
- [Architecture decisions](docs/decisions/)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)

## License

MIT or Apache-2.0, at your option:

- [LICENSE-MIT](LICENSE-MIT)
- [LICENSE-APACHE](LICENSE-APACHE)
