# Bots: infer the hidden hands from the auction and the discards (US-238)

Issue: #564.

## Problem

The Challenging bot samples the hands it cannot see, solves each sample and plays the best average card. The sampler deals
the unseen cards at random, weighted only by free slots. It excludes shown voids and announced cards, but it ignores what
the auction (bids, passes, coinche) and the discards say. A seat that bid spades 100 is as likely to hold the 7 of spades
as the jack in the samples.

## Design

- **Auction in the view.** `PlayView` gets `auction: Vec<SeatCall>` (`serde(default)`, skipped when empty, so recorded
  fixtures load). `GameBoard::with_auction` stores it; `BiddingState` sets it where it completes the board (Classic,
  Contrée and its variants, Bela, Klaverjas). Boards made without an auction (presets, the review and replay views) have an
  empty one and so a neutral prior.
- **`bot/prior.rs`.** `Prior::new(view)` gives, for each other seat and card, a weight in percent (100 is neutral),
  read from the view:
  - a bid or a named trump in the suit that became the trump: the bidder's jack and nine ×2.5 (×3.5 from 100), ace and ten
    ×1.5 (×2), king and queen ×1.3; a bid in another suit says nothing of the trump;
  - a pass, unless the latest bid was the passer's partner's: the jack of the trump ×0.5, the nine ×0.7;
  - a coinche: the coincher's jack ×1.8, nine ×1.6, ace ×1.4 of the trump;
  - a discard (a card of a plain suit that is neither the suit led nor a trump, played by another seat): that seat's ace,
    ten and king of that suit ×0.6.
  Weights are clamped to 10–1000, so no hand the bias disfavours becomes impossible.
- **Sampler.** `try_deal` weighs a seat's share of a card by its free slots times the prior's weight. The exclusions
  (voids, announced cards, seat sizes) are unchanged, and so is the deterministic seeding.
- **Measuring.** `SamplingStrategy::with_inference(false)` is the sampler as it was, exposed as the arena bot
  `no-inference`. The arena's `current` bot is rule-based and does not sample, so the `bots` job (current against the
  baseline) cannot show this change. The gain is measured with `--first challenging --second no-inference`.

## Out of scope

Learning from past matches; the other variants' bots (Klaberjass, Schieber, Coiffeur, Differenzler keep the rule-based
play); the bid rollouts of US-237, which have their own dealer.

## Result

No gain was measured. Challenging against `no-inference`, in point difference per deal: Contrée −1.1 ± 5.3 (600 pairs),
Classic +1.3 ± 2.5 (600 pairs); scaling the bias 2× to 10× gave +0.5 to +2.6 on 1,200 to 3,600 pairs, each within noise.
A stronger reading (6×, with the bidder's low trumps and outside aces and the passer's missing trumps and aces) places
2 points more of the other seats' cards right (35.4% to 37.3%, over 7,900 rounds) but played no better: Contrée −2.2 ± 2.7,
Classic +0.5 ± 1.4. The mild reading is kept as groundwork. Likely reasons: from the third trick the cards played and the
voids already say most of what the auction says, and 50 samples in 200 ms rarely change the best card. A next step is to
apply the same prior to the bid rollouts (US-237).
