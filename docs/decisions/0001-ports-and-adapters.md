# ADR-0001: Ports & adapters crate layout

## Status

Accepted — 2026-11-29

## Context

Two delivery shells (Axum web, Tauri desktop) must share identical behaviour.
Duplicating business logic per shell drifts and cannot be tested once. The
project also needs a hard boundary between domain rules and I/O so failure-path
tests can run without a database or a desktop runtime.

## Decision

Use a hexagonal (ports & adapters) workspace:

```text
adapter-http ─┐
adapter-tauri ─┼──> core-application ──> core-domain
infra-*      ─┘
```

- `core-domain` owns entities, the error taxonomy, and wire codecs. No I/O.
- `core-application` owns use cases and port traits. It must compile with zero
  SQLx, Axum, or Tauri imports.
- `infra-*` implement ports.
- `adapter-*` translate transport into use-case calls; they contain no business
  logic.
- `app-cli` is the only composition root.

## Consequences

- One contract test suite can be parameterized over both transports.
- Dependency direction is CI-enforceable (add a graph check when the first
  infrastructure crate lands).
- Adapters stay small and reviewable.
- More crates and more explicit wiring than a single binary; accepted as the
  cost of testability and dual-shell parity.
