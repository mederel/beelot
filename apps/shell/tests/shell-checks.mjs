// US-309: the desktop shell's text, layout, motion and sound, through WebDriver (tauri-driver), in every app language.
// For each language and each of the five main screens (the bottom-left navigation) it checks:
//   - the page's language and direction (Arabic is right to left, the others left to right);
//   - no sideways scroll, no label wider than its box, nothing off the screen (visually hidden labels are skipped);
//   - the animations run at real speed: their clock advances about as much as the wall clock over two seconds;
//   - the frame rate over two seconds (reported: it depends on the machine, so read it as a number, not a pass).
// Once per run, the audio clock must advance at real speed when the audio context runs (a suspended context, as
// some headless machines give, is reported and not failed).
// Run after `cargo build` in apps/shell, with tauri-driver and WebKitWebDriver on the PATH, under a display:
//   tauri-driver --port 4444 &  SHELL_BIN=apps/shell/target/debug/beelot-shell node apps/shell/tests/shell-checks.mjs
// Exits 1 when a check fails.
const SHELL = process.env.SHELL_BIN;
if (!SHELL) throw new Error("set SHELL_BIN to the built beelot-shell binary");
const base = process.env.DRIVER_URL ?? "http://127.0.0.1:4444";
const LANGS = ["fr", "nl", "en", "de", "it", "bg", "hy", "el", "hr", "ar"];
const SCREENS = 5; // the bottom-left navigation: Play, Tables, Daily, Progress, Me

async function call(method, path, body) {
  const res = await fetch(base + path, { method, headers: { "content-type": "application/json" }, body: body ? JSON.stringify(body) : undefined });
  const json = await res.json();
  if (!res.ok) throw new Error(`${method} ${path}: ${JSON.stringify(json.value)}`);
  return json.value;
}

const session = await call("POST", "/session", { capabilities: { alwaysMatch: { "tauri:options": { application: SHELL }, browserName: "wry" } } });
const sid = session.sessionId;
const exec = (script, args = []) => call("POST", `/session/${sid}/execute/sync`, { script, args });
const execAsync = (script, args = []) => call("POST", `/session/${sid}/execute/async`, { script, args });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const LAYOUT = `
  const out = {};
  out.lang = document.documentElement.lang;
  out.dir = document.documentElement.dir;
  out.sideways = document.documentElement.scrollWidth - window.innerWidth;
  const clipped = [];
  for (const el of document.querySelectorAll("button, a, h1, h2, h3, p, label, li")) {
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
  out.screen = document.querySelector("h1")?.textContent?.trim().slice(0, 30) ?? "";
  return out;
`;

// Waits two seconds and compares the page's animation clock, and its frame rate, with the wall clock.
const MOTION = `
  const done = arguments[arguments.length - 1];
  const anims = document.getAnimations().filter((a) => a.playState === "running").slice(0, 5);
  const wall0 = performance.now();
  const anim0 = anims.map((a) => a.currentTime);
  let frames = 0;
  const tick = () => { frames++; if (performance.now() - wall0 < 2000) requestAnimationFrame(tick); };
  requestAnimationFrame(tick);
  setTimeout(() => {
    const wall = performance.now() - wall0;
    const ratios = anims.map((a, i) => (a.currentTime - anim0[i]) / wall).filter((x) => Number.isFinite(x));
    done({ animations: anims.length, animRatio: ratios.length ? Math.min(...ratios) : null, animRatioMax: ratios.length ? Math.max(...ratios) : null, fps: frames / (wall / 1000) });
  }, 2000);
`;

const AUDIO = `
  const done = arguments[arguments.length - 1];
  const AC = window.AudioContext || window.webkitAudioContext;
  if (!AC) return done({ state: "missing" });
  const ctx = new AC();
  const state = ctx.state;
  const t0 = ctx.currentTime, w0 = performance.now();
  setTimeout(() => { const wall = (performance.now() - w0) / 1000; done({ state, ratio: (ctx.currentTime - t0) / wall }); }, 1000);
`;

const results = [];
let failed = false;
let audio;
try {
  for (const lang of LANGS) {
    await exec(`localStorage.setItem("beelot.language", arguments[0]); location.reload(); return true;`, [lang]);
    await sleep(2500);
    // Start every language on the first tab (the reload keeps the tab the last language ended on).
    for (let i = 0; i < SCREENS; i++) {
      await exec(`const nav = [...document.querySelectorAll("nav a, nav button")].filter((e) => e.offsetParent); nav[arguments[0]]?.click(); return true;`, [i]);
      await sleep(1200);
      const layout = await exec(LAYOUT);
      const motion = await execAsync(MOTION);
      const ok =
        layout.sideways === 0 &&
        layout.clipped.length === 0 &&
        layout.dir === (lang === "ar" ? "rtl" : "ltr") &&
        layout.lang === lang &&
        (motion.animRatio === null || (motion.animRatio > 0.9 && motion.animRatioMax < 1.1));
      if (!ok) failed = true;
      results.push({ lang, screen: i, title: layout.screen, sideways: layout.sideways, clipped: layout.clipped, dir: layout.dir, animations: motion.animations, animRatio: motion.animRatio, fps: Math.round(motion.fps), ok });
    }
  }
  audio = await execAsync(AUDIO);
  if (audio.state === "running" && !(audio.ratio > 0.9 && audio.ratio < 1.1)) failed = true;
} finally {
  await call("DELETE", `/session/${sid}`).catch(() => {});
}
for (const r of results) {
  const clock = r.animRatio === null ? "-" : r.animRatio.toFixed(3);
  console.log(`${r.lang} screen${r.screen} "${r.title}" ${r.dir} sideways=${r.sideways} anims=${r.animations} clock=${clock} fps=${r.fps} clipped=${JSON.stringify(r.clipped)} ${r.ok ? "ok" : "FAIL"}`);
}
console.log(`audio state=${audio.state} clock=${audio.ratio === undefined ? "-" : audio.ratio.toFixed(3)}`);
if (failed) process.exit(1);
