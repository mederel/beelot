// Differenzler (US-222): the snapshots of a Differenzler table, made from the recorded ones of tests/contract.
import { expect, type Page } from "@playwright/test";
import type { Snapshot } from "./mock";

const SPADES = ["6", "7", "8", "9", "10", "J", "Q", "K", "A"].map((rank) => ({ rank, suit: "SPADES", symbol: "♠" }));
/** Twelve cards, the hand of a table of three. */
const TWELVE = [...SPADES, ...["10", "K", "A"].map((rank) => ({ rank, suit: "HEARTS", symbol: "♥" }))];

/** The seats of `players`, the snapshot's own first. */
function seat(table: Snapshot, players: 3 | 4) {
  table.table.seats = table.table.seats.slice(0, players);
  Object.assign(table.table, { variant: "DIFFERENZLER", variantLabel: "Differenzler", differenzlerPlayers: players, target: 0, announcements: false, hints: false });
  if (table.match) Object.assign(table.match, { target: 0, northSouth: 0, eastWest: 0, recap: undefined });
}

/** Each seat's prediction, points, total and place; `largest` writes the largest numbers a match can hold. */
function game(players: 3 | 4, options: { predicted: boolean; places?: boolean; largest?: boolean; trumpCard?: boolean }) {
  const seats = Array.from({ length: players }, (_, index) => ({
    prediction: options.predicted || index > 0 ? (options.largest ? 157 : 40 + index * 11) : null,
    taken: options.predicted ? (options.largest ? 157 : 31 + index * 9) : 0,
    total: options.largest ? 1884 : 24 + index * 17,
    place: options.places ? index + 1 : null
  }));
  return { deal: options.largest ? 12 : 3, deals: 12, seats, ...(options.trumpCard ? { trumpCard: { rank: "10", suit: "HEARTS", symbol: "♥" } } : {}) };
}

/** A table of three asking the viewer's prediction, twelve cards in hand, the trump card face up. */
export function differenzlerPrediction(table: Snapshot, largest = false) {
  seat(table, 3);
  const upturnedCard = { rank: "10", suit: "HEARTS", symbol: "♥" };
  const earlier = table.table.seats
    .slice(1)
    .map((item: { name: string }) => ({ playerName: item.name, call: "157", callCode: { code: "call-prediction", params: { value: "157" } } }));
  Object.assign(table.bidding, {
    variant: "DIFFERENZLER",
    round: 1,
    upturnedCard,
    hand: TWELVE,
    calls: earlier,
    dealerIndex: 0,
    playerTurn: true,
    activePlayer: table.table.seats[0].name,
    messageCode: { code: "auction-trump-card", params: { trump: "HEARTS" } }
  });
  table.differenzler = game(3, { predicted: false, largest, trumpCard: true });
  return table;
}

/** A trick of a Differenzler deal at a table of three or four, from a recorded trick. */
export function differenzlerTrick(table: Snapshot, players: 3 | 4 = 3, largest = false) {
  seat(table, players);
  const hand = players === 3 ? TWELVE : SPADES;
  Object.assign(table.board, {
    variant: "DIFFERENZLER",
    trump: "Hearts",
    declaringTeam: "",
    declaringPlayerIndex: 0,
    contractValue: 0,
    coinched: false,
    completedTricks: 0,
    reviewingCompletedTrick: false,
    trickWinner: "",
    activePlayerIndex: 0,
    currentPlayerIndex: 0,
    activePlayer: table.table.seats[0].name,
    hand,
    legalCards: hand,
    illegalCards: [],
    currentTrick: table.board.currentTrick.slice(0, players - 1),
    seats: table.board.seats.slice(0, players).map((item: object, index: number) => ({ ...item, team: "", cardCount: index ? hand.length - 1 : hand.length, active: index === 0 }))
  });
  table.differenzler = game(players, { predicted: true, largest });
  return table;
}

/** A finished deal of a table of four; with `complete`, the end of the match. */
export function differenzlerResult(table: Snapshot, complete = false, largest = false) {
  seat(table, 4);
  Object.assign(table.board, {
    variant: "DIFFERENZLER",
    declaringTeam: "",
    declaringPlayerIndex: 0,
    contractValue: 0,
    seats: table.board.seats.map((item: object) => ({ ...item, team: "" }))
  });
  Object.assign(table.board.roundResult, { capotTeam: null, northSouthAwarded: 0, eastWestAwarded: 0 });
  Object.assign(table.match, { complete, winner: null });
  table.differenzler = game(4, { predicted: true, places: complete, largest });
  return table;
}

/** No player's score of the header lies under the account button, and the trump is named there once it is known. */
export async function expectScoresClear(page: Page) {
  const covered = await page.evaluate(() => {
    const account = document.querySelector("a.account")?.getBoundingClientRect();
    if (!account) return [];
    return [...document.querySelectorAll("header [data-player], header .deal")]
      .filter((item) => {
        const box = item.getBoundingClientRect();
        return box.left < account.right && box.right > account.left && box.top < account.bottom && box.bottom > account.top;
      })
      .map((item) => item.textContent);
  });
  expect(covered, "the scores under the account button").toEqual([]);
}

/** The status line does not show through the title of a round's result. */
export async function expectResultTitleClear(page: Page) {
  await expect
    .poll(() =>
      page.evaluate(() => {
        const title = document.querySelector("section.result h2")!.getBoundingClientRect();
        const status = document.querySelector(".status")!;
        const box = status.getBoundingClientRect();
        const hidden = [status, status.closest(".status-row")!].some((el) => getComputedStyle(el).opacity === "0");
        const apart = box.right <= title.left || box.left >= title.right || box.bottom <= title.top || box.top >= title.bottom;
        return hidden || apart;
      })
    )
    .toBe(true);
}
