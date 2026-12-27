#!/usr/bin/env bash
# Fetches the table music release (US-296): one zip per theme, each checked against SHA256SUMS, then unpacks them into the
# frontend's public/music/ folder as sets/<theme>-<mode>/NN.mp3 with a sets.json manifest. The folder is ignored by git:
# the build copies it into static/.
# Usage: fetch-music.sh BASE SUMS [DEST]   (the published release: BASE=https://github.com/mederel/beelot/releases/download/music-v1, SUMS=tools/music/SHA256SUMS)
#   BASE is a URL or a local folder holding the zips; SUMS is the SHA256SUMS file listing them. With no manifest the game
#   plays its seven loops instead.
set -euo pipefail
BASE=${1:?usage: fetch-music.sh BASE SUMS [DEST]}
SUMS=${2:?the SHA256SUMS file is required}
DEST=${3:-"$(dirname "$0")/../../crates/beelot-server/web/public/music"}
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/unpacked"

while read -r sha name; do
  [[ -n "${name:-}" ]] || continue
  if [[ "$BASE" == http* ]]; then
    curl -fsSL -o "$WORK/$name" "$BASE/$name"
  else
    cp "$BASE/$name" "$WORK/$name"
  fi
  actual=$(sha256sum "$WORK/$name" | cut -d' ' -f1)
  if [[ "$actual" != "$sha" ]]; then
    echo "checksum mismatch for $name: expected $sha, got $actual" >&2
    exit 1
  fi
  unzip -q -o "$WORK/$name" -d "$WORK/unpacked"
done < "$SUMS"

rm -rf "$DEST/sets" && mkdir -p "$DEST/sets"

# Flat names: <theme>-<mode>-<NN>.mp3 (theme may contain a dash, so the mode and number are taken from the end).
python3 -I - "$WORK/unpacked" "$DEST" <<'PY'
import json, os, re, shutil, sys
src, dest = sys.argv[1], sys.argv[2]
sets = {}
for name in sorted(os.listdir(src)):
    m = re.fullmatch(r"(.+)-(day|night)-(\d{2})\.mp3", name)
    if not m:
        continue
    theme, mode, number = m.group(1), m.group(2), m.group(3)
    key = f"{theme}-{mode}"
    folder = os.path.join(dest, "sets", key)
    os.makedirs(folder, exist_ok=True)
    shutil.copyfile(os.path.join(src, name), os.path.join(folder, f"{number}.mp3"))
    sets.setdefault(key, {"key": key, "theme": theme, "mode": mode, "tracks": []})["tracks"].append(f"sets/{key}/{number}.mp3")
out = [sets[k] for k in sorted(sets)]
for entry in out:
    entry["tracks"].sort()
with open(os.path.join(dest, "sets.json"), "w") as fh:
    json.dump(out, fh, indent=1)
print(f"{len(out)} sets, {sum(len(e['tracks']) for e in out)} tracks")
PY
