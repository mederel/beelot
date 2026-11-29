// Coiffeur's slate (US-221): a row a cell with its multiplier and each team's score or a dash, the cell just filled
// marked, and the totals.
import assert from "node:assert/strict";
import { flushSync, mount, unmount } from "svelte";
import { test } from "vitest";
import type { CoiffeurSlate as Slate } from "$lib/api/types";
import { formatNumber } from "$lib/i18n/i18n.svelte";
import CoiffeurSlate from "../../src/table/CoiffeurSlate.svelte";

test("the slate shows each cell's scores, dashes for open cells, the cell just filled and the totals", () => {
  const cells: (number | null)[][] = [Array(10).fill(null), Array(10).fill(null)];
  cells[0][6] = 1099;
  cells[1][9] = 2570;
  const slate: Slate = { cells: cells as Slate["cells"], totals: [1099, 2570], deals: 2, ofDeals: 20 };
  const target = document.createElement("div");
  document.body.append(target);
  const app = mount(CoiffeurSlate, { target, props: { slate, last: { team: 1, cell: "JOKER2" }, teams: ["Us", "Them"] } });
  flushSync();
  const rows = [...target.querySelectorAll("tbody tr")];
  assert.equal(rows.length, 10);
  const cellsOf = (row: Element) => [...row.querySelectorAll("td")].map((cell) => cell.textContent?.trim());
  assert.deepEqual(cellsOf(rows[6]).slice(-2), [formatNumber(1099), "–"]);
  assert.deepEqual(cellsOf(rows[9]).slice(-2), ["–", formatNumber(2570)]);
  assert.ok(rows[9].querySelectorAll("td")[1].hasAttribute("data-just"));
  assert.equal(target.querySelectorAll("[data-just]").length, 1);
  assert.deepEqual(
    [...target.querySelectorAll("tfoot td")].map((cell) => cell.textContent?.trim()),
    [formatNumber(1099), formatNumber(2570)]
  );
  assert.deepEqual([...target.querySelectorAll("thead th")].map((cell) => cell.textContent?.trim()).slice(-2), ["Us", "Them"]);
  unmount(app);
});
