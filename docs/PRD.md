# PgLens — Product Requirements Document (PRD) v2.0

**A local-first PostgreSQL workbench that explains why your query is slow — safely**

| Field | Value |
|---|---|
| Status | Draft / pre-development |
| Timeline | 16 weeks, part-time (~10–12 h/week ≈ 180 h budget) |
| Delivery | Local web shell (Axum) first, Tauri v2 desktop second |
| Scope | PostgreSQL 15–18 only |
| Supersedes | v1.0 “Open-DBMS” |
| Owner | PgLens contributors |

> **Naming note:** “Open-DBMS” was misleading — this is a database **client**, not a
> storage engine. The name `PgLens` reflects the differentiator: diagnostics.

---

## 0. Changelog from v1.0 — what moved and why

| v1.0 | v2.0 | Reason |
|---|---|---|
| “Bounded memory” as one AC | Cursor pagination + connection affinity + flow control as a feature group | It is an architecture decision, not a feature |
| Cancel mentioned only in history | Full cancel feature + SQLSTATE disambiguation | Dropping a future does not stop the PostgreSQL backend |
| Read-only via grants | Three-layer safety model | Grants alone allow `SELECT … FOR UPDATE`; read-only alone allows `setval()` |
| Loopback bind = secure | Token + Host/Origin allowlist on HTTP and WS | Any website can POST to `127.0.0.1`; WS ignores CORS |
| “Common PostgreSQL types” | Explicit `Cell` wire codec + `typmod` | `int8`/`numeric` through `f64` silently corrupts data |
| No statement-at-cursor | Core editor feature | Nobody executes the whole buffer |
| No result export | Copy/export as must-have | The most-used action in any SQL client |
| Unsupervised Isolation Forest | Fault-injection harness + labeled eval | No labels = no evaluation = no credibility |
| Dual-shell parity by week 12 | Web-first; Tauri at week 12 as cuttable | Parity cost is the biggest schedule risk |
| “Faster than DBeaver” | “Explains why it’s slow, safely” | Unprovable claim vs. defensible niche |
| AG Grid Community or CDK | AG Grid Community + Infinite Row Model | Server-Side Row Model is paid Enterprise |

---

## 1. Product vision

One sentence: **A PostgreSQL workbench where every slow query comes with an
explanation, every connection is read-only by default, and nothing leaves your
machine unless you explicitly approve it.**

Why someone switches from DBeaver/pgAdmin: not speed (unprovable), but the
diagnostics loop:

- `EXPLAIN (ANALYZE, BUFFERS)` visualized with actual-vs-estimated row ratios
  and hot-path highlighting.
- `pg_stat_statements` dashboard — real workload, not guesses.
- Blocking/lock tree from `pg_locks` + `pg_stat_activity`.
- Index-advisor-lite from `pg_stat_user_tables`.
- Optional local LLM that explains a plan in prose, never executes anything.

**Anti-goals:** not a DBA admin console, not a migration tool, not a
multi-engine client, not a BI tool.

**Dogfood gate (the real success metric):** by week 12, I use PgLens instead of
`psql`/DBeaver for daily work. If false, the feature list is wrong regardless
of what is checked off.

---

## 2. Scope

### 2.1 In scope — v1.0 must-haves

- PostgreSQL 15–18 only (14 is EOL).
- Connection profiles: save/test/connect/disconnect, OS keyring, SSL modes,
  per-connection color + label.
- Schema & object explorer via `pg_catalog`.
- Multi-tab CodeMirror 6 editor: statement-at-cursor, execute-selection,
  schema-aware completion.
- Cursor-based bounded execution with pinned connections and credit-based flow
  control.
- Cancellation, timeouts, and a stable error taxonomy.
- Virtualized result grid: NULL fidelity, cell detail viewer, copy, CSV/JSON
  export.
- Table data preview (double-click → first 200 rows).
- Query history + session persistence (local SQLite).
- `EXPLAIN (FORMAT JSON)` plan viewer; `ANALYZE` strictly opt-in.
- `pg_stat_statements` viewer (graceful if extension absent).
- Local web shell (Axum, loopback + token).
- Sanitized telemetry export + fault-injection eval harness.

### 2.2 Cuttable in order (kill criteria, decided now)

When behind schedule, cut in this exact order — **never cut failure-path
tests**:

1. Tauri desktop shell (Step 8)
2. LLM assistant (Step 10)
3. Isolation Forest (keep MAD baseline + fault harness)
4. `pg_stat_statements` page
5. macOS packaging (signing/notarization costs money + days)

### 2.3 Explicitly out of scope

MySQL/MariaDB/SQLite/Oracle/SQL Server · SSH bastion tunneling · hosted
SaaS/auth/tenancy · cloud credential vaults · multi-dialect autocomplete · full
semantic SQL validation · auto-executed AI SQL · automated migrations · ER
diagram editor · procedure debugger · plugin marketplace · pgvector/RAG over
schema docs (v2) · tool-calling agents (v1.1).

---

## 3. Non-negotiable engineering principles

| # | Principle | Consequence |
|---|---|---|
| P1 | The parser is UX, never a security boundary | `sqlparser` powers splitting/completion only. Enforcement = DB grants + session GUCs |
| P2 | Loopback is not a security boundary | Token + Host/Origin validation on every HTTP request and WS upgrade |
| P3 | The app never escalates privileges | “Unlock writes” requires user-supplied credentials that already have grants |
| P4 | Nothing unbounded | Pool size, fetch batch, cursor lifetime, WS credits, LLM tokens, log volume |
| P5 | Degrade, don’t fail | Unknown type OID → one placeholder cell, not a failed query. No LLM → zero errors |
| P6 | Never lose user text | Autosave editor buffers; refresh/reconnect/crash preserve tabs |
| P7 | Adapters are thin | Axum handlers and Tauri commands call identical use cases |
| P8 | Every claim is a test | An AC without an automated test is not done |

---

## 4. Architecture

### 4.1 Crate layout (ports & adapters)

```text
pglens/
├── crates/
│   ├── core-domain/        # entities, Cell, DomainError, fingerprints. No I/O deps.
│   ├── core-application/   # use cases + port traits. Depends only on core-domain.
│   ├── infra-postgres/     # SQLx: catalog, cursors, cancel, explain, stats
│   ├── infra-secrets/      # OS keyring + no-persist fallback
│   ├── infra-state/        # local SQLite (sqlx migrate): tabs, history, settings
│   ├── infra-llm/          # Ollama / OpenAI-compatible behind LlmProvider trait
│   ├── adapter-http/       # Axum + WS + utoipa OpenAPI + auth guard
│   ├── adapter-tauri/      # Tauri v2 commands (Step 8, cuttable)
│   └── app-cli/            # composition root, `pglens serve`, config, token print
├── web/                    # Angular (pinned major), DbmsTransport seam
├── ml/                     # Python: telemetry, MAD baseline, IForest, fault harness
├── fixtures/               # seeded schemas + EXPLAIN JSON from PG 15/16/17/18
└── docs/decisions/         # ADRs
```

Dependency rule: arrows point inward. `core-application` must compile with zero
SQLx/Axum/Tauri imports. Enforce in CI with a dependency-graph check.

### 4.2 Spring Boot → Rust mental map

| Spring | PgLens |
|---|---|
| `@Service` | use-case struct in `core-application` |
| Repository interface | port trait (`QueryPort`, `CatalogPort`, `SecretPort`, `StatePort`) |
| `@Controller` | Axum handler / Tauri command — thin, no logic |
| DI container | `Arc<dyn Port>` wired in `app-cli` composition root |
| `@Transactional` | explicit transaction handle passed into ports |
| `@ControllerAdvice` | one `DomainError` enum → code + HTTP status + IPC payload |
| Bean validation | newtype constructors (`NonEmptyDbName`, `BatchSize`) |

### 4.3 Contract-first transport seam

```text
Rust DTOs ──utoipa──> openapi.json ──openapi-typescript──> web/src/api/schema.d.ts
```

- One wire contract consumed by both transports. Kills DTO drift.
- `DbmsTransport` interface in Angular; `HttpTransport` and `TauriTransport`
  implementations.
- Zero `if (isDesktop)` inside feature components.
- One shared contract test suite, parameterized over transport. Parity is
  proven, not asserted.

### 4.4 Cell wire codec (the type-fidelity contract)

```rust
pub enum Cell {
    Null,
    Text(String),
    Number { raw: String },                        // int8/numeric: ALWAYS string on the wire
    Bool(bool),
    Json(serde_json::Value),
    Bytes { hex_prefix: String, len: usize },      // don't ship 50 MB of bytea
    Unsupported { oid: u32, type_name: String },   // placeholder, never an error
}

pub struct ColumnMeta {
    pub name: String,
    pub type_oid: u32,
    pub type_name: String,
    pub typmod: i32,   // renders numeric(12,2), varchar(32) correctly
}
```

