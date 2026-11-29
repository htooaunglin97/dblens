# PgLens: Product Requirements

| | |
|---|---|
| Status | Draft, pre-development |
| Database support | PostgreSQL 15-18 |
| Delivery | Local web shell (Axum) first, Tauri v2 later |
| Budget | About 180 hours over 16 part-time weeks |

## 1. Overview

PgLens is a PostgreSQL client for developers working with local or disposable
databases. The main job is diagnosing slow queries: run a statement with bounded
result paging, inspect an `EXPLAIN` plan, and optionally ask a local model to
explain what the planner did. It connects to an existing server; it is not a
database engine.

The closest comparison is DBeaver or pgAdmin, with more attention to plan
inspection and less to administration. PgLens is not a multi-database client, a
migration tool, or a BI tool.

Success check: by week 12, I use PgLens instead of `psql` and DBeaver for normal
development work. If that is not true, the feature list needs another pass.

## 2. Scope

### 2.1 In v1.0

- PostgreSQL 15-18 only.
- Connection profiles with save, test, connect, and disconnect; keyring storage;
  SSL modes; a colour and label per connection.
- Schema explorer backed by `pg_catalog`.
- Multi-tab CodeMirror 6 editor with execute-at-cursor, execute-selection, and
  identifier completion from the cached catalog.
- Cursor-based paging with a pinned connection per result tab.
- Cancellation, timeouts, and one error taxonomy across transports.
- Virtualized result grid with NULL handling, a cell viewer, copy, and CSV/JSON
  export.
- Table preview: double-click a table to fetch the first 200 rows.
- Query history and session restore, stored in a local SQLite file.
- `EXPLAIN (FORMAT JSON)` viewer. `EXPLAIN ANALYZE` is opt-in.
- `pg_stat_statements` viewer when the extension is available.
- Local web shell with a loopback server and startup token.
- Sanitized telemetry export and a fault-injection harness for the ML work.

### 2.2 Out of scope

MySQL, MariaDB, SQLite, Oracle, and SQL Server. SSH tunneling. Hosted
multi-user service, authentication, or tenant isolation. Cloud credential
storage. Multi-dialect autocomplete. Full SQL validation. Automatic execution
of AI-generated SQL. Migrations. ER diagram editing. Stored procedure debugging.
A plugin marketplace. pgvector or RAG over schema docs. Tool-calling agents.

### 2.3 Cut order

If the schedule slips, cut in this order:

1. Tauri shell (Step 8)
2. LLM assistant (Step 10)
3. Isolation Forest (keep the MAD baseline and fault harness)
4. `pg_stat_statements` page
5. macOS signing and notarization

Failure-path tests are not on this list.

## 3. Constraints

| Area | Rule |
|---|---|
| Parsing | The SQL parser is used for splitting, completion, and editor hints. It is not an access-control mechanism. |
| Local server | Binding to `127.0.0.1` is not authentication. Every route except `/healthz` needs the startup token. |
| Privileges | The app does not escalate permissions. Write mode requires credentials that already have write grants. |
| Resource use | Pool size, fetch batch, cursor lifetime, WebSocket credit, LLM tokens, and log size all have limits. |
| Unknown types | An unrecognized OID produces a placeholder cell, not a failed result set. |
| Editor state | Tabs and unsaved buffers survive refresh, reconnect, and crash. |
| Adapters | Axum and Tauri handlers call the same application use cases. |
| Tests | Each requirement has an automated test, including at least one failure path per feature. |

## 4. Architecture

### 4.1 Workspace

```text
pglens/
├── crates/
│   ├── core-domain/        errors, cells, column metadata
│   ├── core-application/   use cases and port traits
│   ├── infra-postgres/     SQLx catalog, cursors, cancel, explain, stats
│   ├── infra-secrets/      OS keyring and no-persist fallback
│   ├── infra-state/        local SQLite: tabs, history, settings
│   ├── infra-llm/          Ollama and OpenAI-compatible providers
│   ├── adapter-http/       Axum, WebSocket, OpenAPI, token guard
│   ├── adapter-tauri/      Tauri commands (later)
│   └── app-cli/            composition root
├── web/                    Angular app and DbmsTransport
├── ml/                     telemetry analysis and evaluation
├── fixtures/               EXPLAIN snapshots and test schemas
└── docs/decisions/         ADRs
```

