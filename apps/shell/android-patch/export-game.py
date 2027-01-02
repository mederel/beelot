#!/usr/bin/env python3
"""Press the game file export button in the Beelot app through the WebView's debugging socket.

It reuses open-game.py's socket client. It finds the debug export button of the table (in the table's menu, or on the match
end screen), opens the table menu first when the button is hidden, and clicks it. The share sheet and the file are checked by
the caller (dumpsys and the app's cache folder).

Usage: export-game.py <local-port> <report-file>
Exit status 1 means no export button was found and pressed.
"""

import importlib.util
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("open_game", os.path.join(HERE, "open-game.py"))
open_game = importlib.util.module_from_spec(spec)
spec.loader.exec_module(open_game)

EXPORT_JS = r"""
(async () => {
  const visible = (el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; };
  const find = () => [...document.querySelectorAll("[data-menu-debug-file], [data-debug-file]")].find(visible);
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  let button = find();
  let opened = null;
  if (!button) {
    // The table menu holds the export on the table itself: open the menu first.
    const menu = [...document.querySelectorAll("button, [role=button]")]
      .find((el) => visible(el) && /menu|options|more/i.test(el.getAttribute("aria-label") || el.title || ""));
    if (menu) { menu.click(); opened = menu.getAttribute("aria-label") || menu.title; await wait(600); }
    button = find();
  }
  if (!button) {
    return JSON.stringify({ clicked: null, menuOpened: opened, path: location.pathname,
      buttons: [...document.querySelectorAll("button")].filter(visible).slice(0, 20).map((el) => el.getAttribute("aria-label") || el.innerText.trim()) });
  }
  const label = button.title || button.innerText.trim();
  button.click();
  await wait(1500);
  return JSON.stringify({ clicked: label, menuOpened: opened, path: location.pathname });
})()
"""


def main():
    port, report_path = sys.argv[1], sys.argv[2]
    import json
    import urllib.request

    targets = json.load(urllib.request.urlopen(f"http://127.0.0.1:{port}/json", timeout=30))
    page = next((t for t in targets if t.get("type") == "page" and t.get("webSocketDebuggerUrl")), None)
    lines = []
    clicked = False
    if page is None:
        lines.append("no page target on the WebView socket")
    else:
        ws = open_game.Socket(page["webSocketDebuggerUrl"])
        result = open_game.evaluate(ws, 1, EXPORT_JS)
        lines.append(f"export: {open_game.json.dumps(result, ensure_ascii=False)}")
        clicked = bool(result.get("clicked"))
        ws.sock.close()
    lines.append("result: " + ("export pressed" if clicked else "no export button pressed"))
    text = "\n".join(lines) + "\n"
    with open(report_path, "w", encoding="utf-8") as fh:
        fh.write(text)
    sys.stdout.write(text)
    sys.exit(0 if clicked else 1)


if __name__ == "__main__":
    main()
