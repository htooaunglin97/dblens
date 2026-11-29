#!/usr/bin/env bash
#
# Self-contained smoke test for the HTTP shell.
#
# Starts the server on a throwaway port with a known token, then verifies:
#   1. /healthz is public
#   2. /api/v1/probe rejects a missing token with 401
#   3. /api/v1/probe rejects a wrong token with 401
#   4. /api/v1/probe accepts the valid token and returns a JSON probe result
#
# Usage:
#   ./scripts/smoke.sh
#   PGLENS_BIN=target/release/pglens ./scripts/smoke.sh
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

PORT="${PGLENS_SMOKE_PORT:-7879}"
TOKEN="smoke-token-$$"
BASE="http://127.0.0.1:${PORT}"
LOG_FILE="$(mktemp "${TMPDIR:-/tmp}/pglens-smoke.XXXXXX.log")"

if [[ -n "${PGLENS_BIN:-}" && -x "${PGLENS_BIN}" ]]; then
  BIN="$PGLENS_BIN"
else
  cargo build --quiet -p pglens-cli
  BIN="target/debug/pglens"
fi

PGLENS_PORT="$PORT" PGLENS_TOKEN="$TOKEN" "$BIN" >"$LOG_FILE" 2>&1 &
SERVER_PID=$!

cleanup() {
  kill "$SERVER_PID" 2>/dev/null || true
  wait "$SERVER_PID" 2>/dev/null || true
  rm -f "$LOG_FILE"
}
trap cleanup EXIT

echo "waiting for ${BASE}/healthz ..."
ready=0
for _ in $(seq 1 80); do
  if curl -fsS "${BASE}/healthz" >/dev/null 2>&1; then
    ready=1
    break
  fi
  if ! kill -0 "$SERVER_PID" 2>/dev/null; then
    echo "server exited early:" >&2
    cat "$LOG_FILE" >&2
    exit 1
  fi
  sleep 0.25
done

if [[ "$ready" -ne 1 ]]; then
  echo "server did not become healthy:" >&2
  cat "$LOG_FILE" >&2
  exit 1
fi

fail() {
  echo "FAIL: $*" >&2
  echo "--- server log ---" >&2
  cat "$LOG_FILE" >&2
  exit 1
}

health_status="$(curl -s -o /dev/null -w '%{http_code}' "${BASE}/healthz")"
[[ "$health_status" == "200" ]] || fail "healthz returned ${health_status}"

no_token_status="$(curl -s -o /dev/null -w '%{http_code}' "${BASE}/api/v1/probe")"
[[ "$no_token_status" == "401" ]] || fail "probe without token returned ${no_token_status}"

wrong_token_status="$(
  curl -s -o /dev/null -w '%{http_code}' \
    -H "Authorization: Bearer wrong-token" \
    "${BASE}/api/v1/probe"
)"
[[ "$wrong_token_status" == "401" ]] || fail "probe with wrong token returned ${wrong_token_status}"

body="$(
  curl -fsS \
    -H "Authorization: Bearer ${TOKEN}" \
    "${BASE}/api/v1/probe"
)"
[[ "$body" == *'"app_version"'* ]] || fail "probe body missing app_version: ${body}"
[[ "$body" == *'"server_version"'* ]] || fail "probe body missing server_version: ${body}"

echo "PASS: healthz=200, unauthorized=401, authorized=200"
echo "probe response: ${body}"
