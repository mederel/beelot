#!/usr/bin/env bash
# Tests collect-release-packages.sh with a fake gh that knows 12 releases, newest first: only the KEPT newest are
# downloaded, a release without packages is skipped, and the debs and the rpms go to their own folders.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/bin"
cat > "$work/bin/gh" <<'GH'
#!/usr/bin/env bash
# gh release list --exclude-drafts --limit N ... | gh release view TAG ... | gh release download TAG --pattern ... --dir DIR
set -euo pipefail
case "$1 $2" in
  "release list")
    limit=1000
    while [ $# -gt 0 ]; do [ "$1" = --limit ] && limit=$2; shift; done
    seq 12 -1 1 | sed 's/^/v1.0./' | head -n "$limit" ;;
  "release view")
    v=${3#v}
    # v1.0.11 has no packages (a release whose package jobs failed).
    [ "$v" = 1.0.11 ] || printf '%s\n' "beelot_${v}_amd64.deb" "beelot_${v}_arm64.deb" "beelot-${v}-1.x86_64.rpm" \
      "beelot-${v}-1.aarch64.rpm" "beelot-${v}.aab" ;;
  "release download")
    v=${3#v} dir=
    while [ $# -gt 0 ]; do [ "$1" = --dir ] && dir=$2; shift; done
    if [ "$(basename "$dir")" = debs ]; then
      touch "$dir/beelot_${v}_amd64.deb" "$dir/beelot_${v}_arm64.deb"
    else
      touch "$dir/beelot-${v}-1.x86_64.rpm" "$dir/beelot-${v}-1.aarch64.rpm"
    fi ;;
  *) echo "unexpected: gh $*" >&2; exit 1 ;;
esac
GH
chmod +x "$work/bin/gh"

PATH="$work/bin:$PATH" "$here/collect-release-packages.sh" 3 "$work/debs" "$work/rpms"

want_debs=$(printf '%s\n' beelot_1.0.10_amd64.deb beelot_1.0.10_arm64.deb beelot_1.0.12_amd64.deb beelot_1.0.12_arm64.deb)
want_rpms=$(printf '%s\n' beelot-1.0.10-1.aarch64.rpm beelot-1.0.10-1.x86_64.rpm beelot-1.0.12-1.aarch64.rpm beelot-1.0.12-1.x86_64.rpm)
got_debs=$(ls "$work/debs")
got_rpms=$(ls "$work/rpms")
failed=0
[ "$got_debs" = "$want_debs" ] || { printf 'FAIL: debs\nwanted:\n%s\ngot:\n%s\n' "$want_debs" "$got_debs"; failed=1; }
[ "$got_rpms" = "$want_rpms" ] || { printf 'FAIL: rpms\nwanted:\n%s\ngot:\n%s\n' "$want_rpms" "$got_rpms"; failed=1; }
[ "$failed" = 0 ] && echo "collect-release-packages.sh: ok"
exit "$failed"