Rules: never route `int8`/`numeric` through `f64` (JS breaks above `2^53` —
bigserial IDs and money). Never fail a query because of one unknown OID
(domains, ranges, composites, PostGIS, vector).

### 4.5 Error taxonomy (single source of truth)

| SQLSTATE | DomainError | HTTP | UI |
|---|---|---|---|
| `28P01` / `28000` | `AuthFailed` | 401 | “Check user/password” |
| `3D000` | `DatabaseNotFound` | 404 | “Database does not exist” |
| `08001`/`08003`/`08006` | `ConnectionLost` | 503 | Reconnect affordance, keep fetched rows |
| `57014` | `TimedOut` or `Cancelled` | 408 / 499 | Disambiguate by recorded intent |
| `55P03` | `LockTimeout` | 409 | “Blocked by another session” + link to lock tree |
| `25P03` | `IdleInTransactionTimeout` | 409 | “Result expired, re-run” |
| `42501` | `PermissionDenied` | 403 | Empty/permission state in explorer |
| `42P01` | `UndefinedObject` | 404 | Suggest refresh catalog |
| `42601` | `SyntaxError` | 400 | Squiggle at position offset |

`thiserror` in libraries, `anyhow` only at the composition root. Never forward
raw driver strings (they can embed connection URLs).

### 4.6 Connection & session model

```text
Pool budget per connection profile:
  data slots  = 4   (one pinned per open result tab / cursor)
  control     = 1   (RESERVED: cancel, kill, health — never starved)
  catalog     = 1   (introspection, stats)
```

- Session semantics: connection pinned per editor tab. `SET`, temp tables, and
  `BEGIN` behave predictably. Documented in UI.
- Pool exhaustion returns a structured `TooManyOpenResults` error with “close
  a result tab” guidance — never a deadlock.
- Idle reaper: cursors closed after 5 min idle (they hold snapshots and block
  `VACUUM`).

### 4.7 Local state store

`~/.pglens/state.db` (SQLite, `sqlx migrate`), explicitly separate from the
target database:

- `connections` (no secrets)
- `tabs` (SQL text, cursor position, dirty flag)
- `history`
- `settings`
- `telemetry`

---

## 5. Safety model

### 5.1 Three layers — because none alone is sufficient

| Statement | SELECT-only grants | READ ONLY txn | Both |
|---|---|---|---|
| `UPDATE t SET …` | blocked | blocked | ✅ |
| `SELECT … FOR UPDATE` (row locks on a live DB) | allowed | blocked | ✅ |
| `SELECT setval('s', 1)` (sequences aren’t transactional) | blocked | allowed | ✅ |
| `SELECT evil_security_definer_fn()` | allowed | allowed | ❌ |
| `SELECT pg_sleep(1e9)` | allowed | allowed | needs timeout |

Therefore:

1. Dedicated non-superuser, non-owner, SELECT-only role (owners implicitly
   bypass grants).
2. `default_transaction_read_only = on` + `BEGIN READ ONLY` per batch.
3. `statement_timeout` / `lock_timeout` / `idle_in_transaction_session_timeout`.

Session bootstrap — every acquired connection:

```sql
SET application_name = 'pglens';        -- find yourself in pg_stat_activity
SET default_transaction_read_only = on;
SET statement_timeout = '15s';
SET lock_timeout = '2s';
SET idle_in_transaction_session_timeout = '120s';
SET search_path = pg_catalog, public;   -- pin: prevent search_path hijack
```

### 5.2 Write mode (honest design)

A client that can never run `INSERT` is a client you won’t use — and
dogfooding is what makes it good.

- Per-connection mode: **read-only (default)** | **lab-write**.
- `lab-write` requires: the user explicitly toggles it, supplies credentials
  that already hold write grants, and confirms a modal naming the host.
- The app never escalates. It defaults safely and warns loudly.
- Non-loopback connections show a persistent colored banner. Prod-labeled
  connections require typed confirmation.

### 5.3 Local web threat model

**Threat:** any website you visit can `fetch('http://127.0.0.1:PORT/execute')`.
Simple requests execute cross-origin; DNS rebinding defeats naive origin
checks; WebSockets are not subject to CORS at all. The endpoint runs SQL.

