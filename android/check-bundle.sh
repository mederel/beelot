#!/usr/bin/env bash
# Checks that a release bundle carries R8's mapping file, which Google Play reads to deobfuscate crashes and ANRs; without
# it Play warns that the bundle has no deobfuscation file: ./android/check-bundle.sh [aab, default the release build].
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
aab=${1:-$here/app/build/outputs/bundle/release/app-release.aab}
mapping=BUNDLE-METADATA/com.android.tools.build.obfuscation/proguard.map
# The listing is read whole first: grep -q ending the pipe early makes unzip fail under pipefail.
entries=$(unzip -Z1 "$aab")
if ! grep -qx "$mapping" <<<"$entries"; then
  echo "$aab has no deobfuscation file ($mapping): is R8 (isMinifyEnabled) on for the release build?" >&2
  exit 1
fi
echo "$aab carries its deobfuscation file ($mapping)"

# The launcher of androidbrowserhelper enables or disables these activities by name. setComponentEnabledSetting throws
# for an activity the manifest does not declare, so a bundle without one crashes at launch. The list matches the
# androidbrowserhelper version in app/build.gradle.kts.
manifest=base/manifest/AndroidManifest.xml
for activity in com.google.androidbrowserhelper.trusted.LauncherActivity \
  com.google.androidbrowserhelper.trusted.ManageDataLauncherActivity; do
  if ! unzip -p "$aab" "$manifest" | grep -aq "$activity"; then
    echo "$aab does not declare $activity, which the launcher enables or disables: the app would crash at launch" >&2
    exit 1
  fi
done
echo "$aab declares the activities the launcher enables or disables"