Dependencies point inward. `core-application` does not import SQLx, Axum, or
Tauri.

### 4.2 Layer responsibilities

| Layer | Owns | Does not own |
|---|---|---|
| `core-domain` | Error categories, `Cell`, `ColumnMeta` | Database access, HTTP |
| `core-application` | Use cases, port traits | Framework types, SQL strings |
| `infra-*` | SQLx queries, keyring, SQLite, HTTP clients | UI decisions |
| `adapter-*` | Request parsing, auth, response mapping | Business rules |
| `app-cli` | Wiring, configuration, startup | Feature logic |

Transactions are passed into ports explicitly. There is no hidden
transaction-per-request layer.

### 4.3 Transport contract

The Rust DTOs are the source. `utoipa` generates `openapi.json`, and
`openapi-typescript` generates the TypeScript types used by both transports.

```text
Rust DTOs -> utoipa -> openapi.json -> openapi-typescript -> web/src/api/schema.d.ts
```

Angular features depend on `DbmsTransport`. `HttpTransport` exists now.
`TauriTransport` will implement the same interface later. The contract test
suite runs against both.

### 4.4 Value encoding

```rust
pub enum Cell {
    Null,
    Text { value: String },
    Number { raw: String },                      // int8 and numeric
    Bool { value: bool },
    Json { value: serde_json::Value },
    Bytes { hex_prefix: String, len: usize },
    Unsupported { oid: u32, type_name: String },
}

pub struct ColumnMeta {
    pub name: String,
    pub type_oid: u32,
    pub type_name: String,
    pub typmod: i32,                             // numeric(12,2), varchar(32)
}
```

`int8` and `numeric` are sent as strings. JSON numbers cannot represent every
64-bit integer, and bigserial IDs and money columns are common enough that silent
rounding is not acceptable. `bytea` is truncated to a hex prefix plus length.
Unknown OIDs use `Unsupported` so one column does not break the result.

### 4.5 Error mapping

| SQLSTATE | Code | HTTP |
|---|---|---|
| `28P01`, `28000` | `AuthFailed` | 401 |
| `3D000` | `DatabaseNotFound` | 404 |
| `08001`, `08003`, `08006` | `ConnectionLost` | 503 |
| `57014` | `TimedOut` or `Cancelled` | 408 or 499 |
| `55P03` | `LockTimeout` | 409 |
| `25P03` | `IdleInTransactionTimeout` | 409 |
| `42501` | `PermissionDenied` | 403 |
| `42P01` | `UndefinedObject` | 404 |
| `42601` | `SyntaxError` | 400 |

`57014` covers both a user cancel and a timeout. The code that issues the cancel
records why it did so, then maps the error using that intent. Without this, the
history badge shows the wrong status.

Library crates use `thiserror`. `anyhow` is limited to `app-cli`. Driver error
strings are not forwarded because they can contain connection details.

### 4.6 Connection and session model

```text
Pool per connection profile:
  data    4   one pinned connection per open cursor
  control 1   reserved for cancel, terminate, health checks
  catalog 1   introspection and stats
```

- A connection is pinned per editor tab while a cursor is open. `SET`, temporary
  tables, and `BEGIN` then behave the way the user expects.
- Pool exhaustion returns `TooManyOpenResults` with a message telling the user
  to close a result tab. It does not wait forever.
- Cursors are closed after five minutes idle. An open cursor holds a snapshot
  and can block `VACUUM`.

### 4.7 Local state

State lives in `~/.pglens/state.db` (SQLite, managed with `sqlx migrate`). It is
separate from the target database and holds connection profiles without
secrets, open tabs and buffers, query history, settings, and telemetry.

## 5. Safety

### 5.1 Read-only enforcement

No single mechanism covers all cases:

| Statement | SELECT-only grants | `READ ONLY` transaction | Both |
|---|---|---|---|
| `UPDATE t SET ...` | blocked | blocked | blocked |
| `SELECT ... FOR UPDATE` | allowed | blocked | blocked |
| `SELECT setval(...)` | blocked | allowed | blocked |
| `SELECT security_definer_fn()` | allowed | allowed | allowed |
| `SELECT pg_sleep(1e9)` | allowed | allowed | needs a timeout |

The app uses all three:

1. A non-superuser, non-owner role with `SELECT` only.
2. `default_transaction_read_only = on` and `BEGIN READ ONLY` for each batch.
3. `statement_timeout`, `lock_timeout`, and
   `idle_in_transaction_session_timeout`.

Every acquired connection runs the same setup:

```sql
SET application_name = 'pglens';
SET default_transaction_read_only = on;
SET statement_timeout = '15s';
SET lock_timeout = '2s';
SET idle_in_transaction_session_timeout = '120s';
SET search_path = pg_catalog, public;
```

### 5.2 Write access

A client that cannot run `INSERT` is hard to use for daily work. The plan is a
per-connection mode:

- `read-only` is the default.
- `lab-write` requires the user to enable it, supply credentials that already
  have write grants, and confirm the host in a dialog.
- The app does not grant permissions. It only stops applying read-only session
  settings.
- Connections to non-loopback hosts show a persistent banner. Connections marked
  `prod` require a typed confirmation.

### 5.3 Local web server

Any web page can send a request to `127.0.0.1`, and a WebSocket upgrade is not
protected by CORS. The server therefore checks:

```text
1. Host is 127.0.0.1:<port> or localhost:<port>
2. Origin, when present, is in the allowlist (also on WebSocket upgrades)
3. Authorization: Bearer <startup token>, compared in constant time
4. Mutating routes require Content-Type: application/json
5. No Access-Control-Allow-Origin: *
6. Reject Sec-Fetch-Site: cross-site
```

Items 1, 2, 4, 5, and 6 are still to implement. The token guard and its tests
exist now.

The token is delivered in the URL fragment. Angular removes it from the address
bar and keeps it in memory.

### 5.4 Secrets

Passwords go in the OS keyring. On Linux that requires Secret Service
(`libsecret` or `gnome-keyring`). Headless, WSL, and container environments may
not have it, so the app needs a no-persist mode with a clear message. It should
not crash.

Logs and error messages are scrubbed for passwords, connection URLs, and query
literals.

### 5.5 Desktop shell

When Tauri is added, use a narrow capability list. No broad filesystem or shell
access. Strict CSP, `withGlobalTauri: false`, and no devtools in release builds.

## 6. Requirements

Test tags: `[U]` unit, `[I]` integration with PostgreSQL, `[E]` Playwright,
`[C]` contract test over both transports, `[P]` property or fuzz test.

### F1: Connection management

| AC | Requirement | Test |
|---|---|---|
| 1.1 | Test Connection returns server version and round-trip time in under 2 seconds | I |
| 1.2 | Auth, network, and missing-database failures map to the error table above | I |
| 1.3 | Passwords do not appear in `localStorage`, request payloads, or logs | E, U |
| 1.4 | A superuser or table-owner login requires explicit confirmation | I |
| 1.5 | SSL modes `disable` through `verify-full`; Unix socket supported | I |
| 1.6 | Missing keyring falls back to no-persist mode | I |
| 1.7 | Non-loopback connections show a persistent banner | E |
| 1.8 | Unauthenticated execution request returns 401 and is logged | I |

### F2: Schema explorer

| AC | Requirement | Test |
|---|---|---|
| 2.1 | Non-system schemas list tables, columns with type and nullability, indexes, and primary/foreign keys | I |
| 2.2 | Refresh keeps open tabs and unsaved text | E |
| 2.3 | Empty schemas and missing permissions show an explicit state | I |
| 2.4 | Cached catalog serves completion in under 50 ms at p95 | U |
| 2.5 | Double-clicking a table opens the first 200 rows | E |

### F3: SQL editor

