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

**Data size, to settle by measurement:** start at 200,000 self-play deals, about 5 million played-out rounds, and double
it until the held-out error stops falling by more than 1% (the result is below). The auctions come from a mix of the
`current`, styled and mistaken Relaxed bots, so the model sees the auctions of Relaxed tables; the Challenging bot is not
in the default mix, because its 200 ms bids would take days over 200,000 deals (`--bots` accepts it). Deals are split by seed: training, validation, and the seeds the final arena runs use,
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

The learned bidding ships in the Relaxed and Challenging levels, so `current`, `cautious`, `aggressive`,
`relaxed-mistakes`, `challenging` and its variants bid by the model. Two arena bots keep the bidding they had:
`relaxed-rule-bidding` (the rules) and `challenging-rollout-bidding` (the US-237 rollouts). The gain is measured as
`current` against `relaxed-rule-bidding` and `challenging` against `challenging-rollout-bidding`, in Contrée with
announcements and all trumps on, on duplicate deals with several seeds, as in the US-237 results table. The `bots` job
gets a step that reports `current` against `relaxed-rule-bidding` (2000 deal pairs of Contrée); like the rest of the job
it reports and does not fail. The Challenging comparison is too slow for a pull request and is reported in this spec.

## Left to the builder

The exact features and sizes, the data volume (by the stopping rule above), the number of contracts the rollouts keep,
the blend weight and margins, whether a second round of data from the learned bot is worth it (it changes the auctions
the model sees; one round first), and the documentation text.

## Result

**Data and model.** 200,000 training deals (806,000 rows; 20,000 validation deals, 81,000 rows; seeds disjoint from each
other and from the arena's). The exporter plays 10,000 deals in 12 s; 200,000 take about 4 minutes and write 800 MB. The
labels are noisy single play-outs: the standard deviation of a label is about 220 points, so the mean squared errors are
large in absolute terms. Mean squared error on the validation rows:

| Model | Training deals | Epochs | Validation MSE |
|---|---|---|---|
| Mean of each trump (baseline) | 200,000 | | 49,188 |
| Linear | 200,000 | 6 | 40,686 |
| 64 hidden units | 100,000 | 12 | 34,316 |
| 64 hidden units | 200,000 | 6 | 34,369 |
| 64 hidden units | 200,000 | 12 | 33,107 |
| 64 hidden units | 200,000 | 24 | **32,967** (shipped) |
| 64 hidden units | 400,000 | 12 | 33,947 |

The network beats the linear model by 19%, so it is kept. From 100,000 to 200,000 deals the error fell by 3.5%, more than
1%, so the data was doubled again; 400,000 deals did no better (the run-to-run noise of the stochastic gradient descent is
about 2.5%), so the data stops at 200,000. The model is 60 KB.

**Fitting** (on seeds 11 to 13 for the Relaxed bot, 21 and 22 for the Challenging bot; the final seeds were not used).
The model overrates its best bid, as the best of many noisy estimates, so the margin over passing is large. Relaxed bot,
`current` against `relaxed-rule-bidding`, 2000 pairs per seed: margin 0 gives +33 to +37 points a deal, 20 gives +38 to
+41, 40 gives +41 to +42, 60 and 80 give +42 to +44; 40 was kept (the bot still bids often), with 50 and 32 for the
cautious and aggressive styles. Challenging bot, 300 pairs per cell: the rollouts' weight in the blend is 0.25, three
contracts are rolled out, and the margin is 40; a weight of 1 (the model only ranks the contracts) gains nothing, and a
weight of 0.5 or 0.75, or a margin of 60 or 80, gains less.

**Final measurement** (seeds 1 to 3, Contrée, announcements and all trumps on):

| Bot | Seed | Pairs | Point difference per deal | 95% CI |
|---|---|---|---|---|
| `current` vs `relaxed-rule-bidding` | 1 | 2000 | +39.91 ± 6.58 | +33.32 to +46.49 |
| | 2 | 2000 | +44.58 ± 6.40 | +38.18 to +50.97 |
| | 3 | 2000 | +42.59 ± 6.43 | +36.16 to +49.02 |
| `challenging` vs `challenging-rollout-bidding` | 1 | 600 | +11.53 ± 11.09 | +0.44 to +22.62 |
| | 2 | 600 | +8.89 ± 10.47 | -1.59 to +19.36 |
| | 3 | 600 | +13.10 ± 10.63 | +2.47 to +23.73 |

The three Challenging runs together (1800 pairs) give about +11.2 ± 6.2, above 0, so the learned bidding ships at both
levels. The Challenging bot's decision time per card is unchanged: average 7.0 ms against 6.1 to 6.4 ms, p99 about 130 ms for both, inside the 200 ms
budget.

**Calls made while building it.** The exporter's default mix has no Challenging bot (above). A bid mistake of US-240
(10 or 20 points under the rules' estimate) asks the model for twice as many points less
(`LEARNED_SHORTFALL_FACTOR`): at once the bid mistake showed in only 10 of 200 random auctions, and 17 with the factor.
The Challenging bot with too little time for 24 rollouts bids by the model alone. The model has seen auctions of rule-based
bots only; a second round of data from the learned bots is not done, and may move the model.
