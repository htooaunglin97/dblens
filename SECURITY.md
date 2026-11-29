# Security

## Reporting

Use GitHub's private vulnerability reporting:

<https://github.com/htooaunglin97/pglens/security/advisories/new>

Do not open a public issue. Include the commit, a minimal reproduction, and the
impact. I aim to acknowledge reports within 72 hours.

## Scope

PgLens is pre-alpha. Only the latest commit on `main` gets fixes.

## Security model

PgLens runs on your machine and connects to databases you already have access
to. The local web server binds to `127.0.0.1` and requires a token generated at
startup.

Four things are easy to get wrong here:

- Loopback is not a trust boundary. A web page can send requests to
  `127.0.0.1`, and DNS rebinding can get around a naive origin check. The bearer
  token is the current guard. Host/Origin checks and WebSocket validation are
  still to do.
- The SQL parser does not enforce read-only access. Enforcement comes from
  PostgreSQL roles and grants, `default_transaction_read_only`, and statement
  timeouts.
- Secrets belong in the OS keyring. If the keyring is unavailable, the app
  should offer a no-persist mode instead of writing a password to disk.
- LLM output is a suggestion. Catalog comments are untrusted input, and
  generated SQL is shown for review. It is not executed automatically.

## Not covered

Hosted deployments, remote access, cloud credential storage, and write access
to production databases are out of scope for v1.0. See
[docs/PRD.md](docs/PRD.md).
