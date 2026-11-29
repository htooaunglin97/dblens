# PgLens Web

Angular 22 shell for PgLens. It talks to the Rust core only through the
`DbmsTransport` seam (`src/app/core/transport/`), so the future Tauri shell can
reuse every feature component unchanged.

## Commands

```bash
npm ci            # reproducible install
npm start         # dev server + proxy to 127.0.0.1:7878
npm run build     # production bundle in dist/web
npm test          # Vitest + jsdom
```

## Startup token

The Rust server prints a URL containing a fragment:

```text
http://127.0.0.1:7878/#token=<startup-token>
```

For the dev server, open:

```text
http://localhost:4200/#token=<startup-token>
```

`HttpTransport` reads the token from the fragment, strips it from the address
bar, and keeps it in memory. It is never written to `localStorage` or a cookie.

## Transport seam

```text
features ──> DBMS_TRANSPORT (InjectionToken) ──> HttpTransport
                                             └─> TauriTransport (later)
```

Feature components must not import `HttpClient` directly or branch on platform.

## Proxy

`proxy.conf.json` forwards `/api` and `/healthz` to the local Rust server on
`127.0.0.1:7878`, avoiding browser CORS during development.
