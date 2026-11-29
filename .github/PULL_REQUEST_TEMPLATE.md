## Summary

<!-- What does this PR change, and why? Link the issue/slice. -->

Closes #

## PRD slice

<!-- e.g. Step 0 — skeleton, F4.1 bounded execution, ADR-0004 spike -->

## Test plan

<!-- Commands run and their result. Include the failure-path test you added. -->

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `(cd web && npm run build && npm test -- --watch=false)`
- [ ] `docker compose -f docker/compose.yml config -q`
- [ ] Failure path covered by an automated test

## Safety review

- [ ] No secrets, connection strings, or literal query values are logged
- [ ] No new unbounded buffer, fetch, cursor, or transport frame
- [ ] Adapters remain thin; no business logic added to Axum/Tauri handlers
- [ ] Unknown OIDs still degrade per-cell; `int8`/`numeric` never pass through `f64`

## Screenshots / recordings

<!-- UI changes only. Delete if not applicable. -->

## Checklist

- [ ] PR targets `develop` (not `main`)
- [ ] Commits follow Conventional Commits
- [ ] Docs updated (`README`, `docs/`, ADR) when behaviour or architecture changed
- [ ] Breaking changes called out in the summary
