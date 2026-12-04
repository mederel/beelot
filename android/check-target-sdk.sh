#!/usr/bin/env bash
# Checks that a built APK targets the API level Google Play requires of new releases:
# ./android/check-target-sdk.sh [apk, default the debug build]. Needs the Android SDK's build tools (ANDROID_HOME).
# Google Play refuses a bundle below this level; raise it when Play raises its requirement.
set -euo pipefail
required=36
here=$(cd "$(dirname "$0")" && pwd)
apk=${1:-$here/app/build/outputs/apk/debug/app-debug.apk}
aapt2=${AAPT2:-$(ls -d "$ANDROID_HOME"/build-tools/*/ | sort -V | tail -n 1)aapt2}
target=$("$aapt2" dump badging "$apk" | sed -n "s/^targetSdkVersion:'\([0-9]*\)'.*/\1/p")
if [ -z "$target" ]; then
  echo "No targetSdkVersion in $apk" >&2
  exit 1
fi
if [ "$target" -lt "$required" ]; then
  echo "$apk targets API level $target; Google Play requires $required or later" >&2
  exit 1
fi
echo "$apk targets API level $target (Google Play requires $required or later)"