Required guard — every HTTP request and the WS upgrade:

```rust
// 1. Host header must be 127.0.0.1:<port> or localhost:<port>   (anti DNS-rebinding)
// 2. Origin, if present, must be in allowlist                  (INCLUDING WS upgrade)
// 3. Authorization: Bearer <startup-generated token>, constant-time compare
// 4. Content-Type: application/json on mutating routes         (blocks simple-request CSRF)
// 5. No Access-Control-Allow-Origin: *, no credentials mode
// 6. Sec-Fetch-Site: cross-site → reject
```

Token delivery: CLI prints `http://127.0.0.1:7878/#token=…`. Angular reads the
fragment (never sent to a server), keeps it in memory only. Not `localStorage`.

### 5.4 Secrets

- OS keyring in both shells (same machine, same API).
- Linux needs Secret Service (`libsecret`/`gnome-keyring`). Headless/WSL/Docker
  fails → documented no-persist fallback, never a crash.
- Redaction: tracing layer scrubs passwords, connection URLs, query literals —
  including in error messages and panic payloads.

### 5.5 Tauri hardening

Least-privilege capabilities only · no broad FS/shell access · strict CSP ·
`withGlobalTauri: false` · devtools disabled in release builds.

---

## 6. Functional requirements

Test tags: **[U]** unit · **[I]** integration against real PostgreSQL ·
**[E]** Playwright e2e · **[C]** contract (both transports) · **[P]**
property/fuzz.

### F1 — Connection management

| AC | Requirement | Test |
|---|---|---|
| 1.1 | Test Connection returns server version + RTT in <2 s | I |
| 1.2 | Failures map to the §4.5 taxonomy; no hang, no crash | I |
| 1.3 | Passwords never in `localStorage`, network payloads, or logs | E + U |
| 1.4 | Refuse superuser/owner without explicit confirmation | I |
| 1.5 | SSL modes `disable`→`verify-full`; Unix socket supported | I |
| 1.6 | Keyring unavailable → no-persist fallback with clear UI state | I |
| 1.7 | Per-connection color/label; non-loopback banner persistent | E |
| 1.8 | Unauthenticated `/execute` → 401, logged | I |

### F2 — Schema & object explorer

| AC | Requirement | Test |
|---|---|---|
| 2.1 | Non-system schemas → tables, columns (type + typmod + nullability), indexes, PK/FK | I |
| 2.2 | Refresh preserves all open tabs and unsaved text | E |
| 2.3 | Empty schema / restricted permissions → explicit state | I |
| 2.4 | Introspection cached; completion serves from cache in <50 ms p95 | U |
| 2.5 | Double-click table → preview first 200 rows | E |

### F3 — SQL editor

| AC | Requirement | Test |
|---|---|---|
| 3.1 | Execute statement at cursor (Ctrl+Enter); execute selection; splitter returns byte spans | U + P |
| 3.2 | Multi-tab with dirty indicators; buffers autosaved; restored after restart | E |
| 3.3 | Schema-aware completion: keywords + cached identifiers (single dialect) | U |
| 3.4 | PostgreSQL error position mapped to an editor squiggle; detail/hint surfaced | E |
| 3.5 | Splitter fuzzed: comments, dollar-quoting, nested quotes, `;` inside strings | P |

### F4 — Bounded execution (the hard core)

| AC | Requirement | Test |
|---|---|---|
| 4.1 | `SELECT *` on 1M rows fetches only bounded batches; no unbounded `Vec` or DOM | I + E |
| 4.2 | Server-side cursor lifecycle, connection pinned per result tab | I |
| 4.3 | `statement_timeout` applies per `FETCH` → Rust wall-clock budget bounds total runtime | I |
| 4.4 | Credit-based flow control: UI sends `fetch_more`; Rust never pushes unbounded WS frames | I |
| 4.5 | Pool exhaustion → structured `TooManyOpenResults`, never deadlock | I |
| 4.6 | Idle reaper closes cursors after 5 min; UI shows “result expired, re-run” | I |
| 4.7 | Connection loss mid-stream preserves fetched rows + partial badge | I |
| 4.8 | Never `COUNT(*)`. Display `200+` rows | U |

Cursor lifecycle:

