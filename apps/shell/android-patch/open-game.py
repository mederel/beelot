#!/usr/bin/env python3
"""Open a solo game in the Beelot app through the WebView's debugging socket.

Standard library only, so the emulator job needs nothing installed. It talks to the page
over the Chrome DevTools protocol: it finds the button that starts a solo game, clicks it,
and waits for the table to appear. Exit status 1 means no table opened.

Usage: open-game.py <local-port> <report-file> [--check]
The caller has forwarded the WebView socket to <local-port> (adb forward).
With --check, nothing is clicked: the script only reports whether the table is on screen now, so a caller can
confirm that a change (a rotation, say) kept the game open.
"""

import base64
import json
import os
import socket
import struct
import sys
import time
import urllib.request

START_JS = r"""
(() => {
  const visible = (el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; };
  const label = (el) => (el.innerText || el.getAttribute("aria-label") || "").trim();
  // The bottom navigation and tabs are not the start: skip them, then prefer the deal button by its exact label.
  const candidates = [...document.querySelectorAll("a[href], button")]
    .filter((el) => visible(el) && !el.closest("nav, [role=tablist], [role=navigation]"));
  const exact = /^(distribuer|deal|deal now|jouer maintenant|play now)$/i;
  const hit = candidates.find((el) => el.getAttribute("href")?.startsWith("/play/bot")) ||
    candidates.find((el) => exact.test(label(el))) ||
    candidates.find((el) => el.classList.contains("primary-action"));
  if (!hit) return JSON.stringify({ clicked: null, path: location.pathname, buttons: candidates.slice(0, 12).map(label) });
  const text = label(hit);
  hit.click();
  return JSON.stringify({ clicked: text || hit.getAttribute("href"), path: location.pathname });
})()
"""

TABLE_JS = "JSON.stringify({ table: Boolean(document.querySelector('.table-screen')), path: location.pathname })"


class Socket:
    """Minimal WebSocket client: text frames only, masked on send."""

    def __init__(self, url):
        rest = url.split("://", 1)[1]
        host_port, path = rest.split("/", 1)
        host, _, port = host_port.partition(":")
        self.sock = socket.create_connection((host, int(port or 80)), timeout=30)
        key = base64.b64encode(os.urandom(16)).decode()
        request = (
            f"GET /{path} HTTP/1.1\r\nHost: {host_port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
            f"Sec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
        )
        self.sock.sendall(request.encode())
        head = b""
        while b"\r\n\r\n" not in head:
            chunk = self.sock.recv(1)
            if not chunk:
                raise RuntimeError("websocket closed during the handshake")
            head += chunk
        if b" 101 " not in head.split(b"\r\n", 1)[0]:
            raise RuntimeError(head.split(b"\r\n", 1)[0].decode(errors="replace"))

    def send(self, text):
        data = text.encode()
        header = bytearray([0x81])
        mask = os.urandom(4)
        if len(data) < 126:
            header.append(0x80 | len(data))
        elif len(data) < 65536:
            header.append(0x80 | 126)
            header += struct.pack(">H", len(data))
        else:
            header.append(0x80 | 127)
            header += struct.pack(">Q", len(data))
        masked = bytes(b ^ mask[i % 4] for i, b in enumerate(data))
        self.sock.sendall(bytes(header) + mask + masked)

    def _read(self, n):
        buf = b""
        while len(buf) < n:
            chunk = self.sock.recv(n - len(buf))
            if not chunk:
                raise RuntimeError("websocket closed")
            buf += chunk
        return buf

    def recv(self):
        message = b""
        while True:
            b1, b2 = self._read(2)
            fin = b1 & 0x80
            length = b2 & 0x7F
            if length == 126:
                length = struct.unpack(">H", self._read(2))[0]
            elif length == 127:
                length = struct.unpack(">Q", self._read(8))[0]
            message += self._read(length)
            if fin:
                return message.decode(errors="replace")

    def call(self, msg_id, method, params):
        self.send(json.dumps({"id": msg_id, "method": method, "params": params}))
        while True:
            reply = json.loads(self.recv())
            if reply.get("id") == msg_id:
                return reply


def evaluate(ws, msg_id, expression):
    reply = ws.call(msg_id, "Runtime.evaluate", {"expression": expression, "returnByValue": True, "awaitPromise": True})
    if "exceptionDetails" in reply.get("result", {}):
        return {"error": reply["result"]["exceptionDetails"].get("text", "exception")}
    return json.loads(reply["result"]["result"].get("value", "{}"))


def main():
    port, report_path = sys.argv[1], sys.argv[2]
    check_only = "--check" in sys.argv[3:]
    lines = []

    targets = json.load(urllib.request.urlopen(f"http://127.0.0.1:{port}/json", timeout=30))
    page = next((t for t in targets if t.get("type") == "page" and t.get("webSocketDebuggerUrl")), None)
    if page is None:
        lines.append("no page target on the WebView socket")
    else:
        ws = Socket(page["webSocketDebuggerUrl"])
        if not check_only:
            started = evaluate(ws, 1, START_JS)
            lines.append(f"start: {json.dumps(started, ensure_ascii=False)}")
        table = {"table": False}
        deadline = time.time() + (5 if check_only else 60)
        msg = 2
        while time.time() < deadline and "error" not in table:
            table = evaluate(ws, msg, TABLE_JS)
            msg += 1
            if table.get("table"):
                break
            time.sleep(2)
        lines.append(f"table: {json.dumps(table, ensure_ascii=False)}")
        ok = bool(table.get("table"))
        lines.append("result: " + ("the table opened" if ok else "no table opened"))
        ws.sock.close()

    text = "\n".join(lines) + "\n"
    with open(report_path, "w", encoding="utf-8") as fh:
        fh.write(text)
    sys.stdout.write(text)
    sys.exit(0 if "result: the table opened" in text else 1)


if __name__ == "__main__":
    main()
