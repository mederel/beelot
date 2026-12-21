import { test } from "vitest";
import { callsAfterOwn } from "$lib/models/auction-sheet";
import assert from "node:assert/strict";
import { auctionSheet, BID_VALUES, doubleStep, highBidIndex, SUITS } from "$lib/models/auction-sheet";
import { pilottaCallCode, pilottaMultiplier } from "$lib/models/pilotta";

const contree = (extra) => ({
  variant: "CONTREE",
  round: 1,
  activePlayer: "You",
  playerTurn: true,
  complete: false,
  coincheAllowed: false,
  highestBid: 110,
  highestBidSuit: "HEARTS",
  highestBidder: "Luc",
  upturnedCard: null,
  auction: [
    { playerName: "You", call: "90 Hearts" },
    { playerName: "Camille", call: "Pass" },
    { playerName: "Luc", call: "110 Hearts" }
  ],
  ...extra
});
const classic = (extra) => ({
  variant: "CLASSIC",
  round: 1,
  activePlayer: "You",
  playerTurn: true,
  complete: false,
  coincheAllowed: false,
  highestBid: 0,
  highestBidSuit: "",
  highestBidder: "",
  upturnedCard: { rank: "K", suit: "HEARTS", symbol: "♥" },
  auction: [],
  ...extra
});

test("Contrée is the bid mode, Classic round 1 takes, round 2 chooses a suit", () => {
  assert.deepEqual([auctionSheet(contree(), {}).mode, auctionSheet(contree(), {}).title], ["bid", "Your call"]);
  const take = auctionSheet(classic(), {});
  assert.deepEqual([take.mode, take.title, take.titleSuit], ["take", "Take {0}?", "HEARTS"]);
  assert.deepEqual(take.take, { suit: "HEARTS", disabled: false });
  const suit = auctionSheet(classic({ round: 2 }), {});
  assert.deepEqual([suit.mode, suit.title, suit.take], ["suit", "Choose a trump suit", null]);
});

test("the history is the auction as it stands", () => {
  const bidding = contree();
  assert.deepEqual(auctionSheet(bidding, {}).history, bidding.auction);
  assert.deepEqual(auctionSheet(classic(), {}).history, []);
});

test("values at or below the standing bid are disabled with a reason", () => {
  const { values } = auctionSheet(contree(), {});
  assert.deepEqual(
    values.map((v) => v.value),
    BID_VALUES
  );
  assert.deepEqual(
    values.filter((v) => v.disabled).map((v) => v.value),
    [80, 90, 100, 110]
  );
  assert.equal(values[3].reason, "Bid more than {0}");
  assert.equal(values[3].reasonValue, 110);
  assert.equal(values[4].reason, null);
});

test("at 160 nothing can be bid and the reason says so", () => {
  const sheet = auctionSheet(contree({ highestBid: 160 }), {});
  assert.ok(sheet.values.every((v) => v.disabled));
  assert.equal(sheet.bid.disabled, true);
  assert.equal(sheet.bid.reason, "No higher bid is possible: pass or coinche");
});

test("the bid is the lowest legal value, with the first legal suit unless the player chose one", () => {
  assert.deepEqual(auctionSheet(contree(), {}).bid, { value: 120, suit: "CLUBS", disabled: false, reason: null });
  assert.equal(auctionSheet(contree(), { suit: "SPADES" }).bid.suit, "SPADES");
  assert.equal(auctionSheet(contree(), { suit: "ALL_TRUMPS" }).bid.suit, "CLUBS");
  assert.equal(auctionSheet(contree(), { suit: "ALL_TRUMPS", allTrumps: true }).bid.suit, "ALL_TRUMPS");
});

