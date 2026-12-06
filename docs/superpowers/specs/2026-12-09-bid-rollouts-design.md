# Design: the Challenging bot bids by rolling out sampled hands (US-237)

Issue: [#563](https://github.com/mederel/beelot/issues/563). Source: `docs/improvement-ideas.md`, "Improve the bots".

## Problem

The Challenging bot plays its cards by searching sampled deals, but it bids like the Relaxed bot: a fixed estimate per
hand minus a fixed margin (`RuleBasedStrategy::contree_decision`). The estimate ignores how the cards play together.

## Decision

In Contrée at a four-seat table, `SamplingStrategy::decide_auction` (`bot/bid_rollout.rs`) estimates the expected score of
every bid it could make:

1. It deals the 24 cards it cannot see at random to the other three seats (the auction is not used to bias the deals:
   that is US-238).
2. For every trump it may bid (the four suits, plus all trumps and no trumps when the table plays them) it plays the deal
   out, every seat playing by the rules of the rule-based bot, the bot's seat declaring. Announcements and belote count
   as played.
3. The result is scored again for every level from the next bid to 160 (`scoring::score`, so the bid, the failed
   contract and the capot count as in a round): the card play does not depend on the bid.
4. The same samples tell what letting the auction go is worth: the current contract played against the bot's team, or 0
   when nobody has bid.
5. It bids the (trump, level) with the best average if that beats passing by `BID_MARGIN` points (the coinche and the
   opponents' later bids are not sampled; the margin covers them).

The same samples score every contract, so the comparison is paired. Rollouts use the rules' play, not the double-dummy
solver: a solve of a whole deal takes 30 to 65 ms, which leaves 3 to 6 samples in the budget, and a perfect-information
declarer overrates its contracts.

Left to the rules: supporting the partner's bid, the coinche, and every variant other than Contrée.

### Time budget

The decision shares the 200 ms budget of the card search (`DEFAULT_BUDGET`): sampling stops at the deadline, and up to
`DEFAULT_BID_SAMPLES` (400) deals are used. With fewer than `MIN_SAMPLES` (24) the bot bids by the rules, so a slow
machine still gets a sane call.

### Explainable

Hints and "why did the bot" keep their reasons: a bid is `BID_HAND_VALUE`, passing is `PASS_WEAK`, support and coinche
as before. The reason still says what is true (the bid is worth the hand); no client text changes.

### Repeatable

The samples come from a generator seeded by the strategy's seed and the auction view, so the same view gives the same
call when the budget does not cut the sampling short.

### Arena

`challenging-rule-bidding` is the Challenging bot bidding by the rules (`SamplingStrategy::with_bid_samples(0)`), to
measure the gain. The CI `bots` job plays `current` against `baseline`, and `current` is the rule-based bot, so it does
not move with this story; the gain is measured with
`beelot-arena --first challenging --second challenging-rule-bidding --variant contree`.

## Result

300 duplicate deal pairs, announcements and all trumps on, `challenging` against `challenging-rule-bidding`:

| Seed | Point difference per deal | 95% CI |
| ---- | ------------------------- | ------ |
| 1    | +47.6                     | +33.9 to +61.3 |
| 7    | +32.4                     | +19.2 to +45.6 |

The bot bids more often (about 425 contracts against 173 per 600 deals) and makes fewer of them (82–84% against 88%),
but the contracts it makes and the defeats it avoids score more.

## Out of scope

Learned evaluation (US-241); biasing the samples by the auction (US-238); rolling out the coinche and the support of the
partner.