| AC | Requirement | Test |
|---|---|---|
| 3.1 | Execute statement at cursor (Ctrl+Enter), execute selection, and return byte spans from the splitter | U, P |
| 3.2 | Multiple tabs with dirty indicators; buffers restore after restart | E |
| 3.3 | Completion offers keywords and identifiers from the cached catalog | U |
| 3.4 | PostgreSQL error position becomes an editor marker; detail and hint are visible | E |
| 3.5 | Splitter handles comments, dollar quoting, nested quotes, and semicolons inside strings | P |

### F4: Bounded execution

| AC | Requirement | Test |
|---|---|---|
| 4.1 | `SELECT *` on a million rows fetches fixed-size batches into Rust and the DOM | I, E |
| 4.2 | Server-side cursor is closed when the result tab closes; connection pinned per tab | I |
| 4.3 | Total query lifetime is bounded by a Rust wall-clock deadline, even when each `FETCH` succeeds | I |
| 4.4 | UI requests more rows; the server does not push unbounded WebSocket frames | I |
| 4.5 | Pool exhaustion returns `TooManyOpenResults` instead of blocking | I |
| 4.6 | Idle cursor closes after five minutes and the UI says the result expired | I |
| 4.7 | Lost connection keeps already fetched rows and marks the result partial | I |
| 4.8 | Row count shows `200+` rather than running `COUNT(*)` | U |

Cursor sequence:

```sql
BEGIN READ ONLY;
SET LOCAL statement_timeout = '15s';
SET LOCAL lock_timeout = '2s';
DECLARE c NO SCROLL CURSOR FOR <user sql>;
FETCH FORWARD 200 FROM c;
-- repeat on scroll
CLOSE c;
COMMIT;
```

Do not use `WITH HOLD`. It materializes the full result at `COMMIT`. `EXPLAIN`
does not use the cursor path.

### F5: Result grid

| AC | Requirement | Test |
|---|---|---|
| 5.1 | NULL, empty string, timestamps, and JSON are visually distinct and readable | E |
| 5.2 | `int8` and `numeric` values keep full precision end to end | I, U |
| 5.3 | Unknown OID shows a placeholder cell while the query succeeds | I |
| 5.4 | Copy cell, row, or row with headers; export CSV and JSON | E |
| 5.5 | Long text, JSON, and `bytea` open in a detail viewer | E |
| 5.6 | Grid keeps fewer than 500 DOM nodes while scrolling a million rows (AG Grid Community, Infinite Row Model) | E |

### F6: Cancellation

| AC | Requirement | Test |
|---|---|---|
| 6.1 | Cancel calls `pg_cancel_backend(pid)` from the reserved control connection | I |
| 6.2 | Cancel intent is recorded before the call, so `57014` maps correctly | I |
| 6.3 | `pg_terminate_backend` is used only after a grace period | I |
| 6.4 | Cancel still works when every data slot is busy | I |
| 6.5 | Cancelled connection returns to the pool in a clean state | I |

```rust
let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
    .fetch_one(&mut *data_conn).await?;

// Different connection, from the reserved control slot.
sqlx::query("SELECT pg_cancel_backend($1)").bind(pid)
    .execute(&mut *control_conn).await?;
```

### F7: History

| AC | Requirement | Test |
|---|---|---|
| 7.1 | Every run records timestamp, duration, row count, and status (ok, error, cancelled, timeout) | I |
| 7.2 | History survives restart with versioned migrations | I |
| 7.3 | Re-running a history entry opens a new tab | E |

### F8: EXPLAIN viewer

| AC | Requirement | Test |
|---|---|---|
| 8.1 | Default is `EXPLAIN (FORMAT JSON)`. `ANALYZE` needs explicit opt-in and a warning that the statement will run | E |
| 8.2 | Tree shows node type, estimated rows, and total cost; with `ANALYZE`, also actual rows, loops, and buffers | I |
| 8.3 | Highlight actual/estimated ratios above 10x or below 0.1x | U |
| 8.4 | Unknown JSON fields do not break deserialization | I |
| 8.5 | Snapshot tests use fixtures from PostgreSQL 15, 16, 17, and 18 plus an unknown-field fixture | I |

