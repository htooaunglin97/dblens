# Contributing to PgLens

Thanks for taking the time to contribute. This project follows a
production-style flow: `main` is always releasable, `develop` is the
integration branch, and every change arrives through a reviewed pull request.

## Branching model

| Branch | Purpose | Rules |
|---|---|---|
| `main` | Releases only | Protected. Updated only by release PRs from `develop` (or hotfixes). Tagged `vX.Y.Z`. |
| `develop` | Integration | Protected. Feature PRs target this branch. |
| `feature/<slice>` | New capability | Branch from `develop`; squash-merge back via PR. |
| `fix/<issue>` | Bug fix | Branch from `develop`; reference the issue. |
| `chore/<topic>` | Tooling / deps / CI | Branch from `develop`. |
| `docs/<topic>` | Documentation only | Branch from `develop`. |

Branch names are lowercase and hyphenated: `feature/cursor-pagination`,
`fix/keyring-fallback`, `chore/pin-toolchain`.

## Workflow

1. Pick or open an issue describing the slice and its acceptance criteria.
2. Sync and branch:

   ```bash
   git switch develop
   git pull --ff-only
   git switch -c feature/<slice>
   ```

3. Implement in small commits using [Conventional Commits](https://www.conventionalcommits.org/):

   ```text
   feat(execution): stream result pages with a server-side cursor
   fix(http): reject cross-origin websocket upgrades
   docs(adr): record simple vs extended query protocol
   ```

4. Run the full local gate:

   ```bash
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   (cd web && npm run build && npm test -- --watch=false)
   docker compose -f docker/compose.yml config -q
   ```

5. Push and open a PR **against `develop`**. Fill in the PR template,
   including the failure-path test you added.
6. CI must be green. The PR is squash-merged; the feature branch is deleted.
7. Release: open a PR `develop` → `main` titled
   `chore(release): vX.Y.Z`, merge it, then tag:

   ```bash
   git switch main && git pull --ff-only
   git tag -a v0.1.0 -m "v0.1.0"
   git push origin v0.1.0
   ```

   The `release.yml` workflow builds binaries and publishes the GitHub Release.

## Definition of Done

A change is done only when:

- [ ] Acceptance criteria are covered by an automated test.
- [ ] At least one **failure path** is tested (timeout, malformed input,
      connection loss, oversized result, or permission denial).
- [ ] `fmt`, `clippy -D warnings`, and the full test suite pass locally.
- [ ] No secrets, raw connection strings, or literal query values are logged.
- [ ] User-facing behaviour is documented (README or `docs/`).
- [ ] Architecture decisions are captured in `docs/decisions/` when relevant.

## Code style

- Rust: `rustfmt` defaults, no `#[allow(...)]` without a comment explaining why.
- TypeScript: strict mode, Angular signals for component state, RxJS only at
  the transport boundary.
- Errors: `thiserror` in libraries, `anyhow` only in the composition root.
- Commits: one logical change per commit; do not mix formatting with behaviour.

## Development setup

See the [README quickstart](README.md#quickstart). The lab database is
ephemeral and disposable; never point the app at a production database while
developing.

## Reporting security issues

Do **not** open a public issue. See [SECURITY.md](SECURITY.md).
