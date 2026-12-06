// Lighthouse CI against the built page served by a running Beelot server (US-208).
//
//   node run.mjs                 the home page, the setup sheet and a solo table, measured and judged
//   node run.mjs --sabotage      the same through a proxy that adds a large script: it must FAIL, and the exit is 0 only then
//
// The server is at BEELOT_URL (default http://localhost:8080); the browser is CHROME_PATH (default: Lighthouse CI finds Chrome).
// With BEELOT_BASELINE_URL, a server of the same binary serving main's built page, the job measures main's pages and the change's
// in turn and fails only on a regression: a timing worse than main's by more than its margin (lib.mjs, MARGINS); the budgets of
// lighthouserc.json are then reported, not enforced. Without it, the budgets decide. Either blocks only when it fails twice in a
// row. The reports are in reports/change and reports/main; the medians are printed, and written to the job's summary.
import { spawn } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { createServer, request } from "node:http";
import { gunzipSync } from "node:zlib";
import { fileURLToPath } from "node:url";
import { comparison, configure, failures, medians, pages, readJson, regressions, sabotage, sabotageScript, SOLO_TABLE, summarize, withAttempts } from "./lib.mjs";

const here = (path) => fileURLToPath(new URL(path, import.meta.url));
const server = (process.env.BEELOT_URL ?? "http://localhost:8080").replace(/\/$/, "");
const baseline = process.env.BEELOT_BASELINE_URL?.replace(/\/$/, "") || null;
const sabotaged = process.argv.includes("--sabotage");
const work = here(".lighthouseci");
const reportsDir = here("reports");
const PROXY_PORT = 8099;

/** A solo table of the server, as the setup sheet makes one: its id and the token of the player who sits at it. */
async function makeTable(at) {
  const response = await fetch(`${at}/api/tables`, {
    method: "POST",
    headers: { "Content-Type": "application/json", "X-Forwarded-For": "10.208.0.1" },
    body: JSON.stringify(SOLO_TABLE)
  });
  if (!response.ok) throw new Error(`the server refused to make a solo table: ${response.status} ${await response.text()}`);
  return response.json();
}

/** The server behind a proxy that adds a large, slow script to every page: the regression the budgets must refuse. */
function sabotageProxy() {
  const target = new URL(server);
  const proxy = createServer((req, res) => {
    if (req.url === "/__sabotage.js") {
      res.writeHead(200, { "Content-Type": "text/javascript" }).end(sabotageScript());
      return;
    }
    const upstream = request(
      { host: target.hostname, port: target.port, path: req.url, method: req.method, headers: { ...req.headers, host: target.host, "accept-encoding": "identity" } },
      (answer) => {
        if (!String(answer.headers["content-type"]).includes("text/html")) {
          res.writeHead(answer.statusCode, answer.headers);
          answer.pipe(res);
          return;
        }
        const chunks = [];
        answer.on("data", (chunk) => chunks.push(chunk));
        answer.on("end", () => {
          // The page is asked for as it is, but a server may compress it anyway.
          const sent = Buffer.concat(chunks);
          const html = answer.headers["content-encoding"] === "gzip" ? gunzipSync(sent) : sent;
          const body = Buffer.from(sabotage(html.toString("utf8")));
          const { "content-encoding": _encoding, ...headers } = answer.headers;
          res.writeHead(answer.statusCode, { ...headers, "content-length": body.length }).end(body);
        });
      }
    );
    req.pipe(upstream);
  });
  return new Promise((resolve) => proxy.listen(PROXY_PORT, "127.0.0.1", () => resolve(proxy)));
}

const lhci = (config) =>
  new Promise((resolve) => {
    const child = spawn(here("node_modules/.bin/lhci"), ["autorun", `--config=${config}`], { stdio: "inherit", env: process.env, cwd: here(".") });
    child.on("close", (code) => resolve(code ?? 1));
  });

const proxy = sabotaged ? await sabotageProxy() : null;
const rc = readJson(here("lighthouserc.json"));
rmSync(reportsDir, { recursive: true, force: true });

/** One Lighthouse CI run of the three pages of `target` (whose API is `api`): the reports, and the budgets that failed. */
async function measure(label, target, api) {
  const table = await makeTable(api);
  process.env.BEELOT_LH_TABLE_ID = table.tableId;
  process.env.BEELOT_LH_TABLE_TOKEN = table.playerToken;
  const outputDir = `${reportsDir}/${label}`;
  rmSync(work, { recursive: true, force: true });
  rmSync(outputDir, { recursive: true, force: true });
  mkdirSync(work, { recursive: true });
  const config = `${work}/rc.json`;
  writeFileSync(config, JSON.stringify(configure(rc, { urls: pages(target, table.tableId), chromePath: process.env.CHROME_PATH, outputDir })));
  console.log(`\n--- ${label} ---`);
  const code = await lhci(config);
  let broken = [];
  try {
    broken = failures(readJson(`${work}/assertion-results.json`));
  } catch {
    /* no assertion results: the run itself failed */
  }
  const reports = (existsSync(outputDir) ? readdirSync(outputDir) : [])
    .filter((name) => /\.report\.json$/.test(name))
    .map((name) => readJson(`${outputDir}/${name}`));
  return { code, broken, reports };
}

const target = sabotaged ? `http://127.0.0.1:${PROXY_PORT}` : server;
let last = null;
const outcomes = await withAttempts(
  async (attempt) => {
    console.log(`\n=== attempt ${attempt}${sabotaged ? " (sabotaged)" : ""}${baseline ? ", against main" : ""} ===`);
    const main = baseline ? await measure("main", baseline, baseline) : null;
    const change = await measure("change", target, server);
    last = { main, change };
    if (!main) return { passed: change.code === 0, broken: change.broken, code: change.code };
    if (change.reports.length === 0) return { passed: false, broken: [], code: change.code };
    const broken = regressions(medians(change.reports), medians(main.reports));
    if (change.broken.length > 0) console.log(`\nover the budgets of lighthouserc.json (reported, main decides):\n  ${change.broken.join("\n  ")}`);
    return { passed: broken.length === 0, broken, code: change.code };
  },
  // The sabotage must fail at once: a second attempt would only take more time.
  sabotaged ? 1 : 2
);
proxy?.close();

try {
  const summary = [summarize(last.change.reports)];
  if (last.main) summary.push(comparison(medians(last.change.reports), medians(last.main.reports)));
  const text = summary.join("\n\n");
  console.log(`\n${text}`);
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `### Lighthouse${sabotaged ? " (sabotaged)" : ""}\n\n${text}\n`);
} catch (error) {
  console.log(`no report to summarize: ${error.message}`);
}

const final = outcomes.at(-1);
const judged = baseline ? "main" : "the budgets";
if (sabotaged) {
  // The regression must have been refused by the judgement, not by a failure of the run itself.
  const refused = !final.passed && final.broken.length > 0;
  console.log(refused ? `\n${judged} refused the regression:\n  ${final.broken.join("\n  ")}` : `\n${judged} let the regression through`);
  process.exit(refused ? 0 : 1);
}
if (!final.passed) {
  console.log(`\nfailed ${outcomes.length} times in a row against ${judged}:\n  ${final.broken.join("\n  ") || `Lighthouse CI exited with ${final.code}`}`);
  process.exit(1);
}
if (outcomes.length > 1) console.log(`\npassed on the second attempt (the first: ${outcomes[0].broken.join("; ")})`);