```sql
BEGIN READ ONLY;
SET LOCAL statement_timeout = '15s';
SET LOCAL lock_timeout = '2s';
DECLARE c NO SCROLL CURSOR FOR <user sql>;
FETCH FORWARD 200 FROM c;   -- repeat on scroll credit
CLOSE c; COMMIT;
```

No `WITH HOLD` — holdable cursors materialize the full result at `COMMIT`.
`EXPLAIN` runs outside the cursor path.

### F5 — Result grid & export

| AC | Requirement | Test |
|---|---|---|
| 5.1 | `NULL` visually distinct from `''`; timezone/precision preserved; JSON legible | E |
| 5.2 | `int8`/`numeric` never traverse `f64`; large values exact end-to-end | I + U |
| 5.3 | Unknown OID → per-cell placeholder, query still succeeds | I |
| 5.4 | Copy cell / row / with-headers; export CSV + JSON of results | E |
| 5.5 | Cell detail viewer for long text/JSON/`bytea` | E |
| 5.6 | DOM node count <500 while scrolling 1M rows (AG Grid Infinite Row Model) | E |

### F6 — Cancel & timeouts

| AC | Requirement | Test |
|---|---|---|
| 6.1 | Cancel via `pg_cancel_backend(pid)` on the reserved control connection | I |
| 6.2 | `57014` disambiguated: intent recorded before issuing cancel | I |
| 6.3 | Escalate to `pg_terminate_backend` only after a grace period | I |
| 6.4 | Cancel works while all data slots are busy (no starvation) | I |
| 6.5 | Cancelled connection returned to pool in a clean state | I |

```rust
let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
    .fetch_one(&mut *data_conn).await?;

// on cancel — DIFFERENT connection, from the reserved control slot:
sqlx::query("SELECT pg_cancel_backend($1)").bind(pid)
    .execute(&mut *control_conn).await?;
```

### F7 — History & persistence

| AC | Requirement | Test |
|---|---|---|
| 7.1 | Every execution logged: timestamp, duration ms, row count, status (ok/error/cancelled/timeout) | I |
| 7.2 | History survives restart (local SQLite, versioned migrations) | I |
| 7.3 | Re-run from history opens a new tab; never mutates the original | E |

### F8 — EXPLAIN plan viewer

| AC | Requirement | Test |
|---|---|---|
| 8.1 | Default = `EXPLAIN (FORMAT JSON)`. `ANALYZE` requires explicit opt-in with an “this executes the statement” warning | E |
| 8.2 | Tree shows Node Type, Est. Rows, Total Cost; with `ANALYZE`: Actual Rows, Loops, Buffers | I |
| 8.3 | Actual/Estimated ratio highlighted when >10× or <0.1× (the differentiator) | U |
| 8.4 | Unknown JSON fields from newer PG preserved/ignored gracefully | I + fixtures |
| 8.5 | Golden snapshot tests against PG 15/16/17/18 fixtures + synthetic unknown-field fixture | I |

### F9 — Activity & stats (cuttable #4)

| AC | Requirement | Test |
|---|---|---|
| 9.1 | `pg_stat_statements` page: total/mean time, calls, rows; graceful if extension absent | I |
| 9.2 | Blocking tree from `pg_locks` + `pg_stat_activity.wait_event` | I |
| 9.3 | Both are read-only queries with the same timeout guards | I |

### F10 — Dual-shell parity (cuttable #1)

| AC | Requirement | Test |
|---|---|---|
| 10.1 | F1–F8 behave identically over `HttpTransport` and `TauriTransport` | C |
| 10.2 | Zero platform conditionals in feature components (lint rule) | U |
| 10.3 | Adapters contain no business logic (review checklist + dep-graph CI check) | U |

### F11 — Telemetry & ML

| AC | Requirement | Test |
|---|---|---|
| 11.1 | Export CSV/JSONL: query fingerprint, duration, row count, plan stats. Allowlist of fields — not regex sanitization | U |
| 11.2 | Never exports passwords, literal values, or result rows (asserted on a fixture with secrets in literals) | U |
| 11.3 | Fault-injection harness produces labeled ground truth: drop index → seq scan; lower `work_mem` → sort spill; `pg_sleep`; held row lock | I |
| 11.4 | `ml/` runs end-to-end via CLI + pytest, no notebook steps | I |
| 11.5 | Chronological split, grouped by fingerprint; report precision@k: MAD baseline vs Isolation Forest | I |
| 11.6 | MAD baseline ships even if IForest is cut | I |

### F12 — LLM assistant (cuttable #2)

