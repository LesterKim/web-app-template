#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
operation=${1:?expected check or publish}
metric=${2:?expected coverage or mutation}
report=${3:?expected measurement path}
case "$metric" in coverage|mutation) ;; *) exit 2 ;; esac
history=refs/heads/quality-baselines
revision=HEAD
if git ls-remote --exit-code --heads origin "$history" >/dev/null; then
  git fetch --quiet origin "$history"
  revision=$(git rev-parse FETCH_HEAD)
else
  result=$?
  if [[ $result != 2 ]]; then exit "$result"; fi
fi

temporary=$(mktemp -d)
tree="$temporary/history"
git worktree add --quiet --detach "$tree" "$revision"
cleanup() {
  git worktree remove --force "$tree"
  rmdir "$temporary"
}
trap cleanup EXIT
case "$operation" in
  check)
    python3 scripts/check-metrics.py "$metric" "$report" --baseline-directory "$tree/quality"
    ;;
  publish)
    python3 scripts/check-metrics.py "$metric" "$report" --baseline-directory "$tree/quality" --record
    git -C "$tree" add "quality/$metric.json"
    if ! git -C "$tree" diff --cached --quiet; then
      git -C "$tree" -c user.name='github-actions[bot]' -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
        commit -m "Record $metric from $(git rev-parse --short HEAD)"
      git -C "$tree" push origin "HEAD:$history"
    fi
    ;;
  *) exit 2 ;;
esac
