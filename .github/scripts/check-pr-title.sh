#!/usr/bin/env bash
# Checks a pull request's title (US-226). Pull requests are squash-merged, so the title becomes the commit on main and
# decides the release version (see next-version.sh).
#
# The title is a Conventional Commit. A "!" before the colon releases a major version, so it needs the label `breaking`,
# which a person sets: a stray "!" cannot release a major.
#
# Usage: check-pr-title.sh TITLE [LABEL...]
set -euo pipefail

title=${1:?usage: check-pr-title.sh TITLE [LABEL...]}
shift
labels=("$@")

pattern='^(feat|fix|docs|ci|chore|refactor|test|perf|build|style|revert)(\([^)]+\))?(!)?: .+'
if ! grep -qE "$pattern" <<<"$title"; then
  echo "::error title=PR title::\"$title\" is not a Conventional Commit: type(scope)?: summary, with type one of feat, fix, docs, ci, chore, refactor, test, perf, build, style, revert."
  exit 1
fi

if grep -qE '^[a-z]+(\([^)]*\))?!:' <<<"$title"; then
  for label in "${labels[@]}"; do
    [ "$label" = breaking ] && exit 0
  done
  echo "::error title=PR title::\"$title\" has a \"!\", which releases a major version, but the pull request has no \"breaking\" label. A major is a break for the people who run or play Beelot (see pages/docs/release.html): a person sets the label, or the title loses its \"!\"."
  exit 1
fi