| AC | Requirement | Test |
|---|---|---|
| 12.1 | No provider configured → full functionality, zero errors | I |
| 12.2 | Ollama default; remote providers require per-connection opt-in | E |
| 12.3 | “Show exact payload” preview before any send | E |
| 12.4 | Never sends row data by default; schema only | U |
| 12.5 | Catalog comments treated as untrusted input (prompt injection lives in `COMMENT ON`) | U |
| 12.6 | Output is a reviewable suggestion; never auto-executed | E |
| 12.7 | Bounded tokens, request timeout, cancellable | I |

---

## 7. Non-functional requirements (measurable, not adjectives)

| Metric | Target | How measured |
|---|---|---|
| Cold start → usable | <1 s | CLI/Playwright timing |
| Idle RSS | <150 MB | CI smoke benchmark |
| First 200-row page | <300 ms p95 | integration bench |
| Completion latency | <50 ms p95 | unit bench on cached catalog |
| Grid DOM nodes @1M rows | <500 | Playwright DOM assertion |
| Browser heap during scroll | bounded, no growth trend | Playwright + CDP |
| Query cancel → UI ack | <500 ms | integration |
| Failure-path coverage | ≥1 automated test per feature | CI gate |

---

## 8. Testing strategy

- `testcontainers-rs`: ephemeral PostgreSQL per suite, version matrix 15/16/17/18,
  seeded fixtures.
- Contract suite parameterized over both transports (proves F10.1).
- Golden snapshots for `EXPLAIN` JSON across versions + unknown-field fixture.
- `proptest` for the statement splitter and `Cell` codec; `cargo-fuzz` on the
  SQL parser (it parses untrusted input).
- Playwright for the five golden paths: connect → browse → execute → cancel →
  export.
- Frontend unit tests for signal stores; keep RxJS at the transport boundary
  only; zoneless change detection for grid performance.
- Chaos tests: kill PostgreSQL mid-cursor, exhaust the pool, revoke grants
  mid-session.

---

## 9. DevOps & release

| Area | Requirement |
|---|---|
| CI | GitHub Actions matrix (ubuntu/macos/windows); `cargo clippy -D warnings`, `cargo fmt --check`, `cargo deny`, `cargo audit`, `npm audit`, Angular bundle budgets |
| Observability | `tracing` JSON logs + request IDs + redaction layer; `/healthz`, `/metrics` (Prometheus) in web mode |
| API docs | OpenAPI served at `/api/docs`; generated TS types committed and drift-checked in CI |
| Supply chain | SBOM (CycloneDX), pinned toolchain via `rust-toolchain.toml`, lockfiles committed |
| Release | `tauri-action` artifacts; Linux + Windows first; macOS signing/notarization deferred |
| Docs | ADRs in `docs/decisions/`, `CONTRIBUTING.md`, threat model doc |
| License | `Apache-2.0 OR MIT`. Verify every dependency: AG Grid Community MIT (Infinite Row Model = Community; Server-Side = paid Enterprise), CodeMirror 6 MIT, pev2 MIT (attribution) |

ADR index: 0001 ports & adapters · 0002 web-first, Tauri second · 0003 three-layer
read-only enforcement · 0004 simple vs extended query protocol · 0005 `Cell`
codec & numeric-as-string · 0006 loopback auth model · 0007 contract-first
OpenAPI · 0008 grid library choice · 0009 session/connection affinity.

---

## 10. Step-by-step build plan

Budget ≈180 h. Each step has a Definition of Done and a cut line. Schedule
editor/grid UI work into short morning frontend sessions; schedule Rust core
work into longer weekend blocks.

### Step 0 — Freeze & skeleton (Week 1, ~10 h)

- Pin exact versions: Rust toolchain, SQLx, Angular major, AG Grid, Tauri. No
  mid-project major upgrades.
- Verify SQLx `raw_sql` behavior against the pinned version (ADR-0004).
- Crate skeleton with the inward dependency rule; CI green on empty tests.
- Docker Compose PostgreSQL 15–18 + seeded schema + a 1M-row table.
- **DoD:** `cargo test` + `ng build` + CI green across 3 OSes; ADR-0001
  committed.

### Step 1 — Contracts & error taxonomy (Week 2, ~10 h)