test("no-trumps and all-trumps are offered only in Contrée on a table that plays them", () => {
  assert.deepEqual(
    auctionSheet(contree(), {}).suits.map((s) => s.suit),
    SUITS
  );
  assert.deepEqual(
    auctionSheet(contree(), { allTrumps: true }).suits.map((s) => s.suit),
    [...SUITS, "NO_TRUMPS", "ALL_TRUMPS"]
  );
  assert.deepEqual(
    auctionSheet(classic({ round: 2 }), { allTrumps: true }).suits.map((s) => s.suit),
    SUITS
  );
});

test("the upturned suit cannot be chosen in round 2", () => {
  const { suits } = auctionSheet(classic({ round: 2 }), {});
  const hearts = suits.find((s) => s.suit === "HEARTS");
  assert.deepEqual([hearts.disabled, hearts.reason], [true, "That suit was passed on the first round"]);
  assert.ok(suits.filter((s) => s.suit !== "HEARTS").every((s) => !s.disabled && s.reason === null));
});

test("outside the player's turn everything is disabled and waits for the active player", () => {
  const sheet = auctionSheet(contree({ playerTurn: false, activePlayer: "Luc", coincheAllowed: true }), { allTrumps: true });
  assert.equal(sheet.enabled, false);
  assert.deepEqual([sheet.pass.disabled, sheet.pass.reason, sheet.pass.reasonValue], [true, "Waiting for {0}…", "Luc"]);
  assert.ok(sheet.values.every((v) => v.disabled && v.reason === null));
  assert.ok(sheet.suits.every((s) => s.disabled));
  assert.deepEqual([sheet.coinche.shown, sheet.coinche.disabled], [true, true]);
  assert.equal(sheet.bid.disabled, true);
  assert.equal(sheet.bid.reason, "Waiting for {0}…");
  const take = auctionSheet(classic({ playerTurn: false, activePlayer: "Camille" }), {});
  assert.deepEqual(take.take, { suit: "HEARTS", disabled: true });
});

test("a finished auction is disabled too", () => {
  assert.equal(auctionSheet(contree({ complete: true }), {}).enabled, false);
});

test("coinche is shown only when allowed", () => {
  assert.equal(auctionSheet(contree(), {}).coinche.shown, false);
  assert.deepEqual(auctionSheet(contree({ coincheAllowed: true }), {}).coinche, { shown: true, disabled: false, label: "Coinche" });
});

const bazar = (extra) => contree({ variant: "BAZAR_BLOT", highestBid: 10, auction: [], ...extra });

test("Bazar Blot bids 8 to 24 or kaput, in a suit or no trumps (US-216)", () => {
  const model = auctionSheet(bazar(), { allTrumps: true });
  assert.equal(model.mode, "bid");
  assert.deepEqual(
    model.values.map((item) => item.value),
    [...Array.from({ length: 17 }, (_, index) => index + 8), 25]
  );
  assert.equal(model.values.at(-1).label, "Kaput");
  assert.deepEqual(
    model.suits.map((item) => item.suit),
    [...SUITS, "NO_TRUMPS"]
  );
  assert.deepEqual(
    model.values.filter((item) => item.disabled).map((item) => item.value),
    [8, 9, 10]
  );
  assert.equal(model.bid.value, 11);
  assert.equal(model.coinche.label, "Contra");
});

test("after a kaput Bazar Blot offers no bid but contra", () => {
  const model = auctionSheet(bazar({ highestBid: 25, coincheAllowed: true }));
  assert.equal(model.bid.disabled, true);
  assert.equal(model.bid.reason, "No higher bid is possible: pass or say contra");
  assert.deepEqual(model.coinche, { shown: true, disabled: false, label: "Contra" });
});

