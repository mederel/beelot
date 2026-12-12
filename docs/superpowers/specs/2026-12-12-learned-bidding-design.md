# Design: a bid evaluation learned from arena self-play (US-241)

Issue: [#567](https://github.com/mederel/beelot/issues/567). Source: `docs/improvement-ideas.md`, "Improve the bots", idea 6.

## Intent

The Relaxed bot bids from hand features and fixed margins (`RuleBasedStrategy::contree_decision`). The Challenging bot
bids by rolling out uniformly sampled deals (US-237) and subtracts a hand-tuned `BID_MARGIN` (12 points) for what the
samples cannot show: the coinche, the opponents' later bids, and what the auction says about the hidden hands (US-238
biases the card play only). A model trained on bot self-play can learn all three from real auctions. The goal is a
stronger Challenging bot and a better Relaxed bot, with the rule-based and sampling bots kept as the explainable
baseline.

## Goals

- One learned value function, shipped as a small file inside the binary, used by both bots in Contrée at a four-seat
  table.
- Relaxed bot: the model replaces the hand-feature estimate and its fixed margin.
- Challenging bot: the model replaces the fixed `BID_MARGIN` and ranks the contracts before the rollouts.
- The arena exports the self-play data in a documented format and trains the model, repeatably from a seed.
- The `bots` job compares the learned bidders with the rule-based and sampling bidders.

## Non-goals and anti-goals

- Other variants, the coinche, the support of the partner's bid and the card play stay as they are.
- No learned policy that outputs the bid directly (it would lose the explainable reasons), no online learning, no model
  service, no ML dependency in `beelot-game`.
- Failure even if it works: a Challenging decision slower than the 200 ms budget; a model that cannot be retrained from
  the repository; reasons in hints and "why did the bot" that no longer say what is true.

## Approaches

A. One learned value function for both bots (picked). B. A learned correction of the rollouts' margin for the Challenging
bot only: the smallest change, but the Relaxed bot gains nothing. C. Learn the bid directly: highest ceiling, but no
explainable reason, hardest to train, and it must beat 400 rollouts.

## The model

**What it predicts:** the expected score difference of the bidder's team for bidding `(trump, level)` in a given
auction state, and for letting the auction go (the current contract played against the team, or 0 when nobody has
bid). Both are in score points, so a bid is made when its value beats passing by a margin, as in `bid_rollout`.

**Inputs** (builder's choice within these limits): the bidder's 8 cards encoded relative to the trump (the trump
suit's cards first, so one network serves all four suits; all trumps and no trumps get their own encoding); the level;
the seat relative to the dealer; the current contract's level, trump and whether the partner holds it; the number of
passes since. Small enough to infer in microseconds: **at most 64 hidden units, two layers, under 100 KB**. A linear
model on pair features is the baseline to beat first; the network is kept only if it beats it on held-out deals.

**Labels, my call:** not the final score of the one auction that happened, which exists only for the bid made, but the
played-out score of every bid. For each self-play deal and each bidding turn, the exporter plays the true deal out with
the rule-based bots for each trump, as `bid_rollout::play_out` does, and scores each level with `scoring::score`. This
gives a counterfactual label for every `(trump, level)`, and the hands the model sees are conditioned on the real
auction, which is the information the uniform samples lack. The label is a single sample, noisy but unbiased, and
squared error averages it.

**Data size, to settle by measurement:** start at 200,000 self-play deals, about 5 million played-out rounds (about
2 minutes of playing out on one core, from the rate in US-237), and double it until the held-out error stops falling by
more than 1%. The auctions come from a mix of `current`, the Challenging bot and the styled Relaxed bots, so the model
sees the auctions it will meet. Deals are split by seed: training, validation, and the seeds the final arena runs use,
which the training never sees.

**Format:** the exporter writes JSON lines, one per bidding turn: seed, seat, dealer, hand, the auction so far, and the
played-out score of each `(trump, level)` and of passing. It is documented in `pages/docs/arena.html` and written under
`target/`, never committed. The model is `crates/beelot-game/src/bot/bid_model.json` (weights, shapes, the inputs'
version and the training seed), committed and read with `include_str!`, so there is nothing to load at run time. A
version in the file makes the bot fall back to the rules when the inputs' version has moved on.

**Training:** in `beelot-arena`, a plain seeded SGD in Rust (no dependency), deterministic, with the validation error
reported. The command and the retraining steps go into `pages/docs/arena.html`.

## The bots

- **Relaxed:** `contree_decision` picks the `(trump, level)` with the best model value, bids if it beats passing by the
  style's margin, else coinches or passes as now. The styles (US-239) now shift that margin in score points and are
  retuned in the arena; the bid mistakes (US-240) must keep working on the new estimate: the builder checks
  `mistake.rs`, which today works from the contract estimate. Reasons are unchanged (`BID_HAND_VALUE`, `PASS_WEAK`).
- **Challenging:** the model ranks the `(trump, level)` pairs and the rollouts play out only the best few (a count the
  builder fits), so the same 200 ms buys more samples per contract. The bid compares a blend of the rollout mean and the
  model value with passing, with the model's own passing value; the blend weight and the margin are fitted in the arena.
  With fewer than `MIN_SAMPLES` the bot bids by the model alone, a better fallback than the rules.
- If the Challenging part does not beat the current rollouts with its 95% interval above 0, only the Relaxed part
  ships and the result is written up here.

## Arena

Arena bots `relaxed-learned` and `challenging-learned`, beside `current` and `challenging`; the gain is measured
`challenging-learned` against `challenging` and `relaxed-learned` against `current`, in Contrée with announcements and
all trumps on, on duplicate deals with several seeds, as in the US-237 results table. The `bots` job gets a
`learned-vs-baseline` check that the learned Relaxed bot does not lose to the rules; the Challenging comparison is too
slow for a pull request and is reported in this spec.

## Left to the builder

The exact features and sizes, the data volume (by the stopping rule above), the number of contracts the rollouts keep,
the blend weight and margins, whether a second round of data from the learned bot is worth it (it changes the auctions
the model sees; one round first), and the documentation text.
