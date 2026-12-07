#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

# Give each run its own database volume, browser profile and ephemeral host port.
temporary=$(mktemp -d)
export COMPOSE_PROJECT_NAME
COMPOSE_PROJECT_NAME="greeting-acceptance-$(date +%s)-$$"
export WEB_PORT=0
compose=(docker compose -f infra/docker-compose.yml)
cleanup() {
  result=$?
  if [[ $result != 0 ]]; then "${compose[@]}" logs --no-color >&2; fi
  "${compose[@]}" down -v
  rm -rf "$temporary"
}
trap cleanup EXIT

"${compose[@]}" up --no-build -d
address=$("${compose[@]}" port web 3000)
url="http://$address"
curl --silent --show-error --fail --retry-connrefused --retry 20 --retry-delay 1 \
  "$url/" -o "$temporary/page"
grep -F 'No greetings yet.' "$temporary/page" >/dev/null
echo "PASS: an empty PostgreSQL database renders the empty greeting list"

"${compose[@]}" exec -T db psql -U app -d app -v ON_ERROR_STOP=1 -c \
  "INSERT INTO greetings (id, message) VALUES (1, 'Hello from the acceptance fixture')"
curl -fsS "$url/" -o "$temporary/page"
grep -F 'Hello from the acceptance fixture' "$temporary/page" >/dev/null
for asset in app.css app.js alpine.min.js htmx.min.js; do
  grep -F "/static/$asset" "$temporary/page" >/dev/null
  curl -fsS "$url/static/$asset" -o "$temporary/asset"
  test -s "$temporary/asset"
done
echo "PASS: the page renders the stored greeting and serves every referenced asset"

chrome=${CHROME_BIN:-google-chrome}
if [[ "$(uname -s)" == Darwin && -z "${CHROME_BIN:-}" ]]; then
  chrome="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
fi
"$chrome" --headless --disable-gpu --disable-background-networking --no-first-run \
  --user-data-dir="$temporary/browser" --dump-dom "$url/" >"$temporary/dom"
grep -F 'Hello from the acceptance fixture' "$temporary/dom" >/dev/null
echo "PASS: Chrome displays the stored greeting"

# Make only this disposable database's greeting table unavailable.
"${compose[@]}" exec -T db psql -U app -d app -v ON_ERROR_STOP=1 -c \
  "ALTER TABLE greetings RENAME TO unavailable_greetings"
status=$(curl -sS --max-time 10 -w '%{http_code}' -o "$temporary/failure" "$url/")
[[ "$status" == 500 && "$(cat "$temporary/failure")" == "use case error" ]]
echo "PASS: unavailable storage returns the public failure response"

# The SDK exports on a timer. Wait for this run's span before checking its evidence.
for _ in {1..30}; do
  "${compose[@]}" logs --no-color collector >"$temporary/traces"
  if grep -Fq 'greetings.unavailable' "$temporary/traces"; then break; fi
  sleep 1
done
grep -F 'list_greetings' "$temporary/traces" >/dev/null
grep -F 'greetings.listed' "$temporary/traces" >/dev/null
grep -F 'greetings.unavailable' "$temporary/traces" >/dev/null
if grep -Fq 'Hello from the acceptance fixture' "$temporary/traces"; then
  echo "FAIL: the trace included greeting content" >&2
  exit 1
fi
echo "PASS: the Collector received success and failure events without greeting content"
