#!/usr/bin/env bash
#
# Applies production-style branch protection to `main` and `develop`.
# Run once after the first push, and again whenever required checks change.
#
# Requirements: gh authenticated as a repository admin.
set -euo pipefail

REPO="${1:-$(gh repo view --json nameWithOwner --jq .nameWithOwner)}"

protect() {
  local branch="$1"
  echo "protecting ${REPO}:${branch} ..."

  gh api \
    --method PUT \
    -H "Accept: application/vnd.github+json" \
    "repos/${REPO}/branches/${branch}/protection" \
    --input - <<'JSON'
{
  "required_status_checks": {
    "strict": true,
    "contexts": ["rust", "web", "docker"]
  },
  "enforce_admins": true,
  "required_pull_request_reviews": {
    "dismiss_stale_reviews": true,
    "require_code_owner_reviews": false,
    "required_approving_review_count": 0
  },
  "restrictions": null,
  "required_linear_history": true,
  "allow_force_pushes": false,
  "allow_deletions": false,
  "required_conversation_resolution": true,
  "lock_branch": false,
  "allow_fork_syncing": false
}
JSON
}

protect main
protect develop

echo "done. required checks: rust, web, docker"
