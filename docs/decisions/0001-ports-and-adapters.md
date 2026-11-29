# ADR-0001: Ports and adapters layout

## Status

Accepted, 2026-11-29

## Context

PgLens ships as a local web server now and a Tauri desktop app later. Both
shells need the same behaviour. If transport handlers own the logic, the two
implementations drift and each feature needs two sets of tests. Domain tests
should also run without a database or a desktop runtime.

## Decision

Use a hexagonal workspace:

```text
adapter-http ─┐
adapter-tauri ─┼──> core-application ──> core-domain
infra-*      ─┘
```

- `core-domain`: entities, error types, and wire codecs. No I/O.
- `core-application`: use cases and port traits. No SQLx, Axum, or Tauri.
- `infra-*`: implement the ports.
- `adapter-*`: translate a transport into use-case calls. No business logic.
- `app-cli`: the only place that wires concrete types together.

## Consequences

- One contract test suite can run against both transports.
- Dependency direction can be checked in CI once more infrastructure crates
  exist.
- Adapters stay small.
- There are more crates and more explicit wiring than a single binary. That is
  the tradeoff for testability and shell parity.
