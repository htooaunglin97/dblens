# ADR-0002: Web shell first, Tauri later

## Status

Accepted, 2026-11-29

## Context

The first plan assumed both shells would reach parity by week 12. Tauri adds
Linux WebKitGTK differences, three-platform packaging, code signing, and a
second IPC surface before the execution and grid work is stable.

## Decision

1. Build the Axum web shell first.
2. Keep the Angular `DbmsTransport` seam from day one.
3. Add Tauri after the web shell has a working query loop.
4. If the schedule slips, cut Tauri before cutting execution tests.

## Consequences

- Faster iteration and simpler end-to-end tests with Playwright.
- Only one transport gets daily use until the desktop slice starts.
- Desktop packaging and keyring problems on headless Linux are postponed.
- The release workflow can still ship the CLI binary, which also serves the
  web shell.
