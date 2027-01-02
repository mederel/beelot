#!/usr/bin/env python3
"""Keep the Beelot activity across rotation, font and theme changes.

Usage: manifest.py <AndroidManifest.xml>

Android restarts an activity on a rotation unless the manifest says it handles the change itself. A restart drops the
web view back to the home screen. This sets android:configChanges on the main activity so that the change reaches it
(onConfigurationChanged) instead. Standard library only.
"""

import re
import sys

CHANGES = (
    "orientation|screenSize|screenLayout|smallestScreenSize|density|keyboard|keyboardHidden|"
    "layoutDirection|locale|fontScale|uiMode|navigation|touchscreen"
)


def patch(text):
    def fix(match):
        tag = match.group(0)
        if re.search(r'android:name="(?:[\w.]*\.)?MainActivity"', tag) is None:
            return tag
        if "android:configChanges=" in tag:
            return re.sub(r'android:configChanges="[^"]*"', f'android:configChanges="{CHANGES}"', tag)
        return tag.replace("<activity", f'<activity\n            android:configChanges="{CHANGES}"', 1)

    patched, count = re.subn(r"<activity\b[^>]*>", fix, text, flags=re.S)
    if count == 0:
        raise SystemExit("no <activity> element found in the manifest")
    if f'android:configChanges="{CHANGES}"' not in patched:
        raise SystemExit("MainActivity was not found in the manifest")
    return patched


def main():
    path = sys.argv[1]
    with open(path, encoding="utf-8") as fh:
        text = fh.read()
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(patch(text))
    print(f"patched {path}")


if __name__ == "__main__":
    main()
