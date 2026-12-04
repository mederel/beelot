#!/usr/bin/env bash
# Checks that a release bundle carries R8's mapping file, which Google Play reads to deobfuscate crashes and ANRs; without
# it Play warns that the bundle has no deobfuscation file: ./android/check-bundle.sh [aab, default the release build].
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
aab=${1:-$here/app/build/outputs/bundle/release/app-release.aab}
mapping=BUNDLE-METADATA/com.android.tools.build.obfuscation/proguard.map
if ! unzip -Z1 "$aab" | grep -qx "$mapping"; then
  echo "$aab has no deobfuscation file ($mapping): is R8 (isMinifyEnabled) on for the release build?" >&2
  exit 1
fi
echo "$aab carries its deobfuscation file ($mapping)"