test("after a contra the bidding team may only pass or say recontra", () => {
  const model = auctionSheet(bazar({ contra: true, recontraAllowed: true }));
  assert.ok(model.values.every((item) => item.disabled));
  assert.ok(model.suits.every((item) => item.disabled));
  assert.equal(model.bid.disabled, true);
  assert.equal(model.bid.reason, "After a contra nobody may bid: pass or say recontra");
  assert.deepEqual(model.recontra, { shown: true, disabled: false, label: "Recontra" });
  assert.equal(model.closed, true, "the panel hides the bids");
  assert.equal(auctionSheet(bazar()).closed, false);
  assert.equal(model.pass.disabled, false);
  assert.equal(auctionSheet(contree()).recontra.shown, false);
});

test("the snapshot is not changed", () => {
  const bidding = contree();
  const copy = JSON.parse(JSON.stringify(bidding));
  auctionSheet(bidding, { allTrumps: true, suit: "SPADES" });
  assert.deepEqual(bidding, copy);
});

// Bug fix: after the player's call the other calls are shown in the order they were made, clockwise from the player's left;
// the seats that spoke before the player are not shown again.
test("the calls to show after the player's own are the ones made after it, in order", () => {
  const auction = [
    { playerName: "Right", call: "Pass" },
    { playerName: "You", call: "Pass" },
    { playerName: "Left", call: "80 Hearts" },
    { playerName: "Partner", call: "Pass" }
  ];
  assert.deepEqual(
    callsAfterOwn(auction, "You").map((c) => c.playerName),
    ["Left", "Partner"]
  );
});

test("a second round shows the earlier seats' new calls after the player's, never before", () => {
  const auction = [
    { playerName: "Right", call: "Pass" },
    { playerName: "You", call: "Pass" },
    { playerName: "Left", call: "Pass" },
    { playerName: "Partner", call: "Pass" },
    { playerName: "Right", call: "Pass" },
    { playerName: "You", call: "90 Clubs" },
    { playerName: "Left", call: "Pass" },
    { playerName: "Partner", call: "Pass" },
    { playerName: "Right", call: "100 Clubs" }
  ];
  assert.deepEqual(
    callsAfterOwn(auction, "You").map((c) => c.playerName),
    ["Left", "Partner", "Right"]
  );
});

test("without a call of the player, or without a list, nothing is shown", () => {
  assert.deepEqual(callsAfterOwn([{ playerName: "Left", call: "Pass" }], "You"), []);
  assert.deepEqual(callsAfterOwn(undefined, "You"), []);
});

// Bela (US-218): the trump is named among six cards in one round, and the dealer may not say dalje.
const bela = (extra) => ({
  variant: "BELA",
  round: 1,
  activePlayer: "You",
  playerTurn: true,
  complete: false,
  coincheAllowed: false,
  highestBid: 0,
  upturnedCard: null,
  dealerIndex: 3,
  currentPlayerIndex: 0,
  auction: [],
  ...extra
});

test("a Bela auction offers the four suits and dalje, with no upturned card to refuse", () => {
  const sheet = auctionSheet(bela());
  assert.equal(sheet.mode, "suit");
  assert.equal(sheet.title, "Name the trump suit or say dalje");
  assert.deepEqual(
    sheet.suits.map((item) => item.suit),
    SUITS
  );
  assert.ok(sheet.suits.every((item) => !item.disabled));
  assert.equal(sheet.pass.disabled, false);
  assert.equal(sheet.values, null);
  assert.equal(sheet.coinche.shown, false);
});

test("the Bela dealer may not say dalje, and the sheet says why", () => {
  const sheet = auctionSheet(bela({ currentPlayerIndex: 3 }));
  assert.equal(sheet.pass.disabled, true);
  assert.equal(sheet.pass.reason, "The dealer may not say dalje: name the trump suit");
  assert.ok(sheet.suits.every((item) => !item.disabled));
});

const bulgarian = (extra) => ({ ...contree(), variant: "BULGARIAN", highestBid: 3, auction: [], ...extra });

