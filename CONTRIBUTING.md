# Contributing

## Branches

`main` holds release commits. `develop` is the integration branch. Feature work
lives on short-lived branches made from `develop`:

```bash
git switch develop
git pull --ff-only
git switch -c feature/cursor-pagination
```

Use `feature/<name>`, `fix/<name>`, `chore/<name>`, or `docs/<name>`. Keep the
name lowercase and hyphenated.

## Workflow

1. Open or pick an issue with acceptance criteria.
2. Make the change in small commits. Use
   [Conventional Commits](https://www.conventionalcommits.org/):
   `feat(execution): stream result pages`, `fix(http): reject cross-origin
   upgrades`, `docs(adr): record query protocol choice`.
3. Run the local checks (below).
4. Open a PR against `develop` and fill in the template.
5. Wait for CI. PRs are squash-merged and the branch is deleted.
6. For a release, open `develop` -> `main`, merge, then tag:

   ```bash
   git switch main
   git pull --ff-only
   git tag -a v0.1.0 -m "v0.1.0"
   git push origin v0.1.0
   ```

## Local checks

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
(cd web && npm run build && npm test -- --watch=false)
docker compose -f docker/compose.yml config -q
./scripts/smoke.sh
```

## Before opening a PR

- The change has tests, including at least one failure case (timeout, bad
  input, lost connection, oversized result, or permission denied).
- `cargo fmt`, `cargo clippy -D warnings`, and the test suite pass.
- Logs and error messages do not contain secrets, connection URLs, or literal
  query values.
- User-facing changes are documented.
- Architecture changes have an ADR in `docs/decisions/`.

## Code notes

- Rust uses `rustfmt` defaults. Avoid `#[allow(...)]` unless there is a comment
  explaining why.
- TypeScript stays in strict mode. Use signals for component state and keep
  RxJS at the transport boundary.
- Use `thiserror` in library crates and `anyhow` only in `app-cli`.
- Do not mix formatting changes with behaviour changes in one commit.

## Setup

See the [README quickstart](README.md#run-it). The lab database is disposable.
Do not point the app at a production database while developing.

## Security

Do not open a public issue for a vulnerability. See [SECURITY.md](SECURITY.md).
