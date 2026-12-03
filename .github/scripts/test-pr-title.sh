#!/usr/bin/env bash
# Tests check-pr-title.sh (US-226): the Conventional Commit pattern, and the label a "!" title needs.
set -uo pipefail

here=$(dirname "$0")
failed=0

# expect ok|fail TITLE [LABEL...]
expect() {
  local want=$1 title=$2
  shift 2
  if "$here/check-pr-title.sh" "$title" "$@" >/dev/null 2>&1; then got=ok; else got=fail; fi
  if [ "$got" != "$want" ]; then
    echo "FAIL: \"$title\" [$*]: wanted $want, got $got"
    failed=1
  fi
}

expect ok 'feat: add a table'
expect ok 'fix(deps): update patch updates'
expect ok 'chore(deps): update build and tooling majors'
expect fail 'update the table'
expect fail 'feature: add a table'
expect fail 'feat:'

expect fail 'feat(deps)!: update runtime majors'
expect fail 'feat!: remove the old API'
expect fail 'feat(deps)!: update runtime majors' bug documentation
expect ok 'feat(deps)!: update runtime majors' breaking
expect ok 'feat!: remove the old API' bug breaking
expect fail 'update the table' breaking

[ "$failed" = 0 ] && echo "pr title checks passed"
exit "$failed"
