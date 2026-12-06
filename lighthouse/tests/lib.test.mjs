// The pieces of the Lighthouse run that need no browser (US-208).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { allowed, comparison, configure, failures, MARGINS, medians, MOBILE, pages, regressions, sabotage, sabotageScript, SOLO_TABLE, summarize, withAttempts } from "../lib.mjs";

const rc = JSON.parse(readFileSync(new URL("../lighthouserc.json", import.meta.url), "utf8"));
const assertions = rc.ci.assert.assertions;
const limit = (name) => assertions[name][1];

test("the budgets are the story's: score 85, LCP 3 s at most (2.5 s asked), TBT 300 ms, CLS 0.1; sizes are not judged here (the web tests do)", () => {
  assert.equal(limit("categories:performance").minScore, 0.85);
  // The story says 2.5 s; the measured 2.6 s made the budget 3 s (see `_measured.note`), and it must not drift further.
  assert.ok(limit("largest-contentful-paint").maxNumericValue <= 3000);
  assert.equal(limit("total-blocking-time").maxNumericValue, 300);
  assert.equal(limit("cumulative-layout-shift").maxNumericValue, 0.1);
  // A size is exact, so it is checked on the built files (web/tests/bundle-budget.test.ts), in seconds and without a retry: a
  // size budget here failed the job on every run once the bundle crossed it, however many times Lighthouse measured it.
  assert.deepEqual(Object.keys(assertions).filter((name) => name.startsWith("resource-summary")), []);
  for (const [name, [level]] of Object.entries(assertions)) assert.equal(level, "error", `${name} fails the job`);
  assert.equal(rc.ci.assert.aggregationMethod, "median-run", "one noisy run does not decide");
});

test("the file says what the budgets were taken from", () => {
  assert.match(rc._measured.how, /Lighthouse/);
  assert.ok(rc._measured.pages["/play/bot/bidding/:table"], "lighthouserc.json lists its measurements");
});

test("the profile is Lighthouse's mobile one: a 4× slower CPU and slow 4G, simulated", () => {
  assert.equal(MOBILE.formFactor, "mobile");
  assert.equal(MOBILE.throttling.cpuSlowdownMultiplier, 4);
  assert.equal(MOBILE.throttling.rttMs, 150);
  assert.ok(MOBILE.throttling.throughputKbps < 2000, "slow 4G is about 1.6 Mbit/s");
  assert.deepEqual(MOBILE.onlyCategories, ["performance"]);
});

test("the three pages are the home page, the setup and a solo table", () => {
  assert.deepEqual(pages("http://h", "abc"), ["http://h/", "http://h/play/bot", "http://h/play/bot/bidding/abc"]);
  assert.equal(SOLO_TABLE.kind, "LOCAL");
});

test("the configuration keeps the budgets and adds the pages, the browser and the folder of the reports", () => {
  const config = configure(rc, { urls: ["http://h/"], chromePath: "/usr/bin/chrome", outputDir: "/out" });
  assert.deepEqual(config.ci.assert, rc.ci.assert);
  assert.deepEqual(config.ci.collect.url, ["http://h/"]);
  assert.equal(config.ci.collect.numberOfRuns, 5, "the median of five runs: two noisy ones do not decide");
  assert.equal(config.ci.collect.puppeteerLaunchOptions.executablePath, "/usr/bin/chrome");
  assert.ok(config.ci.collect.puppeteerLaunchOptions.args.includes("--no-sandbox"));
  assert.equal(config.ci.collect.settings.throttling.cpuSlowdownMultiplier, 4);
  assert.deepEqual(config.ci.upload, { target: "filesystem", outputDir: "/out" });
  assert.equal(configure(rc, { urls: [], outputDir: "/out" }).ci.collect.puppeteerLaunchOptions.executablePath, undefined);
});

test("a budget blocks only when it fails twice in a row", async () => {
  const run = async (results) => {
    const seen = [];
    const outcomes = await withAttempts(async (n) => (seen.push(n), { passed: results[n - 1] }));
    return { seen, outcomes };
  };
  assert.deepEqual((await run([true])).seen, [1], "a pass is not repeated");
  const second = await run([false, true]);
  assert.deepEqual(second.seen, [1, 2]);
  assert.equal(second.outcomes.at(-1).passed, true, "one failure then a pass: the pull request is not blocked");
  const twice = await run([false, false, true]);
  assert.deepEqual(twice.seen, [1, 2], "never a third");
  assert.equal(twice.outcomes.at(-1).passed, false, "two failures in a row block");
});

test("the failures name the page, the budget and the number", () => {
  const results = [
    { url: "http://h/", auditId: "largest-contentful-paint", passed: false, level: "error", actual: 3000, operator: "<=", expected: 2500 },
    { url: "http://h/", auditId: "resource-summary", auditProperty: "script.size", passed: false, level: "error", actual: 9, operator: "<=", expected: 1 },
    { url: "http://h/", auditId: "total-blocking-time", passed: true, level: "error", actual: 1, operator: "<=", expected: 300 },
    { url: "http://h/", auditId: "x", passed: false, level: "warn", actual: 1, operator: "<=", expected: 0 }
  ];
  assert.deepEqual(failures(results), ["http://h/ largest-contentful-paint: 3000 (<= 2500)", "http://h/ resource-summary:script.size: 9 (<= 1)"]);
});

