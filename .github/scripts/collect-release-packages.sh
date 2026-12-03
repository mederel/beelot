#!/usr/bin/env bash
# Downloads the .deb and .rpm packages of the latest releases, for the apt and dnf repositories (release.yml, apt-repo):
#   collect-release-packages.sh KEPT DEB_DIR RPM_DIR
# Only the KEPT newest releases: GitHub Pages serves at most 1 GB and every release adds four packages (some 27 MB), so a
# repository of all of them no longer deployed. Older versions stay on the GitHub releases. Needs gh and GH_TOKEN.
set -euo pipefail

kept=$1 debs=$2 rpms=$3
mkdir -p "$debs" "$rpms"
for tag in $(gh release list --exclude-drafts --limit "$kept" --json tagName --jq '.[].tagName'); do
  assets=$(gh release view "$tag" --json assets --jq '.assets[].name')
  if grep -q '^beelot_.*_\(amd64\|arm64\)\.deb$' <<< "$assets"; then
    gh release download "$tag" --pattern 'beelot_*_amd64.deb' --pattern 'beelot_*_arm64.deb' --dir "$debs"
  fi
  if grep -q '^beelot-.*\.\(x86_64\|aarch64\)\.rpm$' <<< "$assets"; then
    gh release download "$tag" --pattern 'beelot-*.x86_64.rpm' --pattern 'beelot-*.aarch64.rpm' --dir "$rpms"
  fi
done
