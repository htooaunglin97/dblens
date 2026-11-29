# `fixtures/`

Reserved for versioned PostgreSQL test fixtures. Nothing is committed here yet.

Planned contents:

- `explain/pg15/`, `explain/pg16/`, `explain/pg17/`, `explain/pg18/`: golden
  `EXPLAIN (FORMAT JSON)` snapshots for the plan viewer.
- `explain/unknown-fields.json`: a synthetic fixture for fields added by newer
  PostgreSQL releases.
- `schemas/`: seeded schemas for catalog, cursor, and permission tests.

The disposable lab seed currently lives in
[`docker/init/001_readonly_role.sql`](../docker/init/001_readonly_role.sql).
Integration tests will use `testcontainers-rs` against PostgreSQL 15 through 18.
