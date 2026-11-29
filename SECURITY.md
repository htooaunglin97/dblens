# Security Policy

## Supported versions

PgLens is pre-alpha. Only the latest commit on `main` receives security fixes.

## Reporting a vulnerability

Please **do not** open a public issue. Use GitHub's private vulnerability
reporting:

<https://github.com/htooaunglin97/pglens/security/advisories/new>

Include the affected version/commit, a minimal reproduction, and the impact.
You can expect an acknowledgement within 72 hours.

## Threat model (summary)

- **Local-only by design.** The server binds to `127.0.0.1` and is intended for
  disposable local lab databases.
- **Loopback is not a trust boundary.** Any website can send requests to
  `127.0.0.1`; therefore every HTTP request and WebSocket upgrade must carry a
  startup-generated bearer token. Host/Origin allowlisting (anti DNS-rebinding)
  is required before the web shell is considered production-ready.
- **The SQL parser is never a security boundary.** Read-only enforcement relies
  on PostgreSQL roles/grants plus `default_transaction_read_only` and statement
  timeouts.
- **Secrets** live in the OS keyring. The no-persist fallback must never write
  passwords to disk, logs, or `localStorage`.
- **The LLM is optional and untrusted.** Catalog comments are treated as
  untrusted input; generated SQL is never auto-executed.

## Out of scope for v1.0

- Multi-tenant hosting, cloud credential vaults, and remote access.
- Arbitrary write/DDL execution against production databases.
- Security guarantees for third-party LLM providers.

See [docs/PRD.md](docs/PRD.md) for the full safety model.
