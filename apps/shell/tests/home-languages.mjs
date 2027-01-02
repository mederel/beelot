// US-309: the home screen of the desktop shell, in every language, through WebDriver (tauri-driver).
// Checks per language: the page's direction and language, no sideways scroll, no label wider than its box
// (visually hidden labels are skipped), and the frame rate of the page over two seconds.
// Run after `cargo build` in apps/shell, with tauri-driver (cargo install tauri-driver --locked) and WebKitWebDriver
// on the PATH, under a display (xvfb-run -a on Linux):
//   tauri-driver --port 4444 &  SHELL_BIN=apps/shell/target/debug/beelot-shell node apps/shell/tests/home-languages.mjs
// The frame rate depends on the machine (software rendering has no GPU): read it as a number to compare with the
// same run on the same machine, not as a device measurement. Exits 1 when a language fails a layout check.
const SHELL = process.env.SHELL_BIN;
if (!SHELL) throw new Error("set SHELL_BIN to the built beelot-shell binary");
const base = process.env.DRIVER_URL ?? "http://127.0.0.1:4444";
const LANGS = ["fr", "nl", "en", "de", "it", "bg", "hy", "el", "hr", "ar"];

async function call(method, path, body) {
  const res = await fetch(base + path, { method, headers: { "content-type": "application/json" }, body: body ? JSON.stringify(body) : undefined });
  const json = await res.json();
  if (!res.ok) throw new Error(`${method} ${path}: ${JSON.stringify(json.value)}`);
  return json.value;
}

const session = await call("POST", "/session", { capabilities: { alwaysMatch: { "tauri:options": { application: SHELL }, browserName: "wry" } } });
const sid = session.sessionId;
const exec = (script, args = []) => call("POST", `/session/${sid}/execute/sync`, { script, args });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const CHECK = `
  const out = {};
  out.lang = document.documentElement.lang;
  out.dir = document.documentElement.dir;
  out.sideways = document.documentElement.scrollWidth - window.innerWidth;
  const clipped = [];
  for (const el of document.querySelectorAll("button, a, h1, h2, p, label")) {
    if (!el.offsetParent || el.children.length > 0) continue;
    const r = el.getBoundingClientRect();
    if (r.width < 4) continue; // visually hidden labels (sr-only) are 1 px wide by design
    const range = document.createRange(); range.selectNodeContents(el);
    const text = range.getBoundingClientRect();
    const cs = getComputedStyle(el);
    const inner = r.width - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight);
    if (text.width > inner + 1 && cs.whiteSpace !== "normal") clipped.push((el.textContent || "").trim().slice(0, 40));
    if (r.right > window.innerWidth + 1 || r.left < -1) clipped.push("off-screen: " + (el.textContent || "").trim().slice(0, 40));
  }
  out.clipped = clipped.slice(0, 10);
  return out;
`;

const FPS = `
  const done = arguments[0];
  let frames = 0; const start = performance.now();
  const tick = () => { frames++; if (performance.now() - start < 2000) requestAnimationFrame(tick); else done(frames / ((performance.now() - start) / 1000)); };
  requestAnimationFrame(tick);
`;

const results = [];
try {
  for (const lang of LANGS) {
    await exec(`localStorage.setItem("beelot.language", arguments[0]); location.reload(); return true;`, [lang]);
    await sleep(2500);
    const r = await exec(CHECK);
    const fps = await call("POST", `/session/${sid}/execute/async`, { script: FPS, args: [] });
    const ok = r.sideways === 0 && r.clipped.length === 0 && r.dir === (lang === "ar" ? "rtl" : "ltr") && r.lang === lang;
    results.push({ ...r, fps: Math.round(fps), ok });
  }
} finally {
  await call("DELETE", `/session/${sid}`).catch(() => {});
}
for (const r of results) console.log(`${r.lang} ${r.dir} sideways=${r.sideways} fps=${r.fps} clipped=${JSON.stringify(r.clipped)} ${r.ok ? "ok" : "FAIL"}`);
if (results.some((r) => !r.ok)) process.exit(1);