### F9: Activity and stats

| AC | Requirement | Test |
|---|---|---|
| 9.1 | `pg_stat_statements` page shows calls, total time, mean time, and rows; missing extension is handled | I |
| 9.2 | Blocking tree uses `pg_locks` and `pg_stat_activity.wait_event` | I |
| 9.3 | Both pages use the same read-only and timeout rules as query execution | I |

### F10: Shell parity

| AC | Requirement | Test |
|---|---|---|
| 10.1 | F1 through F8 behave the same over HTTP and Tauri | C |
| 10.2 | Feature components contain no platform checks | U |
| 10.3 | Adapters contain no business logic | Review, dependency check |

### F11: Telemetry and ML

| AC | Requirement | Test |
|---|---|---|
| 11.1 | Export CSV/JSONL with an explicit field allowlist: query fingerprint, duration, row count, plan stats | U |
| 11.2 | Export excludes passwords, literal values, and result rows; a fixture with secrets in literals checks this | U |
| 11.3 | Fault harness creates labelled cases: dropped index, low `work_mem`, `pg_sleep`, held row lock | I |
| 11.4 | `ml/` runs from the CLI and under pytest without notebooks | I |
| 11.5 | Chronological split grouped by fingerprint; report precision@k for a MAD baseline and Isolation Forest | I |
| 11.6 | MAD baseline ships even if Isolation Forest is cut | I |

### F12: LLM assistant

| AC | Requirement | Test |
|---|---|---|
| 12.1 | No provider configured means no errors and no disabled features elsewhere | I |
| 12.2 | Ollama is the default; remote providers need per-connection opt-in | E |
| 12.3 | The exact request payload can be previewed before sending | E |
| 12.4 | Row data is not sent by default; schema only | U |
| 12.5 | Catalog comments are treated as untrusted text | U |
| 12.6 | Generated SQL is shown for review and is not executed automatically | E |
| 12.7 | Token limit, request timeout, and cancellation are enforced | I |

## 7. Performance targets

| Metric | Target | Measurement |
|---|---|---|
| Cold start to usable | under 1 s | Playwright timing |
| Idle memory | under 150 MB | CI smoke benchmark |
| First 200 rows | under 300 ms at p95 | integration benchmark |
| Completion | under 50 ms at p95 | unit benchmark on cached catalog |
| DOM nodes at 1M rows | under 500 | Playwright DOM count |
| Browser heap during scroll | no upward trend | Playwright with CDP |
| Cancel to UI acknowledgement | under 500 ms | integration test |

## 8. Testing

- `testcontainers-rs` with PostgreSQL 15, 16, 17, and 18, plus seeded schemas.
- Contract suite parameterised over HTTP and Tauri.
- Golden `EXPLAIN` JSON snapshots per PostgreSQL version.
- `proptest` for the statement splitter and `Cell` codec. Fuzz the SQL parser
  because it reads untrusted input.
- Playwright covers connect, browse, execute, cancel, and export.
- Signal-based frontend state; RxJS stays at the transport boundary.
- Chaos cases: kill PostgreSQL mid-cursor, exhaust the pool, revoke grants
  mid-session.

## 9. Build and release

- GitHub Actions on Ubuntu, macOS, and Windows: `fmt`, `clippy -D warnings`,
  tests, `cargo deny`, `cargo audit`, `npm audit`, bundle budgets.
- `tracing` logs with request IDs and a redaction layer. `/healthz` and
  `/metrics` in web mode.
- OpenAPI served at `/api/docs`. Generated TypeScript is committed and checked
  for drift.
- SBOM with CycloneDX, pinned toolchain, committed lockfiles.
- Release workflow builds the CLI for Linux, macOS, and Windows. Tauri
  artifacts and macOS signing come later.
- Licence is `MIT OR Apache-2.0`. AG Grid Community is MIT; the server-side row
  model is paid, so use the infinite row model. CodeMirror 6 and pev2 are MIT.

## 10. Delivery plan

Each step has a definition of done. Cut lines are in section 2.3.

