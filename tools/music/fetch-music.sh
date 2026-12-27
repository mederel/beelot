#!/usr/bin/env bash
# Fetches the table music release (US-296), checks its SHA-256, and unpacks it into the frontend's public/music/ folder as
# sets/<theme>-<mode>/NN.mp3 with a sets.json manifest. The folder is ignored by git: the build copies it into static/.
# Usage: fetch-music.sh SOURCE SHA256 [DEST]
#   SOURCE is a URL or a local zip path; with no sound manifest the game plays its seven loops instead.
set -euo pipefail
SOURCE=${1:?usage: fetch-music.sh SOURCE SHA256 [DEST]}
SHA=${2:?the SHA-256 of the zip is required}
DEST=${3:-"$(dirname "$0")/../../crates/beelot-server/web/public/music"}
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

if [[ "$SOURCE" == http* ]]; then
  curl -fsSL -o "$WORK/music.zip" "$SOURCE"
else
  cp "$SOURCE" "$WORK/music.zip"
fi
ACTUAL=$(sha256sum "$WORK/music.zip" | cut -d' ' -f1)
if [[ "$ACTUAL" != "$SHA" ]]; then
  echo "checksum mismatch: expected $SHA, got $ACTUAL" >&2
  exit 1
fi

mkdir -p "$WORK/unpacked"
unzip -q "$WORK/music.zip" -d "$WORK/unpacked"
mkdir -p "$DEST/sets"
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