test("Bulgarian Belot: all six games, the ones that do not outrank the last bid are closed, and the bid is the game's rank", () => {
  const model = auctionSheet(bulgarian());
  assert.equal(model.mode, "bid");
  assert.equal(model.ranked, true);
  assert.equal(model.values, null);
  assert.equal(model.coinche.shown, false);
  assert.deepEqual(
    model.suits.map((item) => [item.suit, item.disabled]),
    [
      ["CLUBS", true],
      ["DIAMONDS", true],
      ["HEARTS", true],
      ["SPADES", false],
      ["NO_TRUMPS", false],
      ["ALL_TRUMPS", false]
    ]
  );
  assert.equal(model.suits[0].reason, "Bid a higher game than the last one");
  assert.deepEqual([model.bid.suit, model.bid.value], ["SPADES", 4]);
  assert.equal(auctionSheet(bulgarian(), { suit: "ALL_TRUMPS" }).bid.value, 6);
});

test("Bulgarian Belot: nothing outranks all trumps", () => {
  const model = auctionSheet(bulgarian({ highestBid: 6 }));
  assert.equal(model.bid.disabled, true);
  assert.equal(model.bid.reason, "No higher game is possible: pass");
});

// Klaverjas (US-213): one round among eight cards, play (naming trumps) or pass; the dealer must play.
const klaverjas = (extra) => bela({ variant: "KLAVERJAS", ...extra });

test("a Klaverjas auction offers the four suits and pass, under its own title", () => {
  const sheet = auctionSheet(klaverjas());
  assert.equal(sheet.mode, "suit");
  assert.equal(sheet.title, "Choose trumps or pass");
  assert.ok(sheet.suits.every((item) => !item.disabled));
  assert.equal(sheet.pass.disabled, false);
  assert.equal(sheet.coinche.shown, false);
});

test("the Klaverjas dealer must play, and the sheet says why", () => {
  const sheet = auctionSheet(klaverjas({ currentPlayerIndex: 3 }));
  assert.equal(sheet.pass.disabled, true);
  assert.equal(sheet.pass.reason, "The dealer must play: choose trumps");
});

const pilotta = (extra) => ({ ...contree(), variant: "PILOTTA", highestBid: 12, highestBidSuit: "SPADES", ...extra });

test("Pilotta bids 8 to 25 tens in a suit, and its double is named by the rule set (US-217)", () => {
  const model = auctionSheet(pilotta(), { allTrumps: true, pilottaRules: "PILOTTA" });
  assert.equal(model.mode, "bid");
  assert.deepEqual(
    model.values.map((item) => item.value),
    Array.from({ length: 18 }, (_, index) => index + 8)
  );
  assert.ok(
    model.values.every((item) => !item.label),
    "25 is a bid, not a kaput"
  );
  assert.deepEqual(
    model.suits.map((item) => item.suit),
    SUITS
  );
  assert.equal(model.bid.value, 13);
  assert.equal(model.coinche.label, "Double");
  assert.equal(auctionSheet(pilotta(), { pilottaRules: "VIDA" }).coinche.label, "Vida");
});

test("after a Pilotta double only pass and the next step remain", () => {
  const model = auctionSheet(pilotta({ contra: true, doublings: 1, recontraAllowed: true }), { pilottaRules: "PILOTTA" });
  assert.equal(model.closed, true);
  assert.equal(model.bid.reason, "After a double nobody may bid: pass or double again");
  assert.deepEqual(model.recontra, { shown: true, disabled: false, label: "Redouble" });
  const vida = (doublings) => auctionSheet(pilotta({ contra: true, doublings, recontraAllowed: true }), { pilottaRules: "VIDA" }).recontra.label;
  assert.deepEqual([1, 2, 3].map(vida), ["Kontra vida", "Third vida", "Fourth vida"]);
  assert.equal(auctionSheet(pilotta({ highestBid: 25, coincheAllowed: true })).bid.reason, "No higher bid is possible: pass or double");
});

