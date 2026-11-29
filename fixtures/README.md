# `fixtures/` — test fixtures

Reserved for versioned PostgreSQL fixtures. Nothing is committed here yet.

Planned contents:

- `explain/pg15/`, `explain/pg16/`, `explain/pg17/`, `explain/pg18/` —
  golden `EXPLAIN (FORMAT JSON)` snapshots for the plan viewer.
- `explain/unknown-fields.json` — a synthetic fixture proving that newer
  PostgreSQL fields do not break deserialization.
- `schemas/` — seeded schemas for catalog, cursor, and permission tests.

The disposable lab seed currently lives in
[`docker/init/001_readonly_role.sql`](../docker/init/001_readonly_role.sql).
Production-like integration tests will use `testcontainers-rs` against the
PostgreSQL 15–18 matrix.
