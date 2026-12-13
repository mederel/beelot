#!/usr/bin/env bash
# Fills in the PKGBUILD for a release (US-136) and prints the directory to run makepkg in.
#
# Usage: prepare-pkgbuild.sh VERSION OUTDIR [SOURCE_TARBALL STATIC_TARBALL]
# Without them the tag's tarball and the release's beelot-static-VERSION.tar.gz (the built frontend, ADR-008) are
# downloaded from GitHub to compute their checksums. With them (CI uses `git archive` of the working tree and a tarball of
# the built static/) they are used as the sources instead, so the packaging is tried before a tag exists.
set -euo pipefail

if [ "$#" -ne 2 ] && [ "$#" -ne 4 ]; then
  echo "usage: $0 VERSION OUTDIR [SOURCE_TARBALL STATIC_TARBALL]" >&2
  exit 2
fi
version=$1
out=$2
here=$(cd "$(dirname "$0")" && pwd)
# makepkg allows no dash in a version.
if [[ ! $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "not a MAJOR.MINOR.PATCH version: $version" >&2
  exit 1
fi

mkdir -p "$out"
cp "$here/PKGBUILD" "$here/beelot.sysusers" "$here/beelot.tmpfiles" "$out/"
tarball="$out/beelot-$version.tar.gz"
static="$out/beelot-static-$version.tar.gz"
if [ "$#" -eq 4 ]; then
  cp "$3" "$tarball"
  cp "$4" "$static"
else
  curl -fsSL "https://github.com/mederel/beelot/archive/refs/tags/v$version.tar.gz" -o "$tarball"
  curl -fsSL "https://github.com/mederel/beelot/releases/download/v$version/beelot-static-$version.tar.gz" -o "$static"
fi
sha=$(sha256sum "$tarball" | cut -d' ' -f1)
static_sha=$(sha256sum "$static" | cut -d' ' -f1)
sysusers=$(sha256sum "$out/beelot.sysusers" | cut -d' ' -f1)
tmpfiles=$(sha256sum "$out/beelot.tmpfiles" | cut -d' ' -f1)
sed -i -e "s/^pkgver=.*/pkgver=$version/" \
  -e "s/^sha256sums=.*/sha256sums=($sha $static_sha $sysusers $tmpfiles)/" "$out/PKGBUILD"
if [ "$#" -eq 4 ]; then
  # Local tarballs: makepkg takes them from the directory instead of downloading them.
  sed -i -e 's|"\$pkgname-\$pkgver.tar.gz::\$url/archive/refs/tags/v\$pkgver.tar.gz"|"$pkgname-$pkgver.tar.gz"|' \
    -e 's|"\$pkgname-static-\$pkgver.tar.gz::\$url/releases/download/v\$pkgver/\$pkgname-static-\$pkgver.tar.gz"|"$pkgname-static-$pkgver.tar.gz"|' "$out/PKGBUILD"
fi
echo "$out"
