#!/usr/bin/env bash
# Prints the image of Playwright's pinned container: the exact version of @playwright/test in web/package.json, so that the
# browsers and their system libraries are the ones the tests were written for. Used by screenshots.sh and browser-tests.sh.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
web=crates/beelot-server/web
version=$(node -p "require('$root/$web/package.json').devDependencies['@playwright/test']")
if ! [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "@playwright/test is '$version' in $web/package.json: pin an exact version, the container image is taken from it" >&2
  exit 1
fi
echo "mcr.microsoft.com/playwright:v$version-noble"
