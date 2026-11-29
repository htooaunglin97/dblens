# Pinned versions

Versions are pinned so a framework upgrade does not land in the middle of a
slice. Update this file in the same PR that changes a pin.

| Component | Version | Where |
|---|---|---|
| Rust | 1.99.1 | `rust-toolchain.toml` (edition 2024) |
| Cargo | 1.99.1 | ships with the toolchain |
| Node.js | 24.19.0 | CI uses Node 24 |
| npm | 11.17.0 | `packageManager` in `web/package.json` |
| Angular | 22.3.0 | strict, standalone, signals |
| TypeScript | 6.0.2 | `~6.0.2` |
| Vitest | 5.1.2 | Angular unit-test builder |
| Axum | 0.8.9 | `axum = "0.8"` |
| Tokio | 1.54.1 | macros, rt-multi-thread, net, signal |
| Serde | 1.0.229 | |
| thiserror | 2.0.21 | |
| uuid | 1.29.3 | v4 |
| subtle | 2.6.1 | constant-time token compare |
| tower | 0.5.3 | test only |
| Docker | 29.8.2 | local lab |
| Docker Compose | 5.5.0 | local lab |
| PostgreSQL | 18-alpine | `docker/compose.yml` |
| SQLx | not added | next connection slice |
| AG Grid | not added | Community edition, Infinite Row Model |
| Tauri | not added | desktop slice |
| Python | not initialized | `ml/` workspace, later |

## Upgrade rules

Patch updates can arrive through Dependabot PRs against `develop`, as long as
CI passes. Minor and major upgrades need their own PR and a note in the ADRs
when behaviour changes.
