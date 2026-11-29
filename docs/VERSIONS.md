# Pinned versions

Step 0 freezes toolchain and framework majors so the project does not drift
mid-slice. Update this file in the same PR that changes a pin.

| Component | Pinned | Notes |
|---|---|---|
| Rust | `1.99.1` | `rust-toolchain.toml`; edition 2024 |
| Cargo | `1.99.1` | ships with the pinned toolchain |
| Node.js | `24.19.0` | CI uses Node 24 |
| npm | `11.17.0` | `packageManager` in `web/package.json` |
| Angular | `22.3.0` | strict mode, standalone APIs, signals |
| TypeScript | `6.0.2` | `~6.0.2` |
| Vitest | `5.1.2` | Angular unit-test builder, jsdom |
| Axum | `0.8.9` | resolved from `axum = "0.8"` |
| Tokio | `1.54.1` | `macros`, `rt-multi-thread`, `net`, `signal` |
| Serde | `1.0.229` | |
| thiserror | `2.0.21` | |
| uuid | `1.29.3` | `v4` |
| subtle | `2.6.1` | constant-time token comparison |
| tower | `0.5.3` | test-only (`util`) |
| Docker | `29.8.2` | local lab only |
| Docker Compose | `5.5.0` | local lab only |
| PostgreSQL (lab) | `18-alpine` | `docker/compose.yml` |
| SQLx | not yet added | lands with the real connection slice |
| AG Grid | not yet added | choose Community + Infinite Row Model |
| Tauri | not yet added | desktop shell is a later, cuttable slice |
| Python (`ml/`) | not yet initialized | Python 3.12+ planned |

## Update policy

- Patch updates: Dependabot PR against `develop`, CI must pass.
- Minor/major upgrades: dedicated PR with an ADR note when behaviour changes.
- Never upgrade a major framework in the middle of a feature slice.
