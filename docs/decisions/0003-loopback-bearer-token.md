# ADR-0003: Loopback bearer-token guard

## Status

Accepted — 2026-11-29

## Context

Binding to `127.0.0.1` does not protect a local HTTP server. Any website the
user visits can send cross-origin requests to loopback, and DNS rebinding can
defeat naive origin checks. WebSockets are not subject to CORS at all. PgLens
endpoints execute SQL, so an unauthenticated local endpoint is a remote-code-
execution class bug.

## Decision

Every HTTP request except `/healthz`, and every WebSocket upgrade, must present
a bearer token generated freshly at process start.

- The CLI prints a URL containing the token in the **fragment**
  (`/#token=...`); fragments are never sent to a server or written to access
  logs.
- Angular reads the fragment, strips it from the address bar, and keeps the
  token in memory only. No `localStorage`, no cookies.
- Comparison is constant-time (`subtle`).
- Missing or invalid tokens return `401` and are logged.

This is layer one. Before the web shell is considered production-ready, add:

- `Host` allowlist (`127.0.0.1:<port>`, `localhost:<port>`) to block DNS
  rebinding.
- `Origin` allowlist for HTTP **and** WebSocket upgrades.
- `Content-Type: application/json` on mutating routes to block simple-request
  CSRF.
- `Sec-Fetch-Site: cross-site` rejection.
- No wildcard CORS and no credentialed CORS mode.

## Consequences

- Opening the API without the printed URL returns `401` by design; this is
  covered by automated tests and `scripts/smoke.sh`.
- Tokens are not persisted, so each restart invalidates old links.
- A development override (`PGLENS_TOKEN`) exists for smoke tests but is logged
  as a warning.
