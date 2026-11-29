# ADR-0004: Simple vs extended query protocol

## Status

Proposed — must be verified against the pinned SQLx version before Step 2.

## Context

SQLx's typed `query()` path uses the extended protocol and decodes every column
through a Rust type. That produces a large type-codec matrix: `int8`, `numeric`,
domains, composites, ranges, arrays, `bytea`, `jsonb`, and extension types each
need handling. An unknown OID can fail the whole result set if decoding is
strict.

The simple query protocol returns values in PostgreSQL text format. This
collapses decoding to "string or NULL", supports multiple statements per call,
and makes unknown OIDs harmless. The cost is that bind parameters are not
available (values must be safely quoted, or parameterization must use the
extended protocol for specific paths).

## Decision

Pending a spike. If SQLx's raw/simple path behaves as expected with the pinned
version:

- Use the simple protocol for user-entered read-only queries and catalog
  introspection.
- Encode `Cell` from text values with explicit type-aware parsing:
  `int8`/`numeric` remain strings, booleans become `Bool`, `json/jsonb` parse
  into `serde_json::Value`, `bytea` becomes a bounded hex prefix + length.
- Keep the extended protocol available for internal parameterized queries
  (cancel, metadata lookups) where binding is required.

## Consequences

- Smaller decode surface and graceful unknown-OID behaviour.
- Must enforce that user SQL is a single read-only statement at the application
  level for UX, while PostgreSQL grants and `READ ONLY` transactions remain the
  actual security boundary.
- Must avoid string interpolation for any internal query; all internal
  parameterized queries stay on the extended protocol.