### Step 0: Skeleton (week 1, about 10 h)

Pin versions. Verify the SQLx query protocol choice. Create the workspace and
CI. Add the lab database with seed data. Done when `cargo test`, `ng build`, and
CI pass.

### Step 1: Contracts and errors (week 2, about 10 h)

Add the full error mapping, port traits, `Cell`, and `ColumnMeta`. Generate the
OpenAPI contract and TypeScript types. Add the local SQLite store and its first
migration. Done when the contract drift check runs in CI.

### Step 2: Connections and secrets (week 3, about 11 h)

Connection profiles, test connection, SSL modes, keyring and fallback. Apply the
session settings from section 5.1. Refuse owner and superuser logins without
confirmation. Add the remaining Host and Origin checks. Done when F1 passes.

### Step 3: Catalog and explorer (weeks 4-5, about 22 h)

Introspection queries, cache, tree UI, empty and permission states, table
preview. Done when F2 passes and refresh keeps unsaved editor text.

### Step 4: Editor (week 6, about 11 h)

CodeMirror 6 tabs, statement splitter with spans, execute-at-cursor and
selection, completion, error markers, autosave. Done when F3 passes, including
the splitter property tests.

### Step 5: Bounded execution (weeks 7-8, about 22 h)

This is the highest-risk part. Cursor lifecycle, pinned connections, pool
budget, reserved control slot, WebSocket credits, idle reaper, and wall-clock
deadline. Done when F4 passes. If it slips, cut Steps 8 and 10, not the tests.

### Step 6: Grid, cancel, history, export (week 9, about 11 h)

AG Grid infinite row model, NULL and precision handling, cell viewer, copy,
CSV/JSON export. Cancel through the control connection. History persistence.
Done when F5, F6, and F7 pass. Check the daily-use criterion here.

### Step 7: EXPLAIN viewer (weeks 10-11, about 22 h)

Plan tree, `ANALYZE` opt-in, actual/estimated highlighting, fixtures for
PostgreSQL 15-18. Add the `pg_stat_statements` and blocking pages if there is
time. Done when F8 passes.

### Step 8: Tauri shell (weeks 12-13, about 22 h)

Thin commands over the same use cases, narrow capabilities, contract tests
against `TauriTransport`. Done when F10 passes without new business logic.

### Step 9: Telemetry and ML (week 14, about 11 h)

Field-allowlist export, fault harness, MAD baseline, and optionally the
Isolation Forest comparison. Done when F11.1-11.4 and F11.6 pass.

### Step 10: LLM assistant (week 15, about 11 h)

Ollama provider, payload preview, redaction, review gate, timeouts. Done when
F12 passes.

### Step 11: Release (week 16, about 11 h)

Chaos tests, performance measurements, Linux and Windows packages, README,
threat model, and ADRs. Done when section 7 targets are met and the build is
installable from the README.

## 11. Risks

| Risk | Likelihood | Response |
|---|---|---|
| Cursor and connection-affinity work takes longer than planned | High | Four weeks are reserved for Steps 5 and 6; Tauri and the LLM are cut first |
| Work and study reduce the weekly hours | High | The cut order is decided in advance; re-plan weekly |
| A framework major changes mid-project | Medium | Versions frozen in Step 0 |
| AG Grid feature turns out to be paid | Medium | Infinite Row Model checked in Step 0 |
| Linux keyring or WebKitGTK differences | Medium | No-persist fallback; Tauri is cuttable |
| The tool is not useful day to day | Medium | Check at week 12; write mode exists for daily work |
| ML has no useful signal | High | Fault injection creates labels; the MAD baseline ships regardless |

## 12. Done criteria

- F1 through F12 pass, except features removed by the cut order.
- Contract tests pass on every transport that ships.
- Performance targets in section 7 are measured and recorded.
- Threat model, redaction tests, and the 401 test are present.
- ADRs are committed and current.
- CI is green on all three platforms; SBOM and licence audit are clean.
- Linux and Windows artifacts can be installed by following the README.
- I have used PgLens instead of `psql` and DBeaver for a full week.
