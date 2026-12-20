#!/usr/bin/env bash
# Checks a compatibility artifact (US-268): the server and the frontend packed by pack-compatibility.sh, started together
# against a fresh database, answer as the rollback of the next UI release must.
#
# Usage: test-compatibility-artifact.sh ARTIFACT_DIR phase0
#
# The database is a MariaDB on 127.0.0.1:$BEELOT_TEST_MARIADB_PORT (root, no password), as for the server's tests;
# without that variable one is started with Docker and removed afterwards.
set -euo pipefail

if [ "$#" -ne 2 ] || [ "$2" != phase0 ]; then
  echo "usage: $0 ARTIFACT_DIR phase0" >&2
  exit 2
fi
artifact_dir=$1
mode=$2
root=$(cd "$(dirname "$0")/../.." && pwd)
port=${BEELOT_TEST_SERVER_PORT:-18473}
db_name=compat_$$
db_container=
server=
work=$(mktemp -d)

fail() {
  echo "compatibility artifact: $*" >&2
  [ -f "$work/server.log" ] && tail -n 30 "$work/server.log" >&2
  exit 1
}
sql() {
  docker run --rm --network host mariadb:13.1 mariadb -h127.0.0.1 -P"$db_port" -uroot -e "$1"
}
cleanup() {
  [ -n "$server" ] && kill "$server" 2> /dev/null && wait "$server" 2> /dev/null
  if [ -n "$db_container" ]; then
    docker rm -fv "$db_container" > /dev/null 2>&1
  elif [ -n "${db_port:-}" ]; then
    sql "DROP DATABASE IF EXISTS $db_name" > /dev/null 2>&1
  fi
  rm -rf "$work"
}
trap cleanup EXIT

archives=("$artifact_dir"/beelot-compat-"$mode"-*.tar.gz)
[ "${#archives[@]}" -eq 1 ] && [ -f "${archives[0]}" ] || fail "no single $mode archive in $artifact_dir"
mkdir "$work/pair"
tar -xzf "${archives[0]}" -C "$work/pair"
pair=$work/pair
record=$pair/compatibility.json
cmp -s "$record" "$artifact_dir/compatibility.json" || fail "compatibility.json differs inside and outside the archive"
[ -x "$pair/beelot-server" ] || fail "no server"
[ -f "$pair/static/index.html" ] || fail "no frontend"

max_migration=$(find "$root/crates/beelot-server/migrations" -name '*.sql' -printf '%f\n' | sort | tail -n 1)
max_migration=$((10#${max_migration%%_*}))
hash=$(cd "$pair/static" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum | sha256sum | cut -d ' ' -f 1)
jq -e --argjson max "$max_migration" --arg hash "$hash" \
  '.schema == 1 and (.gitSha | test("^[0-9a-f]{40}$")) and .maxMigration == $max and .ui == "legacy"
    and .staticSha256 == $hash' "$record" > /dev/null || fail "wrong record: $(cat "$record")"

if [ -n "${BEELOT_TEST_MARIADB_PORT:-}" ]; then
  db_port=$BEELOT_TEST_MARIADB_PORT
else
  db_container=beelot-compat-$$
  docker run -d --name "$db_container" --tmpfs /var/lib/mysql -p 127.0.0.1::3306 \
    -e MARIADB_ALLOW_EMPTY_ROOT_PASSWORD=1 mariadb:13.1 > /dev/null
  db_port=$(docker port "$db_container" 3306 | head -n 1)
  db_port=${db_port##*:}
  for _ in $(seq 1 60); do
    docker exec "$db_container" healthcheck.sh --connect --innodb_initialized > /dev/null 2>&1 && break
    sleep 2
  done
fi
sql "CREATE DATABASE $db_name" || fail "could not create a database on port $db_port"

env BEELOT_BIND="127.0.0.1:$port" BEELOT_STATIC_DIR="$pair/static" BEELOT_PUBLIC_URL="http://localhost:$port" \
  BEELOT_DATABASE_URL="mysql://127.0.0.1:$db_port/$db_name" BEELOT_DATABASE_USERNAME=root BEELOT_DATABASE_PASSWORD= \
  BEELOT_PRIVACY_CONTROLLER="Test controller" BEELOT_PRIVACY_CONTACT=privacy@example.invalid \
  BEELOT_HOSTING_PROVIDER="Test host" BEELOT_HOSTING_DPA="Test DPA" BEELOT_BACKUP_RETENTION_DAYS=14 \
  BEELOT_IP_TOKEN_SECRET=test-secret-0123456789 "$pair/beelot-server" > "$work/server.log" 2>&1 &
server=$!
ready=false
for _ in $(seq 1 60); do
  kill -0 "$server" 2> /dev/null || fail "the server stopped"
  if curl -fsS "http://127.0.0.1:$port/api/health" > /dev/null 2>&1; then
    ready=true
    break
  fi
  sleep 1
done
$ready || fail "/api/health did not answer"

# Status, Location and Cache-Control of a page asked as a browser asks for it.
answer() {
  curl -sS -o "$work/body" -H 'Accept: text/html' -w '%{http_code} %header{location} %header{cache-control}' \
    "http://127.0.0.1:$port$1"
}
got=$(answer /games)
[ "$got" = "302 /play/bot no-store" ] || fail "/games answered: $got"
got=$(answer /play/bot)
[ "${got%% *}" = 200 ] || fail "/play/bot answered: $got"
cmp -s "$work/body" "$pair/static/index.html" || fail "/play/bot is not the packed page"
echo "compatibility artifact ($mode): ok" >&2
