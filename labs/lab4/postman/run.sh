#!/usr/bin/env bash
# Serves the static build and runs the Postman collection with Newman.
#
# Usage:
#   PORT=8125 labs/lab4/postman/run.sh
#
# The report is written to labs/lab4/evidence/postman-report.json.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
PORT="${PORT:-8125}"
DIST="$ROOT/caelus/dist"
COLLECTION="$ROOT/labs/lab4/postman/Aqueduct.postman_collection.json"
ENVIRONMENT="$ROOT/labs/lab4/postman/local.postman_environment.json"
REPORT="$ROOT/labs/lab4/evidence/postman-report.json"

if [[ ! -f "$DIST/index.html" ]]; then
  echo "error: $DIST/index.html is missing; run 'trunk build --release' in caelus" >&2
  exit 2
fi
if ! command -v newman >/dev/null 2>&1; then
  echo "error: newman is not installed (npm install -g newman)" >&2
  exit 2
fi

python3 -m http.server "$PORT" --directory "$DIST" >/tmp/opencode/aqueduct-postman-http.log 2>&1 &
SERVER_PID=$!
trap 'kill "$SERVER_PID" 2>/dev/null || true' EXIT

for _ in $(seq 1 50); do
  if curl -fsS "http://127.0.0.1:$PORT/" >/dev/null 2>&1; then
    break
  fi
  sleep 0.1
done

newman run "$COLLECTION" \
  -e "$ENVIRONMENT" \
  --env-var "baseUrl=http://127.0.0.1:$PORT" \
  --reporters cli,json \
  --reporter-json-export "$REPORT"
