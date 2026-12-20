#!/usr/bin/env bash
# Builds a compatibility artifact (US-268): the server and the frontend it was checked with, to be kept and restored as
# one pair when the next UI release is rolled back.
#
# Usage: pack-compatibility.sh phase0
#
# Prints, alone on stdout, the absolute path of a new directory holding beelot-compat-phase0-<version>.tar.gz and
# compatibility.json.
set -euo pipefail

if [ "$#" -ne 1 ] || [ "$1" != phase0 ]; then
  echo "usage: $0 phase0" >&2
  exit 2
fi
mode=$1
cd "$(dirname "$0")/../.."
version=$(git describe --tags --always)
export BEELOT_VERSION=${BEELOT_VERSION:-${version#v}}

{
  (cd crates/beelot-server/web && npm ci && npm run build)
  cargo build --locked --release -p beelot-server
} >&2

target=$(cargo metadata --format-version 1 --no-deps | jq -r .target_directory)
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
chmod 755 "$stage"
cp "$target/release/beelot-server" "$stage/beelot-server"
cp -r crates/beelot-server/static "$stage/static"

max_migration=$(find crates/beelot-server/migrations -name '*.sql' -printf '%f\n' | sort | tail -n 1)
hash=$(cd "$stage/static" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum | sha256sum | cut -d ' ' -f 1)
jq -n --arg sha "$(git rev-parse HEAD)" --argjson max "$((10#${max_migration%%_*}))" --arg hash "$hash" \
  '{schema: 1, gitSha: $sha, maxMigration: $max, ui: "legacy", staticSha256: $hash}' > "$stage/compatibility.json"

out=$(mktemp -d)
tar --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner -C "$stage" -cf - . |
  gzip -n > "$out/beelot-compat-$mode-$version.tar.gz"
cp "$stage/compatibility.json" "$out/"
echo "$out"
