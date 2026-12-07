#!/usr/bin/env bash
set -euo pipefail

# The deployment owner supplies the target URL and credentials for a private service.
: "${DEVELOPMENT_URL:?Configure DEVELOPMENT_URL for the development environment}"
page=$(mktemp)
trap 'rm -f "$page"' EXIT
authorization=()
if [[ -n "${DEVELOPMENT_ID_TOKEN:-}" ]]; then
  authorization=(-H "Authorization: Bearer $DEVELOPMENT_ID_TOKEN")
fi
curl -fsS "${authorization[@]}" "${DEVELOPMENT_URL%/}/" -o "$page"
grep -F '<title>Greetings</title>' "$page" >/dev/null
curl -fsS "${authorization[@]}" "${DEVELOPMENT_URL%/}/static/app.css" >/dev/null
echo "PASS: the development service serves the greeting page and stylesheet"