- `DomainError` enum + SQLSTATE mapping (§4.5).
- Port traits; `Cell` + `ColumnMeta`.
- `utoipa` → OpenAPI → generated TS types; `DbmsTransport` interface.
- Local SQLite state store + first migration.
- **DoD:** OpenAPI drift check in CI; ADR-0005, 0008 committed.

### Step 2 — Connect & secrets (Week 3, ~11 h)

- Connection profiles, Test Connection, SSL modes, keyring + fallback.
- Session bootstrap GUCs (§5.1); superuser/owner refusal.
- Web auth guard (§5.3) + the 401 test.
- **DoD:** F1.1–1.8 green. Security foundation — do not defer it.

### Step 3 — Catalog & explorer (Weeks 4–5, ~22 h)

- `pg_catalog` introspection + cache; tree UI; empty/permission states.
- Table preview (first 200 rows).
- **DoD:** F2.1–2.5 green; refresh preserves unsaved text (e2e).

### Step 4 — Editor (Week 6, ~11 h)

- CodeMirror 6 tabs, statement splitter with spans, execute-at-cursor/selection.
- Completion from cache; error-position squiggles; autosave.
- **DoD:** F3.1–3.5 green, including splitter fuzz/property tests.

### Step 5 — Bounded execution (Weeks 7–8, ~22 h) ⚠️ the hard core

- Cursor lifecycle, pinned connections, pool budget + reserved control slot.
- Credit-based flow control over WS; idle reaper; wall-clock budget.
- **DoD:** F4.1–4.8 green. If this slips, cut Step 8 and Step 10 — not the
  tests.

### Step 6 — Grid, cancel, history, export (Week 9, ~11 h)

- AG Grid Infinite Row Model; NULL fidelity; cell viewer; copy/CSV/JSON.
- Cancel via control connection + intent disambiguation; history persistence.
- **DoD:** F5, F6, F7 green. Checkpoint: is the dogfood gate reachable?

### Step 7 — EXPLAIN viewer (Weeks 10–11, ~22 h)

- JSON plan tree; `ANALYZE` opt-in; actual/estimated ratio highlighting.
- Golden fixtures PG 15–18.
- (cuttable) `pg_stat_statements` + blocking tree.
- **DoD:** F8 green; F9 if budget allows.

### Step 8 — Tauri shell (Weeks 12–13, ~22 h) — CUT LINE #1

- Thin commands over the same use cases; least-privilege capabilities.
- Run the existing contract suite against `TauriTransport`.
- **DoD:** F10 green with zero new business logic.

### Step 9 — Telemetry & ML (Week 14, ~11 h)

- Allowlist export; fault-injection harness; MAD baseline.
- (cuttable) Isolation Forest + precision@k comparison.
- **DoD:** F11.1–11.4, 11.6 green.

### Step 10 — LLM assistant (Week 15, ~11 h) — CUT LINE #2

- Ollama provider; payload preview; redaction; review gate.
- **DoD:** F12 green.

### Step 11 — Hardening & release (Week 16, ~11 h)

- Chaos tests, perf NFR verification, Linux + Windows packaging.
- README, threat model, ADR completeness, v1.0 tag.
- **DoD:** §7 targets met; dogfood gate true.

---

## 11. Risks & mitigations

| Risk | Likelihood | Mitigation |
|---|---|---|
| Cursor/affinity complexity blows the schedule | High | 4 dedicated weeks (Steps 5–6); Tauri + LLM are pre-committed cut lines |
| New job + classes reduce hours below 10/week | High | Cut list decided in advance; weekly 15-min re-plan |
| Framework major lands mid-project | Medium | Versions frozen in Step 0 |
| AG Grid Enterprise feature discovered late | Medium | Infinite Row Model verified in Step 0 |
| Linux keyring/WebKitGTK variability | Medium | Fallback in F1.6; Tauri is cuttable |
| Building a tool you don’t use | Medium | Dogfood gate at week 12; write mode exists (§5.2) |
| ML has no meaningful signal | High | Fault injection creates labels; MAD baseline always ships |

---

## 12. Definition of Done — v1.0

- All must-have ACs green with the tagged test type.
- Contract suite passes on every transport that shipped.
- §7 perf targets measured and recorded in `docs/benchmarks/`.
- Threat model doc + redaction tests + 401 test present.
- ADRs committed.
- CI matrix green; SBOM generated; license audit clean.
- Linux + Windows artifacts installable by a stranger following the README.
- Dogfood gate: used PgLens instead of `psql`/DBeaver for a full working week.
