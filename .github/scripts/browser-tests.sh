#!/usr/bin/env bash
# Runs one shard of the browser tests (US-202, US-203) of one engine in Playwright's pinned container (playwright-image.sh),
# against the server on this host (BEELOT_URL, default http://localhost:8080). The image carries Chromium, WebKit and Firefox
# with the system libraries they need, so the job downloads and installs no browser: the install on the runner's mirror is
# what made the job exceed its limit. The shard's blob report goes to web/blob-report, which browser-report merges.
#
#   .github/scripts/browser-tests.sh chromium 1 6
#
# Needs Docker and the frontend's packages (npm ci in crates/beelot-server/web).
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "usage: $0 <chromium|webkit|firefox> <shard> <of>" >&2
  exit 2
fi
engine=$1
shard=$2
of=$3
case $engine in
  chromium | webkit | firefox) ;;
  *)
    echo "unknown engine: $engine" >&2
    exit 2
    ;;
esac

root=$(cd "$(dirname "$0")/../.." && pwd)
web=crates/beelot-server/web
image=$("$root/.github/scripts/playwright-image.sh")

# The container runs as root (Chromium's sandbox needs it) and hands what it wrote back to the caller.
docker run --rm --init --ipc=host --network host \
  -v "$root":/work -w "/work/$web" \
  -e BEELOT_ENGINE="$engine" -e BEELOT_URL -e CI=true \
  -e SHARD="$shard/$of" \
  -e PLAYWRIGHT_BLOB_OUTPUT_NAME="blob-$engine-$shard.zip" \
  -e OWNER="$(id -u):$(id -g)" \
  "$image" \
  bash -c 'npx playwright test --shard="$SHARD"; status=$?; chown -R "$OWNER" blob-report test-results 2> /dev/null || true; exit $status'
