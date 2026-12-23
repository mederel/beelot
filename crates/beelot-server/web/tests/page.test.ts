// The page as the server serves it: the built files obey the content security policy (no inline script or style), the
// sources never write markup or a style attribute, the routes are the server's, the app is installable and works offline,
// and the text keeps its contrast on the night colours.
import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { test } from "vitest";
import manifest from "$lib/models/route-manifest.json";
import { isKnownRoute, routeFor } from "$lib/models/routes";
import { shellFiles } from "../build/service-worker";

const staticDir = "../static";
const read = (path: string) => readFileSync(path, "utf8");

function files(dir: string, pattern: RegExp): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? files(path, pattern) : pattern.test(name) ? [path] : [];
  });
}

test("the built page has no inline script, style element, style attribute or event handler", () => {
  const html = read(join(staticDir, "index.html"));
  assert.doesNotMatch(html, /<script(?![^>]*\bsrc=)[^>]*>/);
  assert.doesNotMatch(html, /<style\b/);
  assert.doesNotMatch(html, /\sstyle="/);
  assert.doesNotMatch(html, /\son[a-z]+="/);
  assert.match(html, /<script type="module" crossorigin src="\/assets\/app\.js"><\/script>/);
  assert.match(html, /<link rel="stylesheet" crossorigin href="\/assets\/style\.css">/);
});

test("the sources never write markup or a style attribute, which the policy would refuse", () => {
  for (const file of files("src", /\.(ts|svelte)$/)) {
    const source = read(file);
    assert.doesNotMatch(source, /\{@html|innerHTML|insertAdjacentHTML|outerHTML/, file);
    assert.doesNotMatch(source, /setAttribute\(\s*["']style["']|\.cssText\b/, file);
    // A static style attribute is parsed with the markup and refused; style: directives go through the CSSOM.
    if (file.endsWith(".svelte")) assert.doesNotMatch(source.replace(/<style>[\s\S]*?<\/style>/g, ""), /\sstyle="/, file);
  }
});

const concrete = (path: string) => path.replace("{slug}", "bela").replace(/\{[a-z]+\}/, "abc");

test("the client knows every page of the route manifest, and no redirect", () => {
  assert.equal(manifest.routes.length, 24);
  assert.equal(new Set(manifest.routes.map((entry) => entry.path)).size, 24);
  for (const entry of manifest.routes) {
    const path = concrete(entry.path);
    assert.ok(isKnownRoute(path), path);
    assert.equal(routeFor(path).view, entry.view, path);
    assert.equal(routeFor(path).tab, entry.tab, path);
  }
  assert.equal(routeFor("/play/bot/bidding/abc").phase, "auction");
  assert.equal(routeFor("/online/public/table/abc").phase, "online");
  // An invite link (US-212, US-273) opens its own confirmation, which takes the code from the address; the server answers it itself.
  assert.deepEqual(routeFor("/join/ABC234"), { view: "join", tab: "tables", sheet: null, phase: null, params: { id: "ABC234" } });
  assert.deepEqual(
    manifest.routes.filter((entry) => entry.path.startsWith("/join/")).map((entry) => entry.class),
    ["invite"]
  );
  assert.match(read("../src/routes/invite.rs"), /"\/join\/\{code\}"/);
  // The Tables page and its panels (US-273): the query chooses the panel, the older addresses keep theirs.
  assert.deepEqual(routeFor("/tables"), { view: "tables", tab: "tables", sheet: null, phase: null, params: {}, panel: "find" });
  assert.equal(routeFor("/tables?panel=private").panel, "private");
  assert.equal(routeFor("/tables?panel=friends").panel, "friends");
  assert.equal(routeFor("/tables?panel=nowhere").panel, "find");
  assert.equal(routeFor("/online/private").panel, "private");
  assert.equal(routeFor("/online/public").panel, "find");
  assert.equal(routeFor("/settings").panel, undefined);
});

test("an unknown address is not found, and a query or a fragment changes no route", () => {
  for (const path of ["/nowhere", "/online/private/table", "/online/private/table/", "/play/bot/game/a/b", "/settings/"]) {
    assert.equal(routeFor(path).view, "not-found", path);
    assert.ok(!isKnownRoute(path), path);
  }
  assert.deepEqual(routeFor("/join/ABC234?lang=fr#top").params, { id: "ABC234" });
  assert.equal(routeFor("/settings?x=1").view, "settings");
  assert.ok(isKnownRoute("/rules#scoring"));
  assert.deepEqual(routeFor("/rules?game=schieber"), { view: "rules", tab: "play", sheet: null, phase: null, params: { variant: "schieber" } });
});

test("the preview image has the size the invite link announces", () => {
  const png = readFileSync("public/og-image.png");
  assert.equal(png.subarray(1, 4).toString(), "PNG");
  assert.equal(png.readUInt32BE(16), 1200);
  assert.equal(png.readUInt32BE(20), 630);
  assert.ok(png.length < 300_000, "a crawler gives up on a heavy image");
  assert.ok(existsSync(join(staticDir, "og-image.png")), "the build copies it");
});

test("the manifest makes the app installable, with icons that exist", () => {
  const manifest = JSON.parse(read("public/manifest.webmanifest"));
  assert.equal(manifest.display, "standalone");
  assert.equal(manifest.start_url, "/");
  for (const size of ["192x192", "512x512"]) {
    const icon = manifest.icons.find((item: { sizes: string }) => item.sizes === size);
    assert.ok(icon, size);
    assert.ok(existsSync(join("public", icon.src)), icon.src);
  }
  assert.ok(
    manifest.icons.some((icon: { purpose?: string }) => icon.purpose === "maskable"),
    "a maskable icon for Android"
  );
  assert.match(read("index.html"), /rel="manifest" href="\/manifest.webmanifest"/);
  assert.match(read("src/App.svelte"), /serviceWorker\.register\("\/sw.js"\)/);
});

test("the Club artwork: splash and theme colours, icon sizes, and no theme in the brand assets (US-281)", () => {
  const manifest = JSON.parse(read("public/manifest.webmanifest"));
  assert.equal(manifest.background_color, "#f5f0e6", "the splash is Club paper");
  assert.equal(manifest.theme_color, "#0e4f41", "the theme colour is Club green");
  assert.match(read("index.html"), /<meta name="theme-color" content="#0e4f41">/);
  assert.match(read("../src/routes/landing.rs"), /theme-color\\" content=\\"#0e4f41\\"/);
  assert.match(read("../../../android/app/src/main/res/values/colors.xml"), /name="background">#f5f0e6</);
  assert.doesNotMatch(read("public/manifest.webmanifest"), /prefers-color-scheme|night|day/i, "the brand assets never follow the player's theme");
  for (const [file, size] of [
    ["public/icon-192.png", 192],
    ["public/icon-512.png", 512],
    ["public/icon-maskable-512.png", 512],
    ["public/apple-touch-icon.png", 180],
    ["../../../android/app/src/main/res/mipmap-xxxhdpi/ic_launcher.png", 192]
  ] as const) {
    const png = readFileSync(file);
    assert.equal(png.subarray(1, 4).toString(), "PNG", file);
    assert.equal(png.readUInt32BE(16), size, `${file} width`);
    assert.equal(png.readUInt32BE(20), size, `${file} height`);
  }
});

test("the offline shell keeps every built file but the music, and never the API", () => {
  assert.deepEqual(shellFiles(["assets/app.js", "index.html", "sw.js", "music/comic.ogg", "og-image.png", "assets/a.woff2"]), ["/", "/assets/a.woff2", "/assets/app.js"]);
  const worker = read(join(staticDir, "sw.js"));
  const listed = JSON.parse(worker.slice(worker.indexOf("const FILES = ") + 14, worker.indexOf(";\n", worker.indexOf("const FILES = "))));
  assert.ok(listed.includes("/") && listed.some((item: string) => /^\/assets\/app\.js$/.test(item)) && listed.some((item: string) => item.endsWith(".css")));
  for (const path of listed.filter((item: string) => item !== "/")) assert.ok(existsSync(join(staticDir, path)), path);
  assert.match(worker, /!url\.pathname\.startsWith\("\/api\/"\)/);
  assert.match(worker, /const CACHE = "beelot-shell-[0-9a-f]{12}"/);
});

// WCAG relative luminance and contrast ratio.
function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5].map((index) => parseInt(hex.slice(index, index + 2), 16) / 255).map((value) => (value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}
const contrast = (a: string, b: string) => {
  const [light, dark] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (light + 0.05) / (dark + 0.05);
};

test("text keeps a contrast of at least 4.5:1 on the night colours and on honey", () => {
  const css = read("src/lib/design-system/tokens.css");
  const token = (name: string) => css.match(new RegExp(`--color-${name}: (#[0-9a-f]{6});`))![1];
  for (const background of ["night-900", "night-800", "night-700"]) {
    for (const text of ["ink", "muted", "faint", "honey-300", "honey-400", "mint-400", "coral-400", "violet-300", "violet-400"]) {
      assert.ok(contrast(token(text), token(background)) >= 4.5, `${text} on ${background}: ${contrast(token(text), token(background)).toFixed(2)}`);
    }
  }
  for (const honey of ["honey-300", "honey-400", "honey-500"]) assert.ok(contrast("#1b1203", token(honey)) >= 4.5, honey);
  assert.ok(contrast(token("card-red"), token("card")) >= 4.5, "red suits on the card");
  assert.ok(contrast(token("card-black"), token("card")) >= 4.5, "black suits on the card");
  assert.ok(contrast("#ffffff", token("violet-600")) >= 4.5, "white on violet");
  // The inks of the Swiss, Belgian and Spanish suits (US-220, US-235) on the ivory card, one by one.
  for (const ink of ["swiss-roses", "swiss-bells", "swiss-acorns", "swiss-shields", "suit-hearts", "suit-diamonds", "suit-coins", "suit-clubs", "suit-swords"]) {
    assert.ok(contrast(token(ink), token("card")) >= 4.5, `${ink} on the card: ${contrast(token(ink), token("card")).toFixed(2)}`);
  }
});

test("the round result's panel is opaque, so the last trick behind it does not show through its text", () => {
  const style = read("src/table/RoundResult.svelte").match(/<style>([\s\S]*?)<\/style>/)![1];
  const background = style.match(/\.result\s*\{[^}]*?background:\s*([^;]+);/)![1];
  assert.doesNotMatch(background, /\/\s*0?\.\d+|rgba|transparent/, `the background is ${background}`);
});
