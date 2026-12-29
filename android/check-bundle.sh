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
# androidbrowserhelper version in app/build.gradle.kts. The launcher is the Beelot subclass BrowserLauncherActivity.
manifest=base/manifest/AndroidManifest.xml
# The manifest names the launcher relative to the namespace (.BrowserLauncherActivity resolves to fr.beelot.app.*). A wrong
# name fails only at launch, so the check looks for each class in the dex, where a missing class is absent.
if ! unzip -p "$aab" "$manifest" | grep -aq "BrowserLauncherActivity" || ! unzip -p "$aab" "$manifest" | grep -aq "ManageDataLauncherActivity"; then
  echo "$aab does not declare the launcher or ManageDataLauncherActivity: the app would crash at launch" >&2
  exit 1
fi
for dex in $(unzip -Z1 "$aab" | grep -E '^base/dex/.*\.dex$'); do
  unzip -p "$aab" "$dex"
done > /tmp/bundle-dex.bin
for activity in fr/beelot/app/BrowserLauncherActivity; do
  if ! grep -aq "L$activity;" /tmp/bundle-dex.bin; then
    echo "$aab declares an activity whose class $activity is missing from the dex: the app would crash at launch" >&2
    exit 1
  fi
done
echo "$aab declares the activities the launcher enables or disables"
