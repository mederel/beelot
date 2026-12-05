// The contract check of a pull request (.github/scripts/contract-diff.mjs, US-256): what a difference between the contract
// files of the base and of the pull request is, and what the title must say about it.
const test = require("node:test");
const assert = require("node:assert/strict");
const path = require("node:path");
const fs = require("node:fs");
const os = require("node:os");
const { spawnSync } = require("node:child_process");

const script = path.join(__dirname, "../../../.github/scripts/contract-diff.mjs");
const load = () => import(script);

const snapshot = { phase: "bidding", players: [{ name: "Ana", seat: 0, hand: ["AS", "7H"] }], trick: null, score: { us: 0, them: 0 } };
const config = (variables) => ({ variables });
const variable = (kind, def = null) => ({ kind, default: def });

test("a snapshot that is the same, or has other values, is unchanged", async () => {
  const { compareSnapshot } = await load();
  const other = { ...snapshot, phase: "playing", players: [{ name: "Luc", seat: 3, hand: [] }], score: { us: 80, them: 20 } };
  assert.deepEqual(compareSnapshot(snapshot, snapshot, "s"), { breaking: [], additive: [] });
  assert.deepEqual(compareSnapshot(snapshot, other, "s"), { breaking: [], additive: [] });
});

test("a removed key is breaking, a new key is additive, at any depth and in the items of an array", async () => {
  const { compareSnapshot } = await load();
  const without = structuredClone(snapshot);
  delete without.score.them;
  assert.deepEqual(compareSnapshot(snapshot, without, "s").breaking, ["s.score.them: removed"]);
  assert.deepEqual(compareSnapshot(without, snapshot, "s").additive, ["s.score.them: added"]);
  const renamed = structuredClone(snapshot);
  renamed.players[0].place = renamed.players[0].seat;
  delete renamed.players[0].seat;
  const report = compareSnapshot(snapshot, renamed, "s");
  assert.deepEqual(report.breaking, ["s.players[].seat: removed"]);
  assert.deepEqual(report.additive, ["s.players[].place: added"]);
});

test("a retyped value is breaking, and a null says nothing about the type", async () => {
  const { compareSnapshot } = await load();
  const retyped = structuredClone(snapshot);
  retyped.players[0].seat = "north";
  assert.deepEqual(compareSnapshot(snapshot, retyped, "s").breaking, ["s.players[].seat: type number became string"]);
  const known = { ...snapshot, trick: { cards: [] } };
  assert.deepEqual(compareSnapshot(snapshot, known, "s"), { breaking: [], additive: [] });
  assert.deepEqual(compareSnapshot(known, snapshot, "s"), { breaking: [], additive: [] });
});

test("an array that was empty gives no shape, and the items of the other examples are merged", async () => {
  const { compareSnapshot } = await load();
  const empty = { ...snapshot, players: [] };
  assert.deepEqual(compareSnapshot(empty, snapshot, "s"), { breaking: [], additive: [] });
  const two = {
    ...snapshot,
    players: [
      { name: "Ana", seat: 0, hand: [] },
      { name: "Luc", seat: 1, hand: [], bot: true }
    ]
  };
  const one = { ...snapshot, players: [{ name: "Ana", seat: 0, hand: [] }] };
  assert.deepEqual(compareSnapshot(two, one, "s").breaking, ["s.players[].bot: removed"]);
});

test("a configuration variable removed, retyped or with another default is breaking, a new one is additive", async () => {
  const { compareConfig } = await load();
  const base = config({ A: variable("text", "x"), B: variable("flag", false), C: variable("text") });
  assert.deepEqual(compareConfig(base, base), { breaking: [], additive: [] });
  const report = compareConfig(base, config({ A: variable("text", "y"), B: variable("text", false), D: variable("text") }));
  assert.deepEqual(report.breaking, ['A: default "x" became "y"', "B: kind flag became text", "C: removed"]);
  assert.deepEqual(report.additive, ["D: added"]);
});

test("the bump a title asks for follows next-version.sh", async () => {
  const { bumpOf } = await load();
  assert.equal(bumpOf("feat!: remove the old API"), "major");
  assert.equal(bumpOf("fix(deps)!: update"), "major");
  assert.equal(bumpOf("feat(table): add a seat"), "minor");
  assert.equal(bumpOf("fix: keep bids readable"), "patch");
  assert.equal(bumpOf("chore(deps): update"), "patch");
});

test("the title must say what the difference is", async () => {
  const { judge } = await load();
  const breaking = { breaking: ["s.a: removed"], additive: ["s.b: added"] };
  const additive = { breaking: [], additive: ["s.b: added"] };
  const none = { breaking: [], additive: [] };
  assert.equal(judge(breaking, "feat: x").length, 1);
  assert.equal(judge(breaking, "fix: x").length, 1);
  assert.deepEqual(judge(breaking, "feat!: x"), []);
  assert.equal(judge(additive, "fix: x").length, 1);
  assert.equal(judge(additive, "docs: x").length, 1);
  assert.deepEqual(judge(additive, "feat: x"), []);
  assert.deepEqual(judge(additive, "fix!: x"), []);
  assert.deepEqual(judge(none, "fix: x"), []);
  assert.deepEqual(judge(breaking, "fix: x", ["contract-ok"]), []);
});

function directory(files) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "contract-diff-"));
  for (const [name, value] of Object.entries(files)) fs.writeFileSync(path.join(dir, name), JSON.stringify(value));
  return dir;
}

function run(oldFiles, newFiles, ...args) {
  const result = spawnSync("node", [script, directory(oldFiles), directory(newFiles), ...args], { encoding: "utf8" });
  return { status: result.status, out: result.stdout };
}

test("the script compares two folders and exits 1 when the title is not enough", () => {
  const files = { "lobby.json": snapshot, "config.json": config({ A: variable("text", "x") }) };
  const same = run(files, files, "--title", "fix: x");
  assert.equal(same.status, 0);
  assert.match(same.out, /the contract is unchanged/);

  const removed = run(files, { "config.json": files["config.json"] }, "--title", "feat: x");
  assert.equal(removed.status, 1);
  assert.match(removed.out, /breaking: lobby.json: removed/);
  assert.match(removed.out, /::error title=Contract::.*"!"/);

  const added = run({}, files, "--title", "fix: x");
  assert.equal(added.status, 1);
  assert.match(added.out, /additive: config.json: added/);

  const feat = run({}, files, "--title", "feat: x");
  assert.equal(feat.status, 0);

  const withoutTitle = run(files, { "config.json": files["config.json"] });
  assert.equal(withoutTitle.status, 0, "without a title, the script only reports");

  const reviewed = run(files, { "config.json": files["config.json"] }, "--title", "fix: x", "--labels", "bug\ncontract-ok");
  assert.equal(reviewed.status, 0);
  assert.match(reviewed.out, /::notice title=Contract::/);
});

test("the contract files of the repository compare to themselves as unchanged", () => {
  const dir = path.join(__dirname, "../tests/contract");
  const result = spawnSync("node", [script, dir, dir, "--title", "fix: x"], { encoding: "utf8" });
  assert.equal(result.status, 0, result.stdout);
  assert.match(result.stdout, /the contract is unchanged/);
});