test("each step of the double has its name, its call code and its multiplier", () => {
  assert.deepEqual(
    [1, 2].map((step) => doubleStep("PILOTTA", step)),
    ["Double", "Redouble"]
  );
  assert.deepEqual(
    [1, 2].map((step) => pilottaCallCode("PILOTTA", step)),
    ["call-double", "call-redouble"]
  );
  assert.deepEqual(
    [1, 2, 3, 4].map((step) => pilottaCallCode("VIDA", step)),
    ["call-vida", "call-kontra-vida", "call-third-vida", "call-fourth-vida"]
  );
  assert.equal(pilottaCallCode(null, 1), "call-double");
  assert.deepEqual([0, 1, 2, 3, 4].map(pilottaMultiplier), [1, 2, 4, 6, 8]);
});

// Schieber (US-220): forehand chooses the trump, Obenabe or Undenufe, or pushes the choice to their partner, who must choose.
test("a Schieber forehand chooses among six modes or pushes", () => {
  const sheet = auctionSheet(
    { variant: "SCHIEBER", round: 1, playerTurn: true, complete: false, activePlayer: "You", highestBid: 0, coincheAllowed: false },
    { multipliers: true }
  );
  assert.equal(sheet.mode, "choose");
  assert.deepEqual(
    sheet.suits.map((item) => [item.suit, item.multiplier]),
    [
      ["SPADES", 1],
      ["CLUBS", 1],
      ["HEARTS", 2],
      ["DIAMONDS", 2],
      ["NO_TRUMPS", 3],
      ["BOTTOM_UP", 4]
    ]
  );
  assert.equal(sheet.schieben.shown, true);
  assert.equal(sheet.title, "Choose the trump or push");
});

test("the partner the choice was pushed to must choose, and without multipliers none is shown", () => {
  const sheet = auctionSheet(
    { variant: "SCHIEBER", round: 1, playerTurn: true, complete: false, activePlayer: "You", highestBid: 0, coincheAllowed: false, pushed: true },
    { multipliers: false }
  );
  assert.equal(sheet.schieben.shown, false);
  assert.ok(sheet.suits.every((item) => item.multiplier === null));
  assert.equal(sheet.title, "Your partner pushed: choose the trump");
  assert.ok(sheet.suits.every((item) => !item.disabled));
});

// The current high bid of the history (US-270): the last call that sets the contract, whatever the variant calls it.
const entry = (code, params = {}) => ({ playerName: "P", call: code, callCode: { code, params } });

test("the high bid is the last call that sets the contract", () => {
  const history = [
    entry("call-bid", { value: 90, trump: "HEARTS" }),
    entry("call-pass"),
    entry("call-bid", { value: 110, trump: "SPADES" }),
    entry("call-pass"),
    entry("call-coinche")
  ];
  assert.equal(highBidIndex(history), 2);
});

test("a history without a bid has no high bid", () => {
  assert.equal(highBidIndex([]), -1);
  assert.equal(highBidIndex([entry("call-pass"), entry("call-pass")]), -1);
});

test("every call that names a contract can be the high bid: take, kaput, Coiffeur's cell", () => {
  for (const code of ["call-trump", "call-kaput", "call-coiffeur", "call-bid"]) assert.equal(highBidIndex([entry("call-pass"), entry(code)]), 1, code);
});

test("a contra, a double, a Vida, a schieben, a prediction or a pass is never the high bid", () => {
  for (const code of [
    "call-contra",
    "call-recontra",
    "call-double",
    "call-redouble",
    "call-vida",
    "call-kontra-vida",
    "call-third-vida",
    "call-fourth-vida",
    "call-schieben",
    "call-prediction",
    "call-pass",
    "call-coinche"
  ]) {
    assert.equal(highBidIndex([entry(code)]), -1, code);
  }
});

test("a call without a code is skipped", () => {
  assert.equal(highBidIndex([{ playerName: "P", call: "90 Hearts", callCode: null }, entry("call-pass")]), -1);
});
