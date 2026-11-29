# ADR-0002: Web shell first, Tauri second

## Status

Accepted — 2026-11-29

## Context

The v1.0 plan assumed dual-shell parity by week 12. In practice, Tauri adds
Linux WebKitGTK variability, three-OS packaging, code-signing cost, and a
second IPC surface — before the core execution and grid experience is proven.

## Decision

1. Build the Axum local web shell first.
2. Keep the Angular `DbmsTransport` seam from day one, so a Tauri transport can
   be added without touching feature components.
3. Add the Tauri shell only after the web shell has a working execution loop,
   and treat it as the first cut line if the schedule slips.

## Consequences

- Faster iteration and simpler Playwright-based end-to-end tests.
- One transport is exercised daily; parity is a later, explicit slice.
- Desktop packaging and keyring-on-headless-Linux edge cases are deferred, not
  forgotten.
- The Windows/Linux release workflow can still ship the CLI binary, which also
  serves the web shell.
