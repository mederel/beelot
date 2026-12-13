// A bot that passed and is asked again must be seen answering again (#636): its pass is announced afresh (thinking dots,
// a call that flies in, the pass sound) instead of the old pass staying on its seat as if it had not been asked.
import { expect, test } from "./fixtures";
import { fixture, serveApi, type Snapshot, TABLE_ID } from "./mock";

const call = (playerName: string, text: string, code: object) => ({ playerName, call: text, callCode: code });
const pass = (playerName: string) => call(playerName, "Pass", { code: "call-pass", params: {} });
const bid = (playerName: string, value: string, trump: string) => call(playerName, `${value} ${trump}`, { code: "call-bid", params: { trump: trump.toUpperCase(), value } });

/** The latest call of each player, as the table sends it beside the whole auction. */
function withAuction(table: Snapshot, auction: ReturnType<typeof call>[], playerTurn: boolean): Snapshot {
  const latest = new Map(auction.map((entry) => [entry.playerName, entry]));
  const names = table.table.seats.map((seat: { name: string }) => seat.name);
  const calls = names.filter((name: string) => latest.has(name)).map((name: string) => ({ ...latest.get(name)!, active: false }));
  // The highest bid is the last one made in the auction.
  const top = [...auction].reverse().find((entry) => entry.callCode.code === "call-bid")!;
  const { value, trump } = (top.callCode as { params: { value: string; trump: string } }).params;
  const highest = { highestBid: Number(value), highestBidSuit: trump, highestBidder: top.playerName, coincheAllowed: false };
  return { ...table, bidding: { ...table.bidding, ...highest, auction, calls, playerTurn, activePlayer: playerTurn ? "You" : "Camille" } };
}

test("a bot that passed before and passes again is announced again", async ({ page }) => {
  const base = fixture("contree_bidding");
  // You pass, Camille passes, Luc bids 80 and Manon 90: the player is asked.
  const opening = [pass("You"), pass("Camille"), bid("Luc", "80", "Hearts"), bid("Manon", "90", "Spades")];
  // The player bids 100; Camille, who passed before, is asked again and passes again.
  const afterBid = [...opening, bid("You", "100", "Clubs"), pass("Camille")];
  let current = withAuction(base, opening, true);
  const answer = withAuction(base, afterBid, true);

  await serveApi(page, { table: base });
  await page.route(
    (url) => url.pathname === `/api/tables/${TABLE_ID}`,
    (route) => route.fulfill({ json: current })
  );
  await page.route(
    (url) => url.pathname === `/api/tables/${TABLE_ID}/actions`,
    (route) => {
      current = answer;
      return route.fulfill({ json: answer });
    }
  );
  await page.addInitScript(() => {
    // The calls that appear on Camille's seat, counted by the page itself.
    const w = window as unknown as { arrivals: number };
    w.arrivals = 0;
    new MutationObserver((records) => {
      for (const record of records)
        for (const node of record.addedNodes) {
          if (!(node instanceof HTMLElement)) continue;
          // A call may arrive alone or inside a larger piece of the table.
          const calls = [...(node.matches(".call") ? [node] : []), ...node.querySelectorAll(".call")];
          w.arrivals += calls.filter((item) => item.closest(".seat")?.textContent?.includes("Camille")).length;
        }
    }).observe(document, { childList: true, subtree: true });
  });
  await page.goto(`/play/bot/bidding/${TABLE_ID}`, { waitUntil: "networkidle" });
  await expect(page.locator("section.auction")).toBeVisible();
  const before = await page.evaluate(() => (window as unknown as { arrivals: number }).arrivals);

  // 100 Clubs, from the panel's value and suit.
  await page.locator("input[name=auction-value][value='100']").check({ force: true });
  await page.locator("input[name=auction-suit][value=CLUBS]").check({ force: true });
  await page.locator(".auction button.bid").click();

  await expect
    .poll(() => page.evaluate(() => (window as unknown as { arrivals: number }).arrivals), { message: "Camille's second pass is drawn on her seat" })
    .toBeGreaterThan(before);
});
