# ADR-0004: Simple vs extended query protocol

## Status

Proposed. Verify against the pinned SQLx version before starting the connection
slice.

## Context

SQLx's typed `query()` path uses the extended protocol and decodes each column
through a Rust type. That creates a large codec matrix: `int8`, `numeric`,
domains, composites, ranges, arrays, `bytea`, `jsonb`, and extension types all
need handling. A strict decode fails the whole result set when one OID is
unknown.

The simple query protocol returns text values. Decoding becomes "string or
NULL", multiple statements per call work, and unknown OIDs are harmless. The
cost is that bind parameters are unavailable.

## Decision

Pending a spike. If SQLx's raw/simple path behaves as expected:

- Use the simple protocol for user-entered read-only queries and catalog
  introspection.
- Build `Cell` values from text with explicit handling: `int8` and `numeric`
  stay strings, booleans become `Bool`, JSON parses into `serde_json::Value`,
  and `bytea` becomes a bounded hex prefix plus length.
- Keep the extended protocol for internal parameterized queries such as
  cancellation and metadata lookups.

## Consequences

- Smaller decode surface and graceful handling of unknown types.
- User SQL still needs a single-statement check for editor behaviour.
  PostgreSQL grants and `READ ONLY` transactions remain the access control.
- Internal queries use bind parameters. No string interpolation.
