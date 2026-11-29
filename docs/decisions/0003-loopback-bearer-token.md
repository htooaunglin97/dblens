# ADR-0003: Loopback bearer-token guard

## Status

Accepted, 2026-11-29

## Context

Binding to `127.0.0.1` does not protect a local HTTP server. Any web page can
send requests to loopback, and DNS rebinding can defeat a simple origin check.
WebSockets are not covered by CORS. Since PgLens endpoints run SQL, an open
local endpoint is a serious bug.

## Decision

Every route except `/healthz`, and every WebSocket upgrade, needs a bearer token
generated when the process starts.

- The CLI prints a URL with the token in the fragment: `/#token=...`.
  Fragments are not sent to the server or written to access logs.
- Angular reads the fragment, removes it from the address bar, and keeps the
  token in memory.
- Token comparison is constant time (`subtle`).
- Missing or wrong tokens return `401` and are logged.

This is the first layer. Before the web shell is considered production-ready,
add:

- A `Host` allowlist for `127.0.0.1:<port>` and `localhost:<port>`.
- An `Origin` allowlist for HTTP and WebSocket upgrades.
- `Content-Type: application/json` on mutating routes.
- Rejection of `Sec-Fetch-Site: cross-site`.
- No wildcard CORS and no credentialed CORS mode.

## Consequences

- Opening the API without the printed URL returns `401` by design. The smoke
  test covers this.
- Tokens are not persisted, so old links stop working after a restart.
- `PGLENS_TOKEN` exists for smoke tests and local development. The server logs
  a warning when it is set.
