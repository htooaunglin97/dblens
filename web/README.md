# PgLens Web

Angular 22 frontend. It talks to the Rust core through `DbmsTransport`
(`src/app/core/transport/`), not through `HttpClient` directly. That keeps the
door open for a Tauri transport later.

## Commands

```bash
npm ci            # install exactly what package-lock.json pins
npm start         # dev server, proxies /api and /healthz to 127.0.0.1:7878
npm run build     # production bundle in dist/web
npm test          # Vitest with jsdom
```

## Token handling

The server prints a URL with the token in the fragment:

```text
http://127.0.0.1:7878/#token=<startup-token>
```

For the dev server, open:

```text
http://localhost:4200/#token=<startup-token>
```

`HttpTransport` reads the fragment, strips it from the address bar, and keeps
the token in memory. It is not written to `localStorage` or a cookie.

## Proxy

`proxy.conf.json` sends `/api` and `/healthz` to the Rust server on port 7878.
This avoids CORS during development.
