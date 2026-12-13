# Bots: scale the thinking effort to the server's load (US-242)

Issue #568. A bot answers within the same time however many tables search at once.

## Today

A searching bot (Challenging level, and the bots of private and public tables) samples deals and solves them, up to 50
samples a card and 400 a Contrée bid, until a wall-clock deadline of 200 ms. A search holds a core. When more searches
run than there are cores, each gets a share of a core, so fewer samples fit in the 200 ms, and where the deadline cuts
is left to chance: a decision may rest on three samples, or on none (the bot then plays by the rules).

## Approaches

1. **Cap the samples by the load (chosen).** Each search counts itself in a process-wide gauge; with `searching`
   searches and `cores` cores, it takes `samples × cores / searching` samples (at least a floor), the deadline staying as
   the safety net. No load, no change; under load the effort falls smoothly and each decision still has enough samples to
   be worth searching.
2. **Shorten the budget by the load.** Keeps the samples, but a shorter deadline cuts the same unpredictable way and
   makes the bot weaker than fewer, complete samples. Rejected.
3. **Queue the searches** (a semaphore, as for hints). Keeps the quality, but a bot waits its turn: the very slowness the
   story is about. Rejected.

## Design

- `beelot-game/src/bot/load.rs`: the gauge (`searching`), the cores the bots may use (`set_cores`, by default the
  parallelism of the machine), a guard that counts a search while it runs, the pure `scaled(full, floor, searching,
  cores)`, and an observer (`set_observer`) told of each searched decision: its kind (card or bid), time, samples used
  and the searches running when it began.
- `SamplingStrategy` takes the guard around a search, caps `samples` (floor 10) and `bid_samples` (floor `MIN_SAMPLES`,
  below which a bid falls back on the rules anyway), and tells the observer. `search` and `best_bid` also return the
  samples they used.
- The server sets the cores from `BEELOT_BOT_CORES` (default: the machine's parallelism, `0` or unset) and registers an
  observer that records two histograms: `beelot.bot.decision.duration` (s) and `beelot.bot.decision.samples`, with the
  attribute `kind` (`card` or `bid`).
- The configuration page documents `BEELOT_BOT_CORES`: the cores the bots may use, to lower when the server shares its
  machine.

## Tests

- `scaled`: full under no load and up to `cores` searches; proportional beyond; never under the floor nor over the full
  count.
- The gauge goes up and down with a guard, also when a search panics.
- A load test (`tests/bot_load.rs`): twice the cores' worth of bots (at most 16) search the same view at once; each
  decision ends within the budget plus a generous slack, and the observer saw fewer samples than a lone search.
- Config: the variable is read, `0` means the machine's parallelism, a bad value is refused.

## Out of scope

More servers; the hints and analyses (limited by `SolverGate` already); the bots' pauses in the frontend.