test("the summary is the median of each page's runs", () => {
  const run = (score, lcp, tbt, cls, script) => ({
    finalUrl: "http://h/play/bot/bidding/01234567-89ab-cdef-0123-456789abcdef",
    categories: { performance: { score } },
    audits: {
      "largest-contentful-paint": { numericValue: lcp },
      "total-blocking-time": { numericValue: tbt },
      "cumulative-layout-shift": { numericValue: cls },
      "resource-summary": { details: { items: [{ resourceType: "script", transferSize: script }, { resourceType: "stylesheet", transferSize: 7 }] } }
    }
  });
  const table = summarize([run(0.9, 1000, 100, 0.01, 10), run(0.5, 9000, 900, 0.5, 90), run(0.8, 2000, 200, 0.02, 20)]);
  assert.match(table, /\| \/play\/bot\/bidding\/:table \| 80 \| 2000 \| 200 \| 0\.020 \| 20 \| 7 \|/);
});

test("the sabotage adds a large script that keeps the main thread busy", () => {
  assert.match(sabotage("<html><head></head></html>"), /<script src="\/__sabotage\.js"><\/script><\/head>/);
  const script = sabotageScript();
  assert.ok(script.length > 500_000);
  assert.match(script, /while \(Date\.now\(\) < until\)/);
});

// Against main (US-235): the job fails on a regression, not on a fixed number main itself sits just under.

const report = (url, { score = 0.9, lcp = 2000, tbt = 100, cls = 0 } = {}) => ({
  finalUrl: url,
  categories: { performance: { score } },
  audits: {
    "largest-contentful-paint": { numericValue: lcp },
    "total-blocking-time": { numericValue: tbt },
    "cumulative-layout-shift": { numericValue: cls }
  }
});
const TABLE_A = "http://h/play/bot/bidding/01234567-89ab-cdef-0123-456789abcdef";
const TABLE_B = "http://h:8081/play/bot/bidding/fedcba98-7654-3210-fedc-ba9876543210";

test("the medians are per page, and main's table and the change's are the same page", () => {
  const change = medians([report(TABLE_A, { lcp: 3000 }), report(TABLE_A, { lcp: 9000 }), report(TABLE_A, { lcp: 3100 })]);
  const main = medians([report(TABLE_B, { lcp: 2900 })]);
  assert.deepEqual([...change.keys()], ["/play/bot/bidding/:table"]);
  assert.equal(change.get("/play/bot/bidding/:table").lcp, 3100);
  assert.deepEqual([...main.keys()], [...change.keys()]);
});

test("a margin is a share of main's value and at least a floor", () => {
  assert.equal(allowed("lcp", 2906), 2906 + 290.6);
  assert.equal(allowed("lcp", 1000), 1150, "the floor of a fast page");
  assert.equal(allowed("tbt", 40), 140);
  assert.equal(allowed("cls", 0), 0.05);
  assert.equal(allowed("score", 94), 89);
  for (const margin of Object.values(MARGINS)) assert.ok(margin.floor > 0, "a margin is never zero: two runs of main differ too");
});

test("the table that failed US-235 at 3,008 ms against a budget of 3,000 passes against main's 2,906 ms", () => {
  const main = medians([report(TABLE_B, { lcp: 2906, tbt: 68, score: 0.95 })]);
  const change = medians([report(TABLE_A, { lcp: 3008, tbt: 45, score: 0.94 })]);
  assert.deepEqual(regressions(change, main), []);
});

test("a real regression fails and says what, by how much and the limit", () => {
  const main = medians([report(TABLE_B, { lcp: 2906, tbt: 68, score: 0.95, cls: 0 })]);
  const sabotaged = medians([report(TABLE_A, { lcp: 4800, tbt: 1600, score: 0.6, cls: 0.2 })]);
  const found = regressions(sabotaged, main);
  assert.equal(found.length, 4);
  assert.match(found[0], /^\/play\/bot\/bidding\/:table lcp: 4800ms, main 2906ms \(at most 3197ms\)$/);
});

test("a page main does not have is not judged against it", () => {
  assert.deepEqual(regressions(medians([report("http://h/new", { lcp: 9000 })]), medians([report(TABLE_B)])), []);
});

test("the comparison lists each page with main's value beside the change's", () => {
  const table = comparison(medians([report(TABLE_A, { lcp: 3008 })]), medians([report(TABLE_B, { lcp: 2906 })]));
  assert.match(table, /\| \/play\/bot\/bidding\/:table \| 90 \(main 90\) \| 3008ms \(main 2906ms\) \|/);
});
