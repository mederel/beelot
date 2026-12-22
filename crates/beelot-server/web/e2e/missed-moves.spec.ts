// The moves missed during a gap (US-272): the live link of a table breaks, the player plays from another device meanwhile,
// and when the page is back it reads the table again, keeps it and says how many moves it missed. Two people sit at the
// table: the player and a friend who joins by the invitation code; the bots fill the other seats.
import { expect, test } from "./fixtures";

test("the page says how many moves it missed while its link was down, and keeps the table", async ({ page, request }) => {
  const base = process.env.BEELOT_URL ?? "http://localhost:8080";
  // The server limits the requests of each client address: this test is a client of its own, as the page's are (fixtures.ts).
  const client = `10.${Math.floor(Math.random() * 250)}.${Math.floor(Math.random() * 250)}.${Math.floor(Math.random() * 250)}`;
  const headers = (token?: string) => ({ "X-Forwarded-For": client, ...(token ? { Authorization: `Bearer ${token}` } : {}) });
  const post = (url: string, data: unknown, token?: string) => request.post(url, { headers: headers(token), data });
  const snapshotOf = async (tableId: string, token: string) => (await request.get(`${base}/api/tables/${tableId}`, { headers: headers(token) })).json();

  // The player creates a private table; a friend joins it by its code, and both are ready.
  const created = await (await post(`${base}/api/tables`, { kind: "PRIVATE", variant: "CLASSIC", playerName: "Ana", target: 1000, difficulty: "RELAXED" })).json();
  const { tableId, playerToken } = created;
  const joined = await post(`${base}/api/tables/join`, { code: created.code, playerName: "Ben" });
  expect(joined.ok()).toBeTruthy();
  const friendToken = (await joined.json()).playerToken;
  for (const token of [playerToken, friendToken]) {
    expect((await post(`${base}/api/tables/${tableId}/actions`, { type: "ready", ready: true }, token)).ok()).toBeTruthy();
  }
  expect((await post(`${base}/api/tables/${tableId}/actions`, { type: "start", fillWithBots: true }, playerToken)).ok()).toBeTruthy();

  // The player's tab holds the table's token, as it does after creating the table. The event stream of the table fails
  // while the flag is set; the page's own retries take it back once it is lifted.
  let linkDown = true;
  await page.route(/\/api\/tables\/[^/]+\/events/, (route) => (linkDown ? route.abort() : route.continue()));
  await page.addInitScript(
    ([id, token]) => {
      try {
        sessionStorage.setItem("beelot.table-tokens", JSON.stringify({ [id]: token }));
      } catch {
        /* storage is blocked */
      }
    },
    [tableId, playerToken]
  );

  // Wait until it is the player's turn to act: the friend passes or plays a card whenever it is theirs.
  let turn = false;
  for (let i = 0; i < 150 && !turn; i++) {
    const mine = await snapshotOf(tableId, playerToken);
    turn = Boolean(mine.bidding?.playerTurn || mine.board?.legalCards?.length);
    if (!turn) {
      const theirs = await snapshotOf(tableId, friendToken);
      if (theirs.bidding?.playerTurn) await post(`${base}/api/tables/${tableId}/actions`, { type: "pass" }, friendToken);
      else if (theirs.board?.legalCards?.length) {
        const card = theirs.board.legalCards[0];
        await post(`${base}/api/tables/${tableId}/actions`, { type: "card", rank: card.rank, suit: card.suit }, friendToken);
      }
      await new Promise((resolve) => setTimeout(resolve, 300));
    }
  }
  expect(turn, "the player's turn comes").toBeTruthy();

  await page.goto(`/online/private/table/${tableId}`, { waitUntil: "networkidle" });
  await expect(page.getByRole("button", { name: "Menu" }).first()).toBeAttached({ timeout: 15000 });

  // While the link is down, the player plays from another device: a pass in the auction, else their first legal card.
  const before = await snapshotOf(tableId, playerToken);
  const move = before.bidding?.playerTurn ? { type: "pass" } : { type: "card", rank: before.board.legalCards[0].rank, suit: before.board.legalCards[0].suit };
  const acted = await post(`${base}/api/tables/${tableId}/actions`, move, playerToken);
  expect(acted.ok()).toBeTruthy();
  expect((await acted.json()).moves).toBeGreaterThan(before.moves);
  // The gap lasts past the three seconds after which the page counts it as a drop.
  await page.waitForTimeout(4000);

  // The link is back: the page reads the table again, keeps it, and says what it missed.
  linkDown = false;
  await expect(page.getByText(/You missed \d+ moves?/)).toBeVisible({ timeout: 15000 });
  await expect(page.getByText("Ben").first()).toBeAttached();
});
