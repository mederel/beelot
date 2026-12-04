# Belote — Product Backlog (snapshot)

> **This file is a snapshot, no longer the source.** Every story below (US-001 to US-210) is a GitHub issue whose title starts
> with its US number, labelled `user-story`, plus `phase:N` or an epic label (`E01` to `E06`). Delivered stories are closed;
> superseded or dropped ones are closed as "not planned". Read and change a story in its issue, and add new stories there with
> the "User story" issue form. This file is kept for its history and its roadmap rationale, and is not updated any more.

Verified afterwards against OpenObserve v1.1.2 and a local mail sink (webhook in CI; email, firing and resolved messages and
the dashboard link by hand): the PromQL (`absent_over_time`, `offset`) is accepted, and the messages arrive. Fixed by that run:
OpenObserve mails only its own users, so `load.sh` creates the recipient as a user (the only role the open-source edition
offers is admin, with a random password), and `{timestamp}` is never filled in, so the messages carry no time. Seen, not
fixed: `beelot-no-telemetry` fired once within minutes of a fresh load, before ten minutes of data existed.# Belote — Initial Product Backlog

## Product goal

Deliver an approachable and reliable application for four-player French Belote,
allowing players to learn, play against AI, and play with friends online.

## Release scope

### MVP

The first playable release supports classic Belote, a full four-player table,
AI opponents, private online games, scoring, and a rules reference. The first
implementation target is a game to 1,000 points.

### Later releases

Coinchee/Contree, public matchmaking, player progression, local pass-and-play,
and social features follow after the core game is stable.

## Epics and user stories

### E01 — Start and configure a game

**US-001 — Choose a game mode**

As a player, I want to choose whether to play a game against AI or create a
private online table, so that I can start the type of game I want.

Acceptance criteria:

- The home screen presents at least “Play against AI”, “Private online game”,
  “Tutorial”, and “Rules”.
- Selecting a mode leads to the corresponding configuration or game screen.
- The default rules are classic Belote to 1,000 points.

**US-002 — Configure an AI game**

As a solo player, I want to choose the AI difficulty before starting, so that
the challenge matches my experience.

Acceptance criteria:

- At least two difficulty levels are available.
- The selected difficulty is visible during the game.
- Starting the game immediately fills the other three seats with AI players.

**US-003 — Create and join a private online table**

As a player, I want to create a private table and share an invitation code,
so that I can play with people I know.

Acceptance criteria:

- The table owner receives a joinable code or link.
- A player can join using that code before the game begins.
- Each occupied seat displays the participant’s name and ready state.
- The owner can start only when four players are present and ready.

Functional tasks:

- Define the table lifecycle: created, waiting, ready, in progress, completed,
  and abandoned.
- Define how teams and seats are assigned in private games.
- Specify invitation expiry and the behaviour for invalid or full tables.

### E02 — Play a legal game of classic Belote

**US-004 — View my hand and the current table state**

As a player, I want to clearly see my cards, turn, trump suit, contract, and
score, so that I can make an informed play.

'Tout-Atout' (All Trumps) and 'Sans-Atout' (No Trumps) are out of scope of the MVP, and will be contributed in a later version of the product. 

Acceptance criteria:

- The player’s eight cards are visible only to that player.
- The active player is unambiguous.
- Trump, declaring team, current trick, completed-trick count, and both team
  scores are visible throughout a round.
- Opponents’ card faces are never exposed.

**US-005 — Deal and choose trump**

As a player, I want the application to conduct the deal and bidding sequence,
so that trump is selected according to the rules.

Acceptance criteria:

- The game deals cards and presents the upturned card as required by the
  selected classic-Belote rule set.
- Players are prompted in turn to pass or accept/select trump.
- If all players pass, the system follows the agreed redeal rule and explains
  what happened.
- Once selected, trump and the declaring team are shown to all players.

**US-006 — Play a card**

As a player, I want to select a card from my hand and play it on my turn, so
that I can participate in each trick.

Acceptance criteria:

- A card can be played only by the active player.
- The application enforces follow-suit, trumping, and overtrumping rules.
- Legal moves are available without requiring rule knowledge; illegal cards
  cannot be submitted.
- The played card is visible in the center of the table and removed from the
  player’s hand.
- High-light in the last trick which card is the winning card that will bring the 'Dix de der' to the winning party

**US-007 — Resolve a trick**

As a player, I want each trick to be resolved automatically and visibly, so
that I understand who takes the next lead.

Acceptance criteria:

- After four cards are played, the system identifies the winner using the
  lead suit and trump values.
- The winning team receives the trick’s card points.
- The winner leads the next trick.
- The completed trick is briefly reviewable before the next lead.

**US-008 — Declare Belote/Rebelote**

As a player holding the king and queen of trump, I want to declare
Belote/Rebelote while playing them, so that my team receives the bonus.

Acceptance criteria:

- The application recognizes eligible king/queen-of-trump plays.
- It records the declaration only once and awards the correct bonus.
- The declaration is shown to all players and included in the score breakdown.

Functional tasks:

- Confirm and document the precise classic-Belote rules used, including
  second-round trump choices, partner-winning exception, last-trick bonus,
  Belote/Rebelote, and all-pass redeal behaviour.
- Create a rules engine separated from UI and networking.
- Define deterministic game events for deal, bid, card play, trick win, and
  round end.
- Prepare rule-engine test cases for every legal-move constraint and card rank.

### E03 — Score rounds and finish a match

**US-009 — Receive an explained round result**

As a player, I want to see how each round was scored, so that the result is
trusted and easy to understand.

Acceptance criteria:

- The round result shows card points, last-trick bonus, Belote/Rebelote bonus,
  contract outcome, and total awarded to each team.
- The system identifies a failed contract and allocates points according to the
  selected rule set.
- Players can continue to the next deal after viewing the result.

**US-010 — Finish a match**

As a player, I want the game to identify the winning team at the score target,
so that the match has a clear conclusion.

Acceptance criteria:

- Cumulative team scores persist across deals.
- A match ends when a team reaches or exceeds 1,000 points after a round.
- The result screen identifies winners and shows a rematch option.

Functional tasks:

- Specify scoring examples for made, failed, tied, and capot rounds.
- Define rematch behaviour, including seat retention and score reset.

### E04 — Learn the game

**US-011 — Consult the rules during play**

As a new player, I want a concise rules reference available from the table, so
that I can resolve questions without leaving the game.

Acceptance criteria:

- The reference covers deal, trump selection, card ranks, obligations, and
  scoring for the active variant.
- Opening it does not reveal hidden cards or alter the current turn.
- It is available from the home screen and from an active game.

**US-012 — Play a guided tutorial**

As a new player, I want an interactive tutorial, so that I can learn the core
flow before joining other players.

Acceptance criteria:

- The tutorial explains trump, card strength, following suit, and taking a
  trick through guided choices.
- It gives feedback for incorrect choices and permits replay.

Functional tasks:

- Write tutorial scenarios and instructional copy.
- Define a compact, localized French-first rules glossary.

### E05 — Reliable online play

**US-013 — Recover from a temporary disconnection**

As an online player, I want to reconnect to my ongoing game, so that a brief
network interruption does not end the match.

Acceptance criteria:

- The player can rejoin their original seat while the game is active.
- The restored table reflects the authoritative current state.
- Other players are notified of the disconnected and reconnected status.
- A configurable timeout defines the outcome when reconnection fails.

**US-014 — Be protected by turn handling**

As a player, I want clear turn timing and inactivity handling, so that online
games keep moving.

Acceptance criteria:

- A table may enable a turn timer before the game starts.
- Players receive a visible warning before their turn expires.
- The timeout outcome is defined and communicated before play begins.

Functional tasks:

- Choose a server-authoritative model for game state and rule validation.
- Define reconnection tokens, session expiry, and anti-duplicate-session rules.
- Define online-game timeout and abandonment policy.

### E06 — Accessibility and presentation

**US-015 — Use the application comfortably**

As a player, I want readable cards and controllable presentation settings, so
that I can play comfortably on my device.

Acceptance criteria:

- Card suits are distinguishable without colour alone.
- Text and touch targets remain usable on supported screen sizes.
- Players can control sound and animation settings.
- The UI exposes accessible labels for essential game actions and state.

Functional tasks:

- Define supported devices, browsers/platforms, and minimum screen sizes.
- Produce UI states for waiting, active turn, inactive turn, result, error,
  reconnecting, and empty table.

## Post-MVP backlog

- **US-016:** As an experienced player, I want to select Coinchee/Contree, so
  that I can play my preferred variant.
- **US-017:** As a player, I want public matchmaking, so that I can find a game
  without arranging one privately.

  Acceptance criteria:

  - The home screen offers a "Find a game" mode leading to `/online/public`.
  - Finding a game seats the player at the open public table of the chosen
    variant with the most seated players, or opens a new one when none exists.
  - Players are only matched with players who chose the same variant.
  - The game starts automatically when the fourth player is seated; no ready
    step or owner action is needed.
  - While waiting, the player sees the seated players and a countdown until
    bots take the empty seats (60 seconds after the table opened); when it
    reaches zero, bots fill the table and the game starts.
  - A waiting player can leave the table; their seat is freed for others.
  - Public tables show no invitation code and cannot be joined by code.
  - New texts are translated into French and Dutch.

  Design: `docs/superpowers/specs/2026-10-02-public-matchmaking-design.md`.
- **US-018:** As a player, I want match history and statistics, so that I can
  follow my progress.

  Split into US-057 (sign in with an OAuth provider), US-058 (record finished
  matches) and US-059 (see my match history and statistics), under
  **Accounts and history** below. Design:
  `docs/superpowers/specs/2026-10-06-accounts-and-match-history-design.md`.
- **US-019:** As players sharing one device, we want pass-and-play, so that we
  can play locally.

  Acceptance criteria:

  - The home screen offers a "Pass and play" mode leading to `/play/local`.
  - Two to four players enter their names in the seats they choose (North,
    East, South, West); bots take the empty seats. The players choose the
    variant and the bots' difficulty. Names are required, at most 30
    characters, and differ from each other.
  - The game runs on the server, like a game against bots: bots play their
    turns, and the device always shows the hand of the human whose turn it is.
  - Before a different human's turn, a full-screen hand-off screen hides every
    card and asks to pass the device to that player, who taps "I'm ready" to
    see their hand. A completed trick stays with the player who just played.
  - Pass-and-play matches are not recorded in the match history, since one
    device and one sign-in cannot tell the players apart.
  - New texts are translated into French and Dutch.
- **US-020:** As a player, I want optional in-table reactions or chat, so that
  online games feel social.

  Acceptance criteria:

  - At private and public tables, while a match is played, a seated player can
    send one of six preset reactions: "Well played!", "Nice hand!", "Oops!",
    "Wow!", "Let me think…" and "Good game!". There is no free text, so
    nothing needs moderating or storing.
  - The other players see the reaction for a few seconds next to the sender's
    seat, in their own language.
  - The server accepts at most three reactions per player in ten seconds.
  - A setting turns reactions off: the player neither sees nor sends them.
  - Reactions are not offered in solo or pass-and-play games.
  - New texts are translated into French and Dutch.

## Additional user stories delivered after US-016

These stories were implemented after Coinchee/Contree (US-016) without being
planned in the backlog. They are recorded here retroactively.

### E02 — Play a legal game of classic Belote

**US-021 — Follow the bidding at the card table**

As a player, I want the bidding to take place at the card table with clear
animations, so that I can follow each player's decision.

Acceptance criteria:

- The card table, seats, and my hand remain visible during bidding.
- The player currently deciding is highlighted while they think.
- Each call appears as a bubble at the caller's seat, coloured by call kind
  and showing the suit symbol, with a ripple on the calling seat.
- A table message narrates each decision, and the auction is paced slowly
  enough to be read.

**US-022 — Play at a clear and attractive card table**

As a player, I want a bright table with readable cards, a sorted hand, and a
clear trick layout, so that I can understand the game at a glance.

Acceptance criteria:

- My hand is sorted by suit and rank.
- Trick cards are placed around a diamond, each in front of the player who
  played it.
- The winning card of each trick is highlighted.
- Cards have an improved, readable design.
- The application has a favicon.

**US-023 — See cards being dealt and played**

As a player, I want dealing and card play to be animated, so that I can see
where each card comes from.

Acceptance criteria:

- Cards are animated from the deck to each player during the deal.
- Each played card is animated from the player's seat to the trick.
- Cards played by bots immediately after a trick is collected are animated
  too.

### E01 — Start and configure a game

**US-024 — Fill a private table with bots**

As a private table owner, I want to start the game before four players have
joined, so that we can play even when some friends are missing.

Acceptance criteria:

- The lobby offers a “Start now with bots” action to the table owner.
- Empty seats are taken by bots that bid and play automatically.
- The lobby explains that the owner can either wait for four ready players or
  start now with bots.

### E03 — Score rounds and finish a match

**US-025 — Play several rounds and rematch at a private table**

As a player at a private table, I want to deal the next round and start a
rematch, so that we can play a full match with friends.

Acceptance criteria:

- The private table keeps a cumulative match score.
- The round result panel offers a button to deal the next round.
- When the match is over, a rematch can be started.

### E06 — Accessibility and presentation

**US-026 — Play in my language**

As a player, I want to use the application in my language, so that I can
understand every screen and message.

Acceptance criteria:

- French, English, and Dutch are available; French is the default.
- Static screens, dynamic UI text, suits, ranks, card names, and
  server-generated messages are translated.
- The language can be changed in Settings and the choice is remembered.

**US-027 — Hear the game**

As a player, I want sound effects for game events, so that the table feels
alive and I notice what happens.

Acceptance criteria:

- Dealing, card play, bids, trick and round results, and tutorial answers have
  sound effects.
- Sounds are synthesised in the browser, without audio files.
- Sound effects honour the Settings option to turn them off.

**US-028 — Choose options with buttons**

As a player, I want choices presented as buttons rather than dropdown menus,
so that I can pick them quickly, especially on touch screens.

Acceptance criteria:

- Bid amounts, trump suits, game variant, turn timer, and language are chosen
  with button groups.
- Illegal bid amounts and suits are disabled rather than rejected after
  submission.

**US-029 — Play comfortably on a phone**

As a mobile player, I want game screens to fit my screen, so that I can play
without scrolling.

Acceptance criteria:

- Game setup, bidding, and card play fill the phone viewport without
  scrolling.
- The header and HUD are compact, the table is flexible, cards are smaller,
  and the contract picker fits on one row.

### E05 — Reliable online play

**US-030 — Keep the service available under abuse**

As an operator, I want the server to bound its resource use, so that a single
client cannot degrade or exhaust the service.

Acceptance criteria:

- API requests are rate limited per client, with a stricter limit on game and
  table creation or joining; excess requests receive `429` with
  `Retry-After`.
- API request bodies above a size limit receive `413`.
- The number of AI games and private tables is capped; beyond it, creation
  returns `503`.
- Idle games and tables are evicted after a configurable delay.
- Tomcat thread, connection, timeout, and header-size limits are set, and
  player names are limited to 30 characters.
- Defaults are configurable and documented in the README.

**US-031 — Ship the server as a native executable**

As an operator, I want to compile the application to a GraalVM native image,
so that it starts quickly and uses less memory.

Acceptance criteria:

- The build can produce a native executable with GraalVM 25, with the
  toolchain resolved automatically.
- The native build command is documented in the README.

## Improvement user stories

These stories come from the improvement list gathered while playing the
application. They are not implemented yet.

### Terminology

**US-032 — Call computer players “bots” everywhere**

As a player, I want computer-controlled players to be consistently called
“bots”, so that the vocabulary is the same throughout the application.

Acceptance criteria:

- All UI text, in every language, uses “bot” instead of “AI”.
- Classes, endpoints, and other code identifiers are renamed from “AI” to
  “bot”.

### Bot play

**US-033 — Bots do not waste an ace on an opponent's trump**

As a player, I want bots to avoid playing an ace on a trick already trumped by
the opposing team, so that my bot partner does not give away points.

Acceptance criteria:

- When an opponent has trumped the current trick and the bot cannot win it,
  the bot does not play an ace if another legal card is available.

**US-034 — Bots do not trump the first trick when defending**

As a player, I want bots outside the contract-winning team not to play trump
on the first trick, so that they keep their trumps to defend.

Acceptance criteria:

- On the first trick, a bot whose team did not win the bidding does not play
  trump unless it has no other legal card.

**US-035 — Bots support their partner's bid**

As a player, I want bots to follow common bidding conventions with their
partner, so that the team reaches sensible contracts.

Acceptance criteria:

- A bot raises its partner's bid by 20 in the same suit when it holds:
  - the jack of the bid suit; or
  - two aces in other suits and a few cards of the bid suit.
- A bot raises its partner's bid by 10 in the same suit when it holds:
  - one ace in another suit and the nine of the bid suit; or
  - two aces in other suits and no card of the bid suit.

**US-036 — Bots do not throw valuable cards on lost tricks**

As a player, I want bots to avoid playing high-value cards on a trick that
the other team will obviously win, so that points are not given away.

Acceptance criteria:

- When the trick is clearly won by the opposing team, a bot plays its
  lowest-value legal card.

**US-037 — Bots cash their aces in time**

As a player, I want bots not to hold on to their aces too long, so that the
aces are not trumped the next time their suit is played.

Acceptance criteria:

- A bot considers the risk of an ace being trumped when that suit is next
  played, and plays the ace earlier when the risk is high.

**US-038 — Plan better bot play**

As a player, I want a plan to make bots stronger, so that games against bots
are more challenging and bot partners more reliable.

Acceptance criteria:

- A written plan identifies the main weaknesses of the current bot, possible
  algorithms, and a way to measure the bot's win rate.
- The plan is split into implementable user stories.

The plan is in `docs/bot-play-plan.md`. The stories below implement it.

**US-047 — Measure bot strength in a bot arena**

As a developer, I want to play bots against each other on repeatable deals, so
that every bot improvement is proven by a measured win rate.

Acceptance criteria:

- Deals can be generated from a seed, and the same seed gives the same deals.
- A headless arena plays two bot strategies against each other, in classic
  Belote and in Contrée. It uses the duplicate format: every deal is played
  twice, with the teams swapping seats.
- The arena reports:
  - the average point difference per deal, with a 95% confidence interval;
  - the win rate in matches to 1,000 points;
  - the contract success rate and the coinche success rate;
  - the redeal rate;
  - the decision time per card.
- The arena runs through a dedicated Gradle task and is not part of
  `./gradlew test`. A short arena run stays in the normal test suite.
- A random legal-card bot is available as a baseline.

**US-048 — Separate bot decisions from the rules engine**

As a developer, I want bot strategies to see only what their player can see,
so that bots cannot cheat and strategies can be swapped.

Acceptance criteria:

- Bidding and card-play decisions go through a bot strategy interface. A
  strategy receives only its player's view:
  - its own hand and legal cards;
  - the auction;
  - the contract;
  - the tricks played so far, with who played each card.
- `GameBoard` and `BotPlayers` no longer contain strategy rules.
- The existing bot behaviour (US-033 to US-037) is unchanged: for the same
  seed, the arena gives the same results before and after the change.

**US-049 — Make the difficulty levels play differently**

As a solo player, I want the difficulty I choose to change how well the bots
play, so that the challenge matches my experience.

Acceptance criteria:

- Each difficulty level uses its own bot strategy. Until the Challenging
  strategy exists (US-056), both levels use the current strategy.
- Bots at private tables use the Challenging strategy.

**US-050 — Bots take contracts in classic Belote**

As a player, I want bots to take a contract when their hand is strong enough,
so that I am not forced to take every contract and deals are not redealt
needlessly.

Acceptance criteria:

- A bot scores its hand for a trump suit using:
  - the jack and nine of that suit;
  - the number of trumps;
  - its aces in other suits;
  - the belote (king and queen of trumps).
- In the first round, a bot accepts the upturned suit when its score reaches a
  threshold. In the second round, it chooses its best suit other than the
  upturned one when that suit's score reaches the threshold.
- In the arena, the new bidding beats the current bidding in point difference.
  The redeal rate and contract success rate are reported.

**US-051 — Bots bid in Contrée according to their hand**

As a player, I want bots to bid what their hand is worth in Contrée, so that
their contracts are realistic and they compete with the opponents.

Acceptance criteria:

- A bot estimates the points its hand can make in each trump suit. It opens
  only when the estimate reaches 80, at the level of the estimate.
- A bot overcalls an opponent's contract when its estimate is higher than the
  current contract.
- Partner support (US-035) still applies.
- In the arena, the new bidding beats the current bidding in point difference
  in Contrée.

**US-052 — Solve a round with all cards visible**

As a developer, I want a solver that finds the best play when all hands are
known, so that stronger bots can search ahead.

Acceptance criteria:

- Given four known hands, the trump suit, and the tricks already played, the
  solver returns the best result each team can force and the card that
  achieves it. The result includes the last-trick bonus (dix de der) and the
  belote.
- Tests on hand-built endgames show the solver's results are exact.
- A benchmark gives the time to solve a full round and a round from the
  fourth trick, on the JVM and in the native image.

**US-053 — Bots play to win and score tricks**

As a player, I want bots to win tricks cheaply and give points to their
partner, so that they play like sensible card players.

Acceptance criteria:

- Bots remember the cards played. They know which cards are masters, how many
  trumps remain, and which suits each player has shown to be void in.
- When the trick is not yet won by its partner, a bot wins it with its
  cheapest winning card, where that is possible and worth it.
- When its partner is sure to win the trick, a bot adds its highest-value
  card that it does not need later.
- When leading, a bot prefers its master cards. It avoids leading a suit in
  which it holds the ten without the ace.
- In the arena, the new card play beats the current card play in point
  difference.

**US-054 — Declaring bots manage their trumps**

As a player, I want a bot that holds the contract to take control with its
trumps, so that it makes its contract more often.

Acceptance criteria:

- A bot on the declaring team leads trumps while the opponents may still hold
  trumps and its team holds the master trump.
- A bot keeps its jack and nine of trumps to regain the lead, rather than
  using them on low-value tricks.
- In the arena, the contract success rate rises compared with the previous
  strategy, and the point difference is positive.

**US-055 — Bots coinche contracts they expect to defeat**

As a player, I want bots to coinche when they are confident of defeating the
contract, so that overbidding is punished.

Acceptance criteria:

- A defending bot coinches when its estimated defensive points make the
  contract very likely to fail.
- In the arena, coinches by bots succeed at least two times out of three, and
  coinching improves the point difference.

**US-056 — Challenging bots search before playing a card**

As an experienced player, I want Challenging bots to look ahead before
choosing a card, so that the game is a real challenge.

Acceptance criteria:

- To choose a card, a Challenging bot:
  1. samples many deals of the unseen cards, consistent with its own hand,
     the cards played, and the voids shown;
  2. solves each sample with the solver (US-052);
  3. plays the card with the best average result.
- A bot uses only information its player can see.
- A bot chooses a card within a configurable time budget, 200 ms by default,
  on the JVM and in the native image.
- With a fixed seed, a bot's decisions are repeatable.
- In the arena, the Challenging strategy beats the Relaxed strategy in point
  difference in both variants. The lower bound of the 95% confidence interval
  is above zero.

### Table presentation

**US-039 — Fit the table on a laptop screen**

As a player on a laptop, I want the table and the UI to fit my screen, so that
I can play without scrolling or zooming out.

Acceptance criteria:

- On typical laptop screen sizes, the whole table, the player's hand, and the
  game controls are visible without scrolling.

**US-040 — Animate bidding at private tables**

As a player at a private table, I want the same bidding animations as in bot
games, so that I can follow each player's decision.

Acceptance criteria:

- The bidding animations of US-021 are also shown at private tables.

**US-041 — Collect tricks automatically**

As a player, I want completed tricks to be collected automatically after a
short delay, so that I can see the cards without having to press a button.

Acceptance criteria:

- The “pick up the trick” button is removed.
- A completed trick stays visible long enough for players to see the cards,
  then is collected with an animation.

**US-042 — Play the last trick automatically**

As a player, I want the last trick to be played automatically, so that I do
not have to play a card that is my only choice.

Acceptance criteria:

- When each player has one card left, the application plays them
  automatically, one after the other, without waiting for the players.

### Private tables

**US-043 — Choose seats when starting with bots**

As a private table owner who starts a game without all players, I want the
players to choose their positions at the table, so that we can pick our
partners.

Acceptance criteria:

- Before a game starts with bots, the human players can choose their seats.
- Bots take the remaining seats.

### Scoring

**US-044 — Score a capot**

As a player, I want a team that takes every trick to receive the capot score,
so that the scoring follows the rules.

Acceptance criteria:

- A team that takes all the tricks of a round scores 250 instead of 162.
- In Coinchee/Contree, the team also scores its bid.
- Belote/Rebelote adds 20 points to the declaring team.

**US-045 — Accumulate scores across rounds**

As a player, I want team scores to accumulate between rounds in bot games and
at private tables, so that we play a full match.

Acceptance criteria:

- Team scores are added up round after round, both in bot games and at
  private tables.

**US-046 — Win the match at 1,000 points**

As a player, I want the first team to reach 1,000 points to win the match, so
that the match has a clear end.

Acceptance criteria:

- The match ends when a team reaches 1,000 points, both in bot games and at
  private tables, and the winning team is announced.

### Accounts and history

**US-057 — Sign in with an OAuth provider**

As a player, I want to sign in with an existing Google or GitHub account, so
that the game can remember my matches without a new password.

Acceptance criteria:

- The home screen offers "Sign in with Google" and "Sign in with GitHub" for
  each configured provider, and nothing when none is configured.
- The first sign-in creates an account named after the provider's profile
  (name, else login). Later sign-ins with the same provider account find it.
- When signed in, the home screen shows the player's name and a "Sign out"
  button, and the name is suggested when creating or joining a table.
- Guests can still play every mode without signing in.
- Accounts are stored in MariaDB (PostgreSQL until ADR-002), created by a
  Flyway migration.
- Provider credentials and the database come from environment variables,
  documented in the README with the Docker Compose setup.
- New texts are translated into French and Dutch.

**US-058 — Record finished matches**

As a signed-in player, I want my finished matches recorded, so that I can look
back at them. Criteria in the design document.

**US-059 — See my match history and statistics**

As a signed-in player, I want to see my results, so that I can follow my
progress. Criteria in the design document.

## Roadmap after US-059

Every story up to US-059 is delivered. The stories below are grouped into
ten phases, in the recommended order. Each phase can ship on its own.

| Phase | Goal | Stories |
| --- | --- | --- |
| 1 — Complete the rules | Play Belote as it is played at a real table | US-060 to US-064 |
| 2 — Learn by playing | Help players improve, reusing the solver | US-065 to US-067 |
| 3 — Compete and connect | Give signed-in players reasons to come back | US-068 to US-072 |
| 4 — Reach more players | Install the game and play it without a mouse | US-073 to US-074 |
| 5 — Accounts and privacy | Keep my history under my own name, and control my data | US-075 to US-084 (US-084 supersedes US-075, US-077 and US-079, ADR-005; US-076, US-078 and US-080 dropped or merged, ADR-004) |
| 6 — A playful, cartoon table | Make the table graphical and entertaining | US-086 to US-100 (build US-094 first, with US-086) |
| 7 — A friendly, welcoming game | Remove first-minute friction and add warmth | US-101 to US-115 (build US-101 to US-103 first; US-154 later changes the one-tap start of US-101 and US-102) |
| 8 — A hub and one table | Replace 13 views and three game screens with four tabs and one table | US-116 to US-125 (build US-116 and US-117 first) |
| 9 — An Android app | Install Beelot from Google Play as a full-screen app around the website | US-127 to US-129 (build US-127 first, then US-129 before US-128) |
| 10 — Contrée counting and target | Count the bid for the team that wins it, and play Contrée to 2,000 by default | US-130 |
| 11 — Know which version runs | Show the running version and link to its release notes | US-131 |
| 12 — A home on GitHub Pages | Give `mederel.github.io/beelot` a page that presents Beelot and how to install it | US-132 |
| 13 — More than Debian | Install and run the server on other Linux systems, one package format at a time | US-133 to US-138, then US-143 (build them in order; each ships alone) |
| 14 — A more natural deal | Start a match at a random seat, and deal and sort the cards the way a real table does | US-139 to US-140 (independent; each ships alone) |
| 15 — A game that holds on a bad connection | Keep playing, and know what is happening, when the network is poor | US-141 to US-142 (US-141 delivered) |
| 16 — Better at the table | Resume online matches, undo, pace, explain the bots, unlock themes and play a daily deal | US-145 to US-150 (independent; each ships alone) |
| 17 — Running Beelot | See that the server is healthy and keep its data safe | US-151 to US-153 (build US-151 first) |
| 19 — Tables that survive a restart | Keep games through a deploy; the table as a state machine that streams its moves | US-165 to US-171 (ADR-006; build in order, each ships alone) |
| 20 — Hardening and consistency | Fix the security, performance and consistency gaps found by a code review of the server and the frontend | US-172 to US-197 (independent; US-172 to US-176 first; US-179 only after a release) |
| 22 — A screen that fits every device | Test the layout on the phones, tablets and desktops that exist, in three engines, three languages and on real devices | US-201 to US-210 (build US-201 first; the others are independent and each ships alone) |

Why this order:

- **Rules before features.** Players who know the game will miss the
  announcements (tierce, cinquante, cent, carré). They change the scoring, so
  they must come before ratings (US-068); otherwise ratings would be based on
  incomplete rules.
- **Coaching reuses the solver.** The double-dummy solver (US-052) and the
  sampling strategy (US-056) already compute the best play. A hint and a
  round review mostly need UI.
- **Competition needs players.** Ratings, leaderboards, and friends only make
  sense once public matchmaking has steady traffic.
- **Privacy before publishing names.** Phase 5 does not depend on the other
  phases. The privacy stories (US-081 to US-083) should ship before the
  leaderboard (US-069) shows players' names to everyone.

### Phase 1 — Complete the rules

**US-060 — Declare announcements**

As a player, I want to declare tierce, cinquante, cent, and carrés, so that
the game follows the full Belote rules.

Acceptance criteria:

- During the first trick, a player can declare sequences (tierce: 20,
  cinquante: 50, cent: 100) and carrés (jacks: 200, nines: 150, aces, tens,
  kings, queens: 100).
- Only the team with the best announcement scores its announcements. The
  best is the highest value, then the longest sequence, then the highest
  card, then the trump sequence; the first declarer wins remaining ties.
- Announcements are shown to every player at the end of the first trick, and
  counted in the contract outcome and in the round breakdown (US-009).
- A table option turns announcements on or off before the game starts. They
  are on by default.
- The rules reference (US-011) explains them.
- New texts are translated into French and Dutch.
- Delivered: design in
  `docs/superpowers/specs/2026-10-21-announcements-design.md`. Players opt in
  on their first card; scoring is FFB-style, so Belote and announcements count
  towards the contract (in Classic, the taker must beat the defence's total).

Functional tasks:

- ~~Confirm the rule source for announcement values, ties, and whether
  announcements count towards making the contract.~~ FFB-style scoring (see
  the design).

**US-061 — Bots declare and use announcements**

As a player, I want bots to declare their announcements and take them into
account, so that they play by the same rules as me.

Acceptance criteria:

- Bots always declare their announcements; bidding estimates include them.
- Bots use the cards revealed by the opponents' announcements, in card
  memory and in the Challenging bot's samples (US-056).
- The solver (US-052) scores announcements and judges a Classic contract by
  the US-060 rule: the taker's total, Belote included, must beat the
  defence's (today `SamplingStrategy` still checks card points ≥ 82 without
  Belote).
- In the arena, bidding with announcements beats bidding without them in
  point difference.
- Delivered: design in
  `docs/superpowers/specs/2026-10-22-bot-announcements-design.md`. In Contrée,
  counting announcements gains +9.95 ± 1.62 points per deal over
  `no-announcement-bidding`; in Classic the difference is within noise. The
  arena plays with announcements by default (`-Pannouncements=off`).

**US-062 — Choose the match target**

As a table owner or solo player, I want to choose how many points win the
match, so that a match fits the time we have.

Acceptance criteria:

- Before the game, the player chooses 500, 1,000 (default), 1,500, or 2,000
  points, using a button group (US-028).
- The target is shown during the game and used to end the match (US-046).
- Public matchmaking (US-017) stays at 1,000 points.
- The match history records the target of each match.
- New texts are translated into French and Dutch.
- Delivered: design in
  `docs/superpowers/specs/2026-10-22-match-target-design.md`. The target is
  chosen in the solo and pass-and-play setup and by a private table's owner
  in the lobby; the score line reads "· to 1,500"; Flyway V10 adds
  `match_record.target` (older matches read as 1,000) and the export and the
  statistics' recent matches carry it.

**US-063 — Play all trumps and no trumps in Contrée**

As an experienced player, I want to bid all trumps (tout-atout) and no trumps
(sans-atout) in Contrée, so that I can play my strongest hands.

Acceptance criteria:

- In Contrée, a player can bid tout-atout or sans-atout in addition to the
  four suits. A bid must still be higher in value than the previous one
  (FFB §4.1).
- Tout-atout: every suit uses the trump order and values. Sans-atout: every
  suit uses the plain order and values.
- Legal-move rules, trick resolution, belote, capot, and scoring are adapted
  to both contracts, and each has rule-engine tests.
- A table option turns them on or off before the game starts. It is on by
  default, and public matchmaking (US-017) always plays with it.
- The rules reference explains them.
- New texts are translated into French and Dutch.
- Delivered: design in
  `docs/superpowers/specs/2026-10-23-all-trumps-design.md`. Scales follow
  FFB §11: sans-atout A 19, 10 10, K 4, Q 3, J 2; tout-atout J 13, 9 9, A 6,
  10 5, K 3, Q 2; both total 162 with the dix de der. A bid must be higher in
  value than the previous one, so there is no same-value overcall. The
  option is chosen in the solo and pass-and-play setup and by a private
  table's owner in the lobby; Flyway V11 adds `match_record.all_trumps`.
  Bots play both contracts but do not bid them yet (US-064).

Functional tasks:

- ~~Confirm the point scales of tout-atout and sans-atout used by the rule
  source.~~ FFB §11 scales (see the design).

**US-064 — Bots bid and play all trumps and no trumps**

As a player, I want bots to bid and play tout-atout and sans-atout, so that
they use the whole Contrée auction.

Acceptance criteria:

- Bots estimate tout-atout and sans-atout hands and bid them when the
  estimate is the best.
- The solver and the Challenging bot handle both contracts.
- In the arena, Contrée bots with the new contracts beat bots without them in
  point difference.
- Delivered: design in
  `docs/superpowers/specs/2026-10-24-bot-all-trumps-design.md`. The tout-atout
  and sans-atout estimates are fitted on bot play by least squares
  (`./gradlew fitEstimates`), the coinche estimate against them on 162 less
  the taker's total; bots bid them with a margin of 25 and leave a partner's
  TA/SA contract alone. Under tout-atout the trump tactics no longer apply, so
  bots cash masters and use their jacks. The arena plays with the option on
  (`-PallTrumps`); `current` beats `no-all-trumps-bidding` by +2.40 ± 0.99
  and +2.72 ± 1.02 points per deal on two seeds.

### Phase 2 — Learn by playing

**US-065 — Ask for a hint**

As a learning player, I want to ask which card or bid is best, so that I can
improve while I play.

Acceptance criteria:

- In solo games, a "Hint" button highlights the card or bid that the
  Challenging bot would choose, using only the player's view.
- The hint gives a short reason ("Win the trick cheaply", "Give points to
  your partner", "Lead trumps").
- Hints are not offered in online games.
- New texts are translated into French and Dutch.

**US-066 — Review a finished round**

As a player, I want to replay the tricks of the last round, so that I can
understand what happened.

Acceptance criteria:

- From the round result, the player can step through the tricks one by one,
  seeing who played each card and who won the trick.
- In solo games, all four hands are shown during the review. In online
  games, only the cards that were played are shown.
- New texts are translated into French and Dutch.

**US-067 — See my costly mistakes**

As a learning player, I want the review to point out the cards that cost my
team points, so that I learn from my mistakes.

Acceptance criteria:

- In a solo-game review, the solver compares each of my cards with the best
  card for the same situation.
- Cards that lost my team ten or more points are marked, with the better
  card and the number of points lost.
- The analysis runs on the server within a time budget, without blocking
  the next round.
- New texts are translated into French and Dutch.

Delivered: design in `docs/superpowers/specs/2026-11-07-costly-cards-design.md`. `GET /api/tables/{id}/analysis` runs the
double-dummy solver on the finished round of a solo table (4 s budget, newest cards first); the review marks the
costly cards with the better card and the points lost.

### Phase 3 — Compete and connect

**US-068 — Earn a rating in public games**

As a competitive signed-in player, I want a rating that changes with my
public-game results, so that I can measure my level.

Acceptance criteria:

- Signed-in players have a rating per variant. It changes after each
  finished public match (US-017) based on the result and on the ratings of
  both teams.
- Matches with bots, private tables, and abandoned matches do not change the
  rating.
- The rating is shown on the statistics page (US-059) with its history.
- New texts are translated into French and Dutch.

Delivered: design in `docs/superpowers/specs/2026-11-07-glicko-rating-design.md`. Glicko-2 ratings per account and
variant, updated when a finished public match with four human players is stored; `GET /api/ratings`; a Rating panel on
the statistics page with provisional marking and a history line. Not yet in the data export (`beelot-export-2`).

**US-069 — See the leaderboard**

As a competitive player, I want a leaderboard of the best-rated players, so
that I can compare myself with others.

Acceptance criteria:

- A leaderboard page lists the top 50 players per variant with their rating
  and number of matches. Players need at least ten rated matches to appear.
- A signed-in player sees their own rank even when it is outside the top 50.
- A player can hide themselves from the leaderboard in Settings.
- New texts are translated into French and Dutch.

Delivered: design in `docs/superpowers/specs/2026-11-07-leaderboard-design.md`. `/leaderboard` lists the top 50 per
variant (ten rated matches needed), the viewer's own rank is told even beyond the top 50, and Settings has a "Show me on
the leaderboard" switch.

**US-070 — Invite my friends**

As a signed-in player, I want to keep a list of friends and invite them to my
table, so that I don't have to send a code every time.

Acceptance criteria:

- A player can add a friend by sharing a personal friend link; both players
  must accept.
- A table owner can invite online friends from the lobby; the friend gets
  a notification in the app and can join in one click.
- A player can remove a friend at any time.
- New texts are translated into French and Dutch.

Delivered: design in `docs/superpowers/specs/2026-11-07-friends-design.md`. A personal friend link, requests the owner of
the link accepts, a friends list on the Crew page, invitations from a table's lobby that arrive as a banner with a
one-click join, and removal at any time.

**US-071 — Watch a game**

As a player, I want to watch a game at a friend's table, so that I can learn
or wait for a seat.

Acceptance criteria:

- A table owner can allow spectators before the game starts.
- Spectators see the played cards, the bids, and the scores, but never a
  player's hand.
- Spectators cannot send reactions; seated players see how many spectators
  are watching.
- New texts are translated into French and Dutch.

Delivered: design in `docs/superpowers/specs/2026-11-07-spectators-design.md`. The owner of a private table allows
spectators in the table rules; people watch with the invitation code ("Watch this table"); seated players see the count.

**US-072 — Choose my display name**

As a signed-in player, I want to change the name shown to other players, so
that I am not forced to use my provider's profile name.

Acceptance criteria:

- A signed-in player can change their display name in Settings; it follows
  the existing name rules (at most 30 characters).
- The new name is used at tables, in match history, and on the leaderboard.
- New texts are translated into French and Dutch.

Delivered: design in `docs/superpowers/specs/2026-11-07-display-name-design.md`. Settings has a name form for signed-in
players; `PUT /api/account/name` applies the player-name rules (required, 30 characters).

### Phase 4 — Reach more players

**US-073 — Install the game on my phone**

As a mobile player, I want to install Beelot from the browser, so that I can
start it like an app.

Acceptance criteria:

- The application is an installable Progressive Web App, with a manifest and
  icons.
- After the first visit, the shell, the rules reference, and the tutorial
  load without a network connection; online modes explain that a connection
  is needed.
- New texts are translated into French and Dutch.

Delivered: design in `docs/superpowers/specs/2026-11-07-install-a11y-design.md`. A web manifest, 192 and 512 icons and a
service worker (`sw.js`) keep the shell; an offline note says that games need a connection.

**US-074 — Play with the keyboard and a screen reader**

As a player who doesn't use a mouse, I want to play every action with the
keyboard and hear the game through a screen reader, so that the game is
accessible to me.

Acceptance criteria:

- Cards, bids, and every game control can be reached and used with the
  keyboard, with a visible focus.
- Game events (bids, cards played, trick winner, round result) are announced
  through a live region.
- An accessibility audit of the main screens reports no serious issue.
- New texts are translated into French and Dutch.

Delivered: same design. `game-events.js` turns table changes into spoken events (`#game-live`), a skip link and a global
visible focus were added, and an audit of home, solo table, auction, rules, settings and the lobby found no unnamed
control, duplicate id or missing landmark.

### Phase 5 — Email accounts and privacy

Any player can create an account, and every player controls their data. The
stories follow the GDPR (RGPD).

Accounts are managed by Spring. There are no passwords and no email addresses:
a player signs in with a passkey only (US-084, ADR-005, which supersedes
ADR-004). The email links, Google and GitHub of US-075, US-077 and US-079 were
delivered first, then removed by US-084; US-081 to US-083 are delivered and
kept.

Shared rules for every story in this phase:

- Every page and API is served over HTTPS only, with HSTS. The session cookie
  is `Secure`, `HttpOnly` and `SameSite=Lax`.
- Session ids, passkey challenges and credential ids never appear in logs,
  error messages, URLs sent to third parties, or analytics.
- The security baseline is NIST SP 800-63B at assurance level 1. Beelot holds
  no payment data, so PCI DSS does not apply (ADR-004).
- New texts are translated into French and Dutch.

**US-075 — Create an account with my email address**

Superseded by US-084 (ADR-005): delivered, then removed with every email
address. The text below is the delivered story.

As a player without a Google or GitHub account, I want to create an account
with my email address, so that my matches are recorded.

Acceptance criteria:

- The home screen offers "Sign in", which asks for an email address and also
  offers Google and GitHub. There is no separate registration form: the first
  link opened creates the account.
- Spring emails a sign-in link. The link works once and expires after 15
  minutes. Only a hash of the token is stored.
- The link opens a page where the player confirms with a button, so that mail
  scanners that open links cannot use up the token.
- Opening the link proves the address: no separate confirmation is needed
  (this replaces US-076). Links never opened create no account; expired tokens
  are purged.
- The answer to a request is always "check your inbox", whether or not the
  address has an account.
- On the first sign-in, Spring creates the `account` row with a random
  pseudonym such as "Swift Otter 42", in English, French or Dutch, at most 30
  characters, and stores the email address in a table of its own (data
  minimisation). US-072 lets players change their name.
- Account creation is based on the performance of a contract, so no
  pre-ticked box and no marketing consent are involved. The link to the
  privacy policy on the sign-in form is added with that page (US-083).
- Google and GitHub sign in as direct OAuth providers. Beelot asks for the
  user id only (the `openid` scope for Google, no scope for GitHub) and keeps
  no name or email address from them.
- Link requests are rate limited per email address and per IP address, so
  that the form cannot flood an inbox; the player sees a message when the
  limit is reached.
- Delivered: design in
  `docs/superpowers/specs/2026-10-10-email-link-sign-in-design.md`.

**US-076 — Confirm my email address**

Merged into US-075 (ADR-004), and delivered with it: opening the sign-in link
confirms the address.

**US-077 — Keep my sessions safe**

Superseded by US-084 (ADR-005), which keeps its session rules: a new session id
on sign-in, 7 days idle, 30 days at most, the last sign-in shown.

As a signed-in player, I want my sessions to end when I stop playing and to
see when I last signed in, so that nobody else uses my account unnoticed.

Acceptance criteria:

- A successful sign-in creates a new session id (no session fixation).
- A session ends after 7 days without any request, and lasts at most 30 days.
- Signing out ends the session.
- The page shows when the last sign-in happened, so the player can spot
  unexpected access.
- Delivered: sessions get a new id on sign-in (Spring Security's default), the
  servlet timeout ends idle sessions after 7 days, and `SessionLifetimeFilter`
  ends any session 30 days after its sign-in. The home screen shows the latest
  sign-in other than the current one: a later one made elsewhere, or else the
  one before (`account.previous_sign_in_at`, also in the data export).

**US-078 — Reset a forgotten password**

Dropped (ADR-004): there are no passwords.

**US-079 — Change my email address**

Superseded by US-084 (ADR-005): Beelot no longer holds an email address.

As a player who signs in with an email link, I want to change my email
address, so that I can still sign in when I change mailbox.

Acceptance criteria:

- An "Account" section in Settings lets email-link players enter a new
  address.
- The new address is used only after a link sent to it is opened, with the
  rules of US-075. Until then, the old address keeps working.
- The old address is notified of the change.
- An address that already belongs to another account is refused without
  revealing it: the new address receives a notice instead of a link.
- Google and GitHub accounts do not see this option.
- Delivered: design in
  `docs/superpowers/specs/2026-10-15-change-email-design.md`. Confirming the
  change ends every session of the account and signs in the browser that
  confirmed it.

**US-080 — Protect my account with a second factor**

Dropped for now (ADR-004): an email link is as strong as the player's
mailbox, and Google and GitHub offer their own second factors. Passkeys come
back as a sign-in method of their own (US-084).

**US-081 — Delete my account**

As a signed-in player, I want to delete my account, so that the game no longer
keeps my personal data (GDPR article 17).

Acceptance criteria:

- Settings offers "Delete my account". It asks the player to sign in again
  with their passkey when their last sign-in is more than 10 minutes old, and
  to confirm.
- Spring deletes the player's `account` row, passkey, security events and
  sessions.
- Finished matches stay in other players' history, but the deleted player's
  seats show "Deleted player" and no longer link to an account.
- Backups containing the account are overwritten within the backup retention
  period stated in the privacy policy.
- Delivered: design in
  `docs/superpowers/specs/2026-10-13-gdpr-privacy-design.md`.

**US-082 — Download my data**

As a signed-in player, I want to download the data the game keeps about me, so
that I can see it and take it elsewhere (GDPR articles 15 and 20).

Acceptance criteria:

- Settings offers "Download my data". It returns a JSON file with the account
  details (display name, creation date, the passkey's creation and last-use
  dates, never its public key or credential id), the sign-in history and every
  recorded match of the player.
- The export is available only to the signed-in owner. It is limited to one
  per hour.
- Delivered: design in
  `docs/superpowers/specs/2026-10-13-gdpr-privacy-design.md`.

**US-083 — Know how my data is handled**

As a player, I want to read how my personal data is used and kept, so that I
can trust the game with it.

Acceptance criteria:

- A privacy policy page, linked from the home screen and the sign-in form,
  states:
  - the data controller and a contact address;
  - the data stored, the purposes and the legal bases;
  - the processors: hosting only;
  - the retention periods, the player's rights, and the right to complain to
    the CNIL.
- A data processing agreement is signed with the hosting provider (GDPR
  article 28).
- Retention periods are enforced by a scheduled job in Spring:
  - passkeys of sign-ups never finished after 1 day;
  - accounts without a sign-in for 3 years, with their passkey, without a
    warning;
  - Spring's security events after 12 months.
- Spring records security events without credential ids or challenges:
  sign-up, sign-in, failed sign-in, sign-out, session expiry, rate-limit
  refusal, export and deletion. Each event stores the account when known, the time, the IP
  address and the outcome.
- Beelot sets only the session cookie and the CSRF cookie. They are strictly
  necessary, so no cookie banner is needed; the policy lists them.
- The data breach procedure (who decides, notifying the CNIL within 72 hours,
  informing players) is documented in `docs/`.
- Delivered: design in
  `docs/superpowers/specs/2026-10-13-gdpr-privacy-design.md`; breach procedure
  in `docs/privacy/data-breach-procedure.md`.

**US-084 — Sign in with a passkey**

As a player, I want to sign in with a passkey, so that I don't need a mailbox,
a password, or a Google or GitHub account to play under my own name.

Acceptance criteria:

- Passkeys are the only way to sign in. Email links, Google, GitHub and the
  SMTP sender are removed, and every existing account is deleted by the rules
  of US-081 (Flyway V8): there is no migration path.
- The sign-in form offers "Sign in with a passkey" and "Create an account".
  Signing in needs no user name: the browser offers the Beelot passkey.
- Before the passkey is created, the form warns that it is the only way to
  sign in and that losing it loses the account, with no recovery.
- An account has exactly one passkey, created at sign-up. It cannot be added,
  replaced or removed later. There is no recovery of any kind.
- Registration requires a discoverable credential and user verification. The
  account gets a random pseudonym (US-075), which is the passkey's display
  name.
- Spring Security provides the WebAuthn flow (`webAuthn()`), with its JDBC
  repositories on MariaDB. Beelot refuses a sign-in whose signature counter
  does not go up.
- Beelot stores the passkey's public key, signature counter and creation and
  last-use dates. No biometric data and no private key leave the player's
  device.
- The sessions keep the rules of US-077.
- Sign-up and sign-in ceremonies are limited to 30 an hour per IP address, and
  recorded as security events (US-083). A failed sign-in never says why.
- The data export (US-082) shows the passkey's dates only. Deleting the
  account (US-081) deletes the passkey; the retention job (US-083) deletes
  accounts after 3 years without a sign-in, and the passkeys of sign-ups never
  finished after a day.
- The pages are translated into English, French and Dutch, and the flow is
  checked in the native image (US-031).
- Design in `docs/superpowers/specs/2026-10-19-passkeys-only-design.md`
  (ADR-005).

### Phase 6 — A playful, cartoon table

The look is playful and cartoonish: thick outlines, saturated colours, rounded
shapes, bouncy motion. Every story honours the effects level of US-094.

**US-086 — Give the table a cartoon look**

As a player, I want a bold, cartoon-style table and cards, so that the game
looks fun the moment it opens.

Acceptance criteria:

- The table has a halftone-textured felt, a chunky painted rim, hard offset
  shadows and rounded, ink-outlined shapes (comic-book style).
- Cards have twelve unique illustrated court cards (jack, queen, king; comic
  royals with one personality per suit) with outlines and clean pips, and a
  designed card back.
- Suits stay distinguishable without colour alone.
- The colours, outlines, radii and shadows are CSS custom properties, so that
  US-087 can swap them.
- The table stays fully visible on a laptop screen (US-039) and on a phone.

**US-087 — Choose a table theme**

As a player, I want to pick a table and card-back style in Settings, so that I
can make the game mine.

Acceptance criteria:

- Settings offers at least three themes (for example Classic green, Midnight
  and Sunset), each with its own card back.
- The choice is remembered in the browser and applies to the bot, private and
  pass-and-play tables.
- New texts are translated into French and Dutch.

**US-088 — Meet my opponents**

As a player, I want every seat to have an illustrated avatar and a
personality, so that the bots feel like characters.

Acceptance criteria:

- Each seat shows a cartoon avatar. The three bots look different, and each
  player's avatar is stable for the whole match.
- Avatars react to the game: thinking, pleased, annoyed, celebrating.
- Bots say short in-character lines at the table (for example after a big
  trick or a coinche); they never reveal their hand.
- New texts are translated into French and Dutch, and use "bot", not "AI".

**US-089 — Make card play feel physical**

As a player, I want cards that fan out, lift, tilt and land with weight, so
that playing them is satisfying.

Acceptance criteria:

- My hand fans out in an arc. A card lifts and tilts when hovered or touched.
- Tapping an illegal card makes it shake and shows why; legal cards are
  visibly distinct.
- A played card flies to the table, squashes on landing and rests at a slight
  random angle. The winning card of a trick pops.
- The animations build on the trick collection of US-041.

**US-090 — Celebrate great moments**

As a player, I want big plays to be celebrated, so that wins feel rewarding.

Acceptance criteria:

- A cartoon banner and a burst of confetti or stars mark a won round, a capot,
  belote and rebelote, and the match victory.
- A broken contract and a successful coinche have their own distinct effects.
- Each effect has a matching synthesised sound (US-027).
- Effects never hide the cards or delay the next action by more than two
  seconds.

**US-091 — Watch the score move**

As a player, I want scores that count up and a progress bar, so that I follow
the match at a glance.

Acceptance criteria:

- Round and match scores count from the old value to the new one.
- A progress bar shows each team's distance to the match target (US-062).

**US-092 — Enjoy a livelier home screen**

As a player, I want an animated home screen, so that the first impression is
fun.

Acceptance criteria:

- An animated shuffle or deal replaces the static suit icons of the hero.
- Mode cards bounce on hover and press.
- A short transition leads from the home screen to the table.

**US-093 — End the match with a show**

As a player, I want an end-of-match screen with a recap, so that finishing a
game feels like an event.

Acceptance criteria:

- The winning team is shown on a cartoon podium, with the final scores.
- A recap shows the number of rounds, the biggest round and the announcements
  of the match.
- "Play again" and "Home" buttons are offered.

**US-094 — Control the effects**

As a player, I want to turn the effects down, so that the game stays
comfortable and fast.

Acceptance criteria:

- Settings offers an effects level: Full, Reduced or Off, separate from the
  sound setting.
- The default follows `prefers-reduced-motion`.
- At Reduced, movement is replaced by short fades; at Off, state changes are
  instant.
- Every effect of US-086 to US-093 honours the level.
- The animations stay smooth on a mid-range phone.
- New texts are translated into French and Dutch.
- Later stories add their effects through the patterns in
  `docs/superpowers/specs/2026-10-31-effects-level-design.md`.

**US-095 — Read the suits at a glance**

As a player who struggles to tell the suits apart, I want large, distinct suit
symbols on the cards, so that I can identify every suit without effort.

Acceptance criteria:

- Each suit has a large, bold symbol in the top-left index of the card. The
  centre symbols and the bottom-right index are removed: number cards and aces
  have a plain centre. The
  symbols are much bigger than the rank letters beside them.
- The four suits differ by shape, not only by colour, and the symbols are
  distinct from one another at a small size: for example spades and clubs are
  not mistaken, and hearts and diamonds are not mistaken.
- Red and black keep a high contrast against the card face (WCAG AA at least).
- The symbols apply to the hand, the trick, the contract at the bidder's seat
  (US-099) and the bidding buttons. They have a single size and keep the usual
  red (hearts, diamonds) and black (spades, clubs); there is no Settings option
  for size or colours.
- The suit names stay available to screen readers (US-074).
- New texts are translated into French and Dutch.

**US-096 — Keep the match score in view**

As a player, I want the score of the whole match to stay visible during the
game, so that I always know how close each team is to winning.

Acceptance criteria:

- A score bar stays on screen for the whole game: while dealing, bidding,
  playing tricks and between rounds. It shows the match score of each team and
  the match target (US-062), and names my team.
- It is shown in bot games, at private tables and in pass-and-play, and it
  never scrolls out of view or hides the cards, on a laptop screen (US-039) and
  on a phone.
- It also shows the points of each team so far in the round. The contract is
  not repeated there: it is shown at the bidder's seat (US-099).
- Both values update as soon as a round ends. The count-up animation is added
  by US-091.
- It is exposed to screen readers as a live region that announces changes
  without interrupting play (US-074).
- New texts are translated into French and Dutch.

**US-097 — Show the dealer with a symbol**

As a player, I want the dealer marked by a symbol rather than a letter, so that
I recognise the dealer whatever language the game is in.

Acceptance criteria:

- The dealer marker is a pictogram, for example a dealer button or a hand
  holding a deck, with no letter and no text in it.
- It looks the same in English, French and Dutch, in bot games, at private
  tables and in pass-and-play.
- It is large enough to recognise at a glance and does not rely on colour
  alone, and it fits the cartoon style of US-086.
- It moves to the next seat when the deal passes, with a short animation
  (US-094 applies).
- Hovering it, or focusing it, still shows the translated text "Dealer", and
  screen readers still announce "Dealer" (US-074).

**US-098 — Show suit symbols next to suit names**

As a player, I want every suit named in the text to appear with its symbol, so
that I recognise the suit at a glance and without reading the word.

Acceptance criteria:

- Wherever the text names a suit, the suit symbol is shown next to the name,
  with the symbol first (for example "♠ Spades"): the trump line, the contract
  and the current contract, the bid and trump calls, the hints (US-065), the
  table messages and the tutorial.
- Where the symbol is already shown with a name close by (a call bubble, a
  bidding button), the name may be dropped when the symbol is enough.
- The symbol uses the style of US-095.
- The symbols come from one shared function next to `suitName`, so that every
  sentence uses the same display, in English, French and Dutch.
- Screen readers read the suit name once, not the name and the symbol
  (US-074).
- Existing translations are not duplicated: the suit names stay in the
  language files.

**US-099 — Show the contract at the bidder's seat**

As a player, I want the ongoing bet printed next to the avatar of the player
who made it, so that I see at once who is playing which contract, without
looking elsewhere on the screen.

Acceptance criteria:

- The current contract (value and trump suit in Contrée, the trump suit in
  classic Belote; with the suit symbol of US-098) appears next to the avatar of
  the player who holds it, as a badge that bounces when it is set or raised.
- During bidding the badge follows the highest bid: it moves to the new bidder
  when a bid is raised. Players who passed show nothing.
- Once the bidding ends the badge stays at the taker's seat for the whole
  round, with a mark when the contract is coinched or surcoinched.
- The contract is no longer printed anywhere else on the screen: the contract
  summary line, the current contract label and the trump line are removed, in
  bot games, at private tables and in pass-and-play. The score bar (US-096)
  does not repeat it.
- The badge is exposed to screen readers as part of the seat, naming the
  player, the value and the suit (US-074).
- Nothing is shown before the first bid.
- New texts are translated into French and Dutch.

**US-100 — Give the home page and its menus the cartoon look**

As a player, I want the home page and every menu to share the cartoon style of
the table, so that the whole game feels like one playful world and not a plain
website with a cartoon table inside.

This is a restyle only: no screen, option or behaviour changes. It builds on the
home-screen animation of US-092 and supersedes it where they overlap (the hero
and the mode cards).

Acceptance criteria:

- The home page hero and the mode cards use the table's visual language
  (US-086): thick ink outlines, saturated colours, rounded shapes, halftone
  texture and hard offset shadows, in the manner of stickers or comic panels.
  Each mode card has a distinct, illustrated look and keeps its label.
- The header and navigation follow the same style: the brand, the links and the
  current-page indicator are outlined stickers, and the header stays usable on
  a phone.
- The menus (bot setup, private tables, rules, settings, statistics and
  privacy) have cartoon panels and headings. Choice buttons, form fields,
  toggles and selects look and behave like the table's controls, with a clearly
  different selected state that does not rely on colour alone.
- Buttons and links come from one cartoon component set (primary, secondary,
  danger, disabled, pressed) shared by the home page, the menus and the table,
  and the bidding and match-end screens (US-093) use it too.
- The colours, outlines, radii and shadows are the table's CSS custom properties,
  so the table theme chosen in Settings (US-087) restyles the home page and the
  menus as well.
- Every effect (hover and press bounce, transitions, ambient motion) honours
  the effects level of US-094: movement at Full, short fades at Reduced,
  instant changes at Off.
- Every screen fits a phone and a laptop without horizontal scroll, and
  touch targets stay large enough on a phone.
- Accessibility is kept (US-074): text and controls keep a sufficient contrast
  in every theme, the focus indicator stays visible against the new outlines
  and shadows, everything stays operable with the keyboard, and the heading
  structure, labels and landmarks seen by screen readers are unchanged.
- New texts are translated into French and Dutch.

### Phase 7 — A friendly, welcoming game

A UX review of the home page, the bot setup and the table on a 375px phone found
that a newcomer meets friction before the first card: the main action is below
the fold, "quick game" asks four questions, and the phone table hides the cards
it asks about. These stories remove that friction and add warmth. They keep the
cartoon look of US-086 to US-100, and every effect honours the effects level of
US-094. Build US-101 to US-103 first.

**US-101 — Play in one tap**

As a new visitor on a phone, I want a single prominent "Jouer maintenant" button
visible without scrolling, so that I can start a game before I lose interest.

Acceptance criteria:

- The button is visible on the home page at 375×667 without scrolling.
- It starts a bot game with the defaults of US-102, with no setup screen. (Superseded by US-154: it now opens the setup
  sheet.)
- The hero headline is smaller on phones, so that the button and the top of the
  mode cards fit above the fold.
- It is the only primary-style element of the hero.
- It keeps the cartoon look (US-100) and honours the effects level (US-094).
- New texts are translated into French and Dutch.

**US-102 — Skip the setup by default**

As a player, I want "Partie rapide" to start straight away with sensible
choices, so that "quick" really means quick.

Acceptance criteria:

- "Partie rapide" starts with classic Belote, announcements on, 1,000 points and
  relaxed bots, without showing the setup form. (Superseded by US-154 for "Play now"; the defaults still fill the sheet.)
- A "Personnaliser" link opens the setup form of US-105. (Removed by US-154: "Play now" opens it.)
- The last customised choices are remembered on the device and used by "Partie
  rapide" and "Rejouer" (US-114).
- The default values are documented in the README.

**US-103 — Say what Beelot is**

As a new visitor, I want the home page to say in one sentence what the game is
and what it costs, so that I understand it before I scroll.

Acceptance criteria:

- A one-line promise sits under the title, for example "Jouez à la belote avec
  des amis ou des bots. Gratuit, sans compte."
- It states that playing needs no account.
- The "remix" subtitle is removed.
- New texts are translated into French and Dutch.

**US-104 — A clear path for people new to belote**

As someone who has never played, I want to be pointed to the tutorial first, so
that I do not start a real game I cannot follow.

Acceptance criteria:

- A first-time visitor (nothing stored on the device, no account) sees "Nouveau
  à la belote ? Apprenez en 3 minutes" as a prominent card or banner above the
  other modes.
- Once the tutorial is finished or the banner dismissed, it does not return on
  that device.
- "Apprenez les bases" is the second mode card.
- The banner is operable with the keyboard and named for screen readers (US-074).
- New texts are translated into French and Dutch.

**US-105 — A step-by-step setup**

As a player who wants to customise, I want the options in short steps with plain
explanations, so that I am not faced with one very long form.

Acceptance criteria:

- The setup is split into steps ("Étape 1 sur 3"), one group of questions per
  step, with back and forward controls.
- On phones the primary button sits in a sticky bar at the bottom of the screen.
- "Retour" is a text link or a back arrow, visibly less prominent than the
  primary button.
- Options with jargon (Contrée, annonces) have a short "what is this?"
  explanation.
- The setup screen has the same header (logo, back) as the other pages, and the
  title does not touch the screen edge.
- New texts are translated into French and Dutch.

**US-106 — A readable table header**

As a player, I want a stable header with the score and whose turn it is, so that
I always know where I am.

Acceptance criteria:

- The header has a menu or back button, the compact score (US-096) and one status
  line ("À vous de jouer", "Luc réfléchit…").
- "Indice", "Rappel des règles" and "Quitter la table" are gathered in one menu
  or toolbar instead of being scattered at the bottom of the screen.
- The status line replaces the "Contrat / Tour" chips and the prompt text on the
  felt.
- Text keeps its contrast in every table theme (US-087).
- New texts are translated into French and Dutch.

**US-107 — Messages that do not hide the cards**

As a player, I want hints and bot messages kept away from the cards I need to
read, so that I can see the turned card and the trick.

Acceptance criteria:

- Coach messages and prompts appear in a bubble attached to the speaker or in the
  status line (US-106), never over the centre of the table or the turned card.
- The turned card is large enough to read, and the bid button names its suit
  (for example "Prendre ♥ Cœur", US-098).
- "Passer" tells a new player what happens next, without lengthening the button.
- Messages are announced to screen readers (US-074).
- New texts are translated into French and Dutch.

**US-108 — More room for my hand**

As a phone player, I want to see my cards clearly, so that I do not misread or
mis-tap them.

Acceptance criteria:

- On a 375px phone the hand shows the rank and suit of every card, with a wider
  fan or a second row where needed.
- The player's name pill does not cover the cards.
- Touch targets are at least 44px, and the playable-card highlight is kept.
- Checked at 360px, 375px and 414px, and in landscape.

**US-109 — Explain the score figures**

As a player, I want the score bar to say what each figure means, so that "+0" is
not a mystery.

Acceptance criteria:

- The round points under each team's score are labelled ("manche"), visually and
  for screen readers.
- New texts are translated into French and Dutch.

**US-110 — Confirm before leaving a table**

As a player, I do not want to lose a game by one stray tap.

Acceptance criteria:

- "Quitter la table" asks for confirmation while a match is in progress, and says
  what happens (bots take over, or the game is abandoned).
- It is styled as a danger action (US-100) and is not next to a frequently used
  button.
- New texts are translated into French and Dutch.

**US-111 — Clean headings on the felt**

As a player, I want titles that look clean, so that the cartoon style does not
hurt readability.

Acceptance criteria:

- Headings and subtitles on the felt show no ghosted or doubled text and are not
  clipped at 375px.
- Checked in every table theme and at the largest browser text size.

**US-112 — Friendly bots**

As a player, I want the bots to greet me and react kindly, so that the table
feels like people.

Acceptance criteria:

- Each bot greets the player when the game starts, and says something in
  character after a good play, a lost round or the end of the match.
- Lines come from the bot personalities (US-088) and are fixed texts, in French
  and Dutch. They never mock the player.
- Lines are rare (not every trick), appear as a short bubble, and can be turned
  off in Settings.
- At Reduced and Off effect levels (US-094) the text appears without movement.

**US-113 — Small goals and streaks**

As a player, I want a visible goal, so that I have a reason to play another game.

Acceptance criteria:

- The home page and the match-end screen (US-093) show a friendly goal such as
  "Première victoire en vue", a win streak or "3 parties aujourd'hui". It is
  kept on the device for guests and with the account for signed-in players.
- The first finished game and the first win are celebrated (US-090).
- Goals are never punishing: a broken streak shows an encouraging message.
- New texts are translated into French and Dutch.

**US-114 — Play again in one tap**

As a player, I want "Rejouer" after a match, so that the next game takes a second.

Acceptance criteria:

- The match-end screen (US-093) has a primary "Rejouer" button that starts a new
  game with the same settings.
- "Changer les options" and "Retour à l'accueil" are secondary.
- At a private online table, "Rejouer" proposes a rematch to the table.
- New texts are translated into French and Dutch.

**US-115 — Offer an account when it is worth it**

As a guest, I want to be offered an account when it matters to me, so that I am
not nagged and I understand the benefit.

Acceptance criteria:

- After a match ends, a guest sees a short, dismissible offer to keep the result
  by creating an account with a passkey (US-084).
- The line on the home page stays, but is not the main prompt.
- A dismissed offer is not shown again for several games, and never during a game.
- The privacy policy and the passkey flow are unchanged.
- New texts are translated into French and Dutch.

**US-154 — Play now shows the choices first**

As a player, I want "Play now" to show me the game, the difficulty and the other choices before it deals, so that I know
what I am about to play and can change it.

Acceptance criteria:

- "Play now" opens the setup sheet of US-118 over the home view, at `/play/bot`, instead of creating a game at once.
- The sheet is filled with the choices last made at a solo table, or the defaults of US-102 the first time (classic Belote,
  relaxed bots, announcements on, 1,000 points), and its start button creates the game as before.
- Closing the sheet returns to home without creating anything; nothing is sent to the server until the player starts.
- The small "Customise" link under the button is removed, since "Play now" does what it did.
- "Rejouer" (US-114) is unchanged: it still starts the next match with the last choices.
- Tests: the button opens the sheet and no longer creates a game; the sheet holds the remembered or default choices.

Delivered: a one-line change to the button and its tests; no new design note.

### Phase 8 — A hub and one table

The wireframes in `docs/superpowers/specs/2026-11-06-ui-refactor-wireframes-design.md`
restructure the interface. Fifteen user stories added a panel each to the home
page, and the frontend now has 13 views, three near-identical game screens and a
3,354-line `app.js`. These stories replace that structure with four tabs, one
table for every mode and bottom sheets for choices. No story changes the backend
or drops a feature; each ships on its own and leaves the app working. Old routes
keep working as aliases. Build US-116 and US-117 first; keep the old view behind
a flag for US-119 and US-121 until the new one passes the same browser checks
(375px and 1280px, Reduced and Off effects, Safari, pass-and-play handoff).

**US-116 — Sheets and routes**

As a developer, I want one sheet component and one router, so that every later
story opens choices and screens the same way.

Acceptance criteria:

- A single sheet component traps focus, closes with Escape or a drag, uses
  `aria-modal`, and returns focus to the control that opened it.
- A router maps routes to tabs and sheets, and a sheet adds a history entry so
  the back button closes it.
- Every existing route (`/`, `/play/bot`, `/play/local`, `/online/private`,
  `/online/public`, `/stats`, `/settings`, `/privacy`, `/rules`, `/tutorial`)
  still opens the same content.
- The leave dialog (US-110) and the pass-and-play handoff use the sheet chrome.
- There is no visible change for players.
- Delivered: design in `docs/superpowers/specs/2026-11-06-sheets-and-routes-design.md`.
  `router.js` owns the routes and `navigate`; `sheet.js` is the `<dialog>` sheet. The
  leave dialog sits at the bottom of a phone like any sheet, and the pass-and-play
  cover cannot be dismissed, not even by the back button.

**US-117 — A tab bar**

As a player, I want a tab bar, so that I can move between playing, my crew, my
progress and my settings without going back to a menu.

Acceptance criteria:

- Four tabs, Play, Crew, Progress and Me, sit at the bottom on phones and at the
  top from 1024px.
- The tab bar is hidden during a match.
- The current tab is announced to screen readers; tabs are 44px high or more.
- Existing views are mounted inside the tabs unchanged.
- New texts are translated into French and Dutch.
- Delivered: design in `docs/superpowers/specs/2026-11-06-tab-bar-design.md`. Crew leads to
  private tables; finding a game stays under Crew but is reached from the Play tab
  until US-124 merges them. The top Settings link is gone; the Me tab replaces it.

**US-118 — One setup sheet**

As a player, I want one setup sheet for every mode, so that I answer the same
few questions wherever I start.

Acceptance criteria:

- One sheet replaces the bot setup, the pass-and-play form and the creation half
  of the private table form. A mode selector (solo, pass and play, crew) swaps
  only the seat block.
- Variant and bot difficulty are visible; match target, announcements,
  tout-atout and sans-atout and the turn timer sit under "More rules".
- The stepped wizard (`setup-steps.js`) is removed; the sheet fits one screen at
  375×667.
- The last choices are remembered per mode on the device (US-102).
- Each "What is this?" opens the help sheet (US-123) on the matching card.
- Duplicate `local-*` setup IDs are gone.
- New texts are translated into French and Dutch.
- Delivered: design in `docs/superpowers/specs/2026-11-06-setup-sheet-design.md`. The sheet
  opens from `/play/bot`, `/play/local` and the new `/online/private/new`. Crew asks only for
  a name and a variant, as the server accepts today; the turn timer and the other table rules
  stay in the lobby. "What is this?" stays an inline help until the help sheet (US-123) can
  open it on the matching card.

**US-119 — One table for a solo game**

As a player, I want the solo table to fit one screen, so that I never scroll
while I play.

Acceptance criteria:

- A single table module replaces the `bot-game` view; the old view stays behind a
  flag until the new one passes the browser checks above.
- The table does not scroll at 360×640. Messages (US-107) appear as toasts
  above the hand; announcements are a chip row; the declare toggle is a chip.
- The header shows the menu, the status, the help button and the score bar
  (US-106, US-109).
- Hints (US-065), contract at seat (US-099) and bot lines (US-112) keep working.
- The leave menu keeps the confirmation of US-110.
- All frontend tests that passed before still pass.
- Delivered: design in `docs/superpowers/specs/2026-11-07-solo-table-design.md`. The new table is the
  default; `?table=legacy` brings back the old view (flag `beelot.legacy-table`), which a later story deletes
  once the browser checks pass on a real server. The chip row, the toasts and the round-result panel sit on the
  felt or over it, so the page never scrolls from 360×640 up; below 640px of height it scrolls rather than clip
  the hand. The header's help button waits for US-123. The old view and the flag were removed by US-160.

**US-120 — Auction in a sheet**

As a player, I want to bid while seeing my cards, so that I can choose with my
hand in front of me.

Acceptance criteria:

- The `bidding` view is replaced by a sheet over the table; the hand stays
  visible behind it.
- Contrée shows the bidding history, a value scroller, the suit row (with
  sans-atout and tout-atout when enabled), Pass and Coinche when allowed.
- Classic shows "Take this suit?" and then the suit choice in the second round.
- Illegal bids are disabled with a reason.
- New texts are translated into French and Dutch.
- Delivered: design in `docs/superpowers/specs/2026-11-07-auction-sheet-design.md`. The auction is drawn on the
  `table` view (route phase `auction`) with a non-modal sheet that carries the player's hand, a one-line history and a
  reason for every disabled choice, built from the pure model in `auction-sheet.js`. `?table=legacy` brings back the
  old bidding view, which US-160 deleted with the old solo table. The online auction waits for US-121.

**US-121 — One table for online and pass and play**

As a player, I want the online and pass-and-play tables to look and behave like
the solo table, so that I learn one screen.

Acceptance criteria:

- Online, solo and pass and play share the table module through three mode
  adapters; the `private-table` DOM and its `private-*` IDs are removed.
- The online lobby is the table before the deal: invitation code, copy and
  share, four seats, ready state, "Start with bots" for the owner and table rules
  for the owner only. When the deal starts, the same screen shows the cards.
- The reaction bar becomes a tray opened from a button (US-020).
- The rematch vote (US-114), the turn timer and the connection state show in the
  header status line.
- The pass-and-play handoff keeps its behaviour.
- The old view stays behind a flag until the new one passes the browser checks.
- Delivered: design in `docs/superpowers/specs/2026-11-07-online-table-design.md`. The online routes open the `table`
  view (route phase `online`); the lobby is a sheet over the empty felt built from the pure model in `lobby-model.js`
  (code with Copy and Share, seats in table order, ready, owner start and start with bots, owner rules, public
  countdown); the cards and the auction are the shared `renderSolo` and `loadAuction` fed with the stream's snapshot;
  reactions are a tray; the connection state replaces the turn text in the header. Pass and play already ran on the
  solo table. Not done, on purpose: removing the `private-table` DOM and `private-*` IDs and the turn timer countdown
  (the API sends no deadline) wait for the story that retires the flag; the new online table was checked on a mocked
  API, not against a running server, so `?table=legacy` stays the way back.
  US-160 then checked it on a real server, removed the `private-table` DOM and `private-*` IDs, and retired the flag. The
  turn timer countdown still waits for an API deadline.

**US-122 — A home that shows where you are**

As a returning player, I want home to show my match, my streak and my goals, so
that I know what to do next.

Acceptance criteria:

- Play now stays the only primary button, visible at 375×667 (US-101).
- A "Resume your match" card appears when a solo match is in progress on the
  device. A reload during a solo match restores it.
- The goal line and streak (US-113) link to the Progress tab.
- The six mode cards become a 2×2 grid: crew table, find a game, pass and play,
  learn the basics. The tutorial banner stays for new players (US-104).
- The sign-in panel leaves the home page.
- New texts are translated into French and Dutch.
- Delivered: design in `docs/superpowers/specs/2026-11-07-home-status-design.md`. A solo match in progress is
  remembered in `localStorage` (`beelot.resume`, solo tables only) and shown as a "Resume your match" card under Play
  now, built from the pure `resumeCard` in `home-status.js`; `tableSession` falls back to the record, so a reload or a new
  tab reopens the match. The goal line links to `/stats`, the mode cards are four in a 2×2 grid (Quick game, a copy of
  Play now, and Table talk, which US-123 replaces with the help sheet, are gone from home), and the account bar with the
  sign-in panel moved to Settings. Checked on a mocked API at 375×667; not on a real server.

**US-123 — Help at the table**

As a player, I want the rules, card order and a hint a tap away from the table,
so that I do not leave the game to check a rule.

Acceptance criteria:

- The help sheet holds the rules reference, the card order, the hint (US-065) and
  a link to the tutorial; it opens from the table header and from the setup
  sheet's info buttons.
- `/rules` and `/tutorial` open the table with the help sheet or the tutorial
  table.
- The sheet works with keyboard and screen reader.
- New texts are translated into French and Dutch.
- Delivered: design in `docs/superpowers/specs/2026-11-07-help-sheet-design.md`. One modal help sheet (hint, card order,
  rules reference, link to the tutorial) whose text is cloned from the rules view, opened from the table menu's Help
  button, from the setup sheet's note, and by `/rules` (home with the sheet; closing it returns to `/`). Not done: a
  tutorial played on the table (`/tutorial` stays a page). Checked on a mocked API; not on a real server.

**US-124 — Progress and Me tabs**

As a player, I want my results in one place and my settings in another, so that
I find each without a menu.

Acceptance criteria:

- Progress shows the streak, today's goals (US-113), the record tiles and a
  single switcher (overall, by variant, by bot difficulty) instead of three
  tables, plus recent matches that open their recap.
- Guests see the account offer (US-115) on Progress.
- Me shows the account and sign-in, language, table theme, effects, sound,
  reactions, bot comments, the privacy policy and, when signed in, the data
  export and account deletion with their typed confirmation.
- The Crew tab holds create, join with a six-box code and find a game, and lists
  recent tables still open.
- New texts are translated into French and Dutch.
- Delivered: design in `docs/superpowers/specs/2026-11-07-progress-me-tabs-design.md`. Progress has a single switcher
  (overall, by variant, by bot difficulty), today's goal and streak, and a guest sentence about keeping results; Crew has
  the six-box code (`code-boxes.js`), a Find a game button and the online tables this tab still holds a seat at
  (`progress-tabs.js`); Me gains the privacy link. Not done: recent matches opening a recap (the statistics API has no
  per-round detail, a server change) and a Crew list that spans tabs or devices (needs an account-bound list). Checked on
  a mocked API; not on a real server.

**US-125 — A desktop layout and a cleaner stylesheet**

As a player on a computer, I want the same screens to use the width, so that the
game does not look like a stretched phone.

Acceptance criteria:

- From 1024px the tab bar is a top navigation and sheets are centred modals of at
  most 480px.
- The table shows a side panel with the trick log, announcements, reactions and
  help; below 1024px the same content is the chip row and the tray, from one DOM.
- The stylesheet uses design tokens (colour, space, radius) and component files;
  dead CSS and unused IDs are deleted.
- `app.js` is split by module and no module is longer than about 600 lines.
- Effects levels (US-094) and every table theme (US-087) are still honoured.
- Delivered in part: design in `docs/superpowers/specs/2026-11-07-desktop-layout-design.md`. `app.js` is seven scripts of
  about 570 lines, the lobby and auction sheets centre from 1024px, the reaction tray is a side panel on the felt, eight
  dead CSS rules are gone and spacing and radius tokens exist. Not done: the trick log and help in the side panel,
  component CSS files, unused IDs, a re-check of every theme and effects level on desktop.

**US-126 — Player stations that keep clear of the played cards**

As a player, I want the cards played in the current trick to stay fully visible,
so that I can read the trick and see who played what.

Acceptance criteria:

- The player stations (name, avatar, card count, dealer and contract marks) never
  overlap the cards of the current trick, in the solo, online and pass-and-play
  tables, on every table theme (US-087).
- A long name (24 characters) or a long label such as "Deleted player" is
  truncated with an ellipsis and never makes its station grow into the trick or
  over the turned card.
- Each of the four cards in a trick stays visible during the reveal animations
  (US-090), including with a bid or a message bubble (US-107) shown next to it.
- Checked at 360px, 375px, 414px and 768px wide, in portrait and in landscape,
  and with the largest hand size (US-108) on the bottom station.
- Where space is short, the stations shrink (smaller avatar, name only) before
  the cards do; the trick cards keep their size.
- A browser check with screenshots of the four viewports is recorded in the
  pull request; a layout test asserts that the station boxes and the trick box
  do not intersect, if the frontend test setup can measure layout.
- Reduced and Off effects (US-094) are still honoured.
- Delivered in part: design in `docs/superpowers/specs/2026-11-07-station-clear-design.md`. A small layout script shrinks
  the stations in steps until none touches a trick card, long names get an ellipsis and the trick's points chip no longer
  covers a card. Checked at five viewports on a mocked table; not done: a Node layout test, US-108 hand sizes, every
  theme, bubbles and bids in the measure.

### Phase 9 — An Android app

Players on Android install Beelot from Google Play and play the same web
application, without a browser bar. The web app stays the only game: the app
is a thin shell around it, so a release of the website reaches the app without
a new build.

**US-127 — Play Beelot as an Android app**

As an Android player, I want to open Beelot from my home screen as an app, so
that it feels like the other games on my phone.

Acceptance criteria:

- The Android app opens the live web application full screen, with no browser
  address bar, on the same origin as the website.
- The app is a Trusted Web Activity (or an equivalent wrapper that shows the
  site in a Chrome-based view); the site serves the Digital Asset Links file so
  that the app is verified as the site's own, and the signing certificate
  fingerprint is recorded in the repository.
- The app uses the manifest of US-073 for its name, icon and colours; the
  launch screen uses the background colour of the manifest.
- The Android back button goes back within the game (a sheet, a tab, the
  previous route) and leaves the app only from the home route.
- Passkey sign-in (US-084) works inside the app: the passkey relying party is
  the site's domain, and the app is linked to it.
- The shell and offline behaviour of US-073 still apply; online modes say that a
  connection is needed.
- The app targets Android 8.0 (API 26) or later; the minimum version is
  recorded in the README.
- The app project lives in the repository (for example `android/`) and builds
  with a single documented command. No signing key or secret is committed.
- A CI workflow builds the app and checks the Digital Asset Links file served by
  the site.
- New texts (app name, store-facing strings) are translated into French and
  Dutch.

Delivered in part: design in `docs/superpowers/specs/2026-11-12-android-app-design.md`. Still open: the
certificate fingerprint recorded in the repository (it needs the signing key), a check of the Digital Asset Links
file against the live site, and a run of the app on a device.

**US-128 — Publish Beelot on Google Play**

As a player who searches the Play Store, I want a clear listing with the
privacy policy, so that I can install Beelot with confidence.

Acceptance criteria:

- A signed release bundle (AAB) is produced by a tagged release, with
  `versionCode` and `versionName` taken from the release tag; the upload key and
  the Play signing setup are documented and stored outside the repository.
- The listing has a title, a short and a full description, screenshots of the
  table and the home screen at phone size, and an icon, in English, French and
  Dutch.
- The listing links the privacy policy (Phase 5), and the Play Data safety form
  matches what the website collects: a passkey account is optional, guests play
  without an account, and data export and deletion are available (US-075 to
  US-084).
- Content rating and target audience are declared; the app is not directed at
  children under 13.
- An internal testing track is used before the production track; the release
  steps are written in the README.
- Out of scope for this story: an iOS app, push notifications, and any game
  mode that is not on the website.

Delivered in part: design in `docs/superpowers/specs/2026-11-13-play-store-design.md`, release steps in the README and
`docs/android/play-release.md`. Still open: the phone screenshots, the upload key and secrets, and a first real
release through the internal track.

**US-129 — Rewrite the privacy policy for passkey-only accounts**

As a player, I want a privacy policy that describes exactly what Beelot keeps
now that my account is a passkey, so that I can read it in a few minutes and
trust it.

The policy was written for accounts that also had an email address, a
provider sign-in and a recovery path. Those are gone (ADR-005), so the policy
must describe the data Beelot holds today and nothing it no longer holds.

Acceptance criteria:

- The policy is a single source, not markup inside `index.html`. It is kept in
  a versioned file, and the page renders it in English, French and Dutch with
  the same section structure in each language.
- The policy has numbered sections, each with a stable anchor, in this order:
  1. Who we are: the data controller and the privacy contact, with the values
     of `BEELOT_PRIVACY_CONTROLLER` and `BEELOT_PRIVACY_CONTACT`.
  2. The data we hold: a table with one row per category (pseudonym, the last
     sign-in date, passkey, finished matches, security events with a tokenized IP
     address, the device settings kept only in the browser), each with its purpose
     and legal basis.
  3. What we do not hold: no email address, no password, no phone number, no
     name beyond the chosen pseudonym, no third-party sign-in, no biometric data
     and no private key. Each statement matches what the code actually stores.
  4. Who processes the data: the hosting provider only, with its country and the
     data processing agreement reference.
  5. Transfers outside the European Economic Area: none. The site and its data
     are hosted within the EU, and the policy says so, naming the hosting country
     from configuration.
  6. How long we keep it: each period in one table, matching the retention job
     of US-083 (passkeys of unfinished sign-ups after 1 day, accounts after 3
     years without a sign-in, security events after 12 months, backups as
     configured).
  7. Cookies and browser storage: the session cookie and the XSRF-TOKEN cookie,
     and the `localStorage` keys Beelot writes (language, sound, theme, the
     resume card); none is sent to Beelot.
  8. Your rights and how to use them: download (US-082), deletion (US-081) and
     the other rights in the GDPR, with the privacy contact for the rest.
  9. Complaints: the CNIL, with its link.
  10. Automated decisions and profiling: none.
  11. Changes to this policy: the version and the date of the last change are
     shown at the top of the page.
- There is no recovery path in the policy, and it says so: losing the passkey
  loses the account, and Beelot cannot restore it, so no email or identity
  document is ever requested.
- A player who has no account can read the policy and is told what a guest
  keeps (nothing, beyond the browser settings and the games in progress on the
  device).
- The page never shows "not configured" or any other placeholder. If the
  controller, the contact or the hosting values are missing, the build or the
  server start fails with a clear message, instead of publishing an incomplete
  policy.
- The text states only retention periods and categories that the code enforces.
  A test reads the retention constants and the export fields and fails if the
  policy and the code disagree.
- The data export (US-082) lists the same categories as section 2.
- The "How we handle your data" links on the sign-in form and the settings page
  point to the new policy.
- The data breach procedure (`docs/privacy/data-breach-procedure.md`) is updated
  to match the categories in section 2.
- The policy is reviewed by a person before release: a reviewer confirms the
  legal bases and the transfer statement. Its review date is recorded in the
  repository.
- New texts are translated into French and Dutch, and reviewed in both languages.

Delivered (pending the human review, `docs/privacy/policy-review.md`): the source is
`static/privacy-policy.json`, the data model is minimised (migration 0007, export `beelot-export-3`), and the server
refuses to start with an incomplete privacy configuration. The data section is a list rather than a table, and
unfinished sign-ups need no retention row because nothing is stored for them. The French and Dutch texts still need a
native review.

Decisions taken for this story:

- **Last sign-in only.** Beelot keeps one sign-in date, the last one, shown to
  the player. The `previous_sign_in_at` column is dropped in a migration, and the
  export and the policy stop mentioning a second sign-in.
- **IP addresses are tokenized.** Security events store a keyed token of the IP
  address (an HMAC with a server secret, kept outside the database and the
  repository), not the address. The same source gives the same token, so abuse
  can still be counted and rate limits still work, but the address cannot be read
  from the database. The policy says so, and the breach procedure lists the
  tokens as pseudonymised data.
- **Hosting stays in the EU.** No transfer outside the EEA, so section 5 states
  that there are none. The hosting country is read from configuration and shown
  in section 4 (the processor list); it is still to be set before release.

Decisions required for this phase:

- Confirm the wrapper: Trusted Web Activity (Chrome-based, recommended, no
  separate game code) or a native WebView shell (more control, more to maintain).
- Confirm the application id and the Play Console account owner.
- Confirm the minimum Android version (proposed: 8.0, API 26).

### Phase 10 — Contrée counting and target

The counting of a Contrée round changes so that the bid is paid to the team that
wins the contract, and the Contrée match is longer by default.

**US-130 — Count the bid in Contrée and play to 2,000 by default**

As a Contrée player, I want the bid to count for the team that wins the
contract, and a Contrée match to last longer by default, so that the bid is
worth playing for and a match fits the scoring.

Acceptance criteria:

- In Contrée, the bid is added to the points of the bidding team when its
  contract is made, and to the points of the other team when the contract
  fails. The bid is not added as the tricks are played: it is counted only when
  the round is totalled, which is when the team's total decides whether the bid
  was made. Every other point the rules already count for each team (card points,
  dix de der, Belote, announcements, and the 162 a failed contract gives the
  defence) is unchanged.
- A coinche or surcoinche doubles the bid together with the other points, as it
  doubles them today.
- A capot keeps its own score (US-044): the bid is added to the capot team once,
  not twice.
- The default target for Contrée is 2,000 points; Classic Belote stays at 1,000.
  Players can still choose 500, 1,000, 1,500 or 2,000 for either variant
  (US-062).
- The score breakdown and the round review (US-109) show the bid as its own line,
  with the team it went to, in English, French and Dutch.
- The match history and the statistics keep the rule that scored each round:
  rounds played before this change keep their recorded scores, and the target of
  older matches is unchanged (US-062).
- The bots' bidding and coinche estimates (US-051, US-055) are checked against
  the new counting in the arena, and the change is measured in point difference
  per deal, as in US-061.
- Unit tests in `beelot-game` cover made, failed, capot, coinche and surcoinche
  rounds with the bid, and the default target of each variant.

Decisions taken for this story:

- **Failed contract:** the other team receives the bid in addition to the 162
  points and the announcements it already receives.
- **Made contract:** the bid is added to the bidding team's card points, Belote and
  announcements; it does not replace any of them.
- **Matchmaking:** Contrée public matchmaking (US-017) moves to 2,000 points, so a
  public Contrée table plays the same length as a private one. Classic public
  matchmaking stays at 1,000.

Delivered: design in `docs/superpowers/specs/2026-11-12-contree-bid-count-design.md`. The bid is counted for the team
that wins the contract, shown as its own line, and a Contrée table defaults to 2,000 points. The arena measurement of
the bots' estimates is still to run.

### Phase 11 — Know which version runs

Players and testers cannot tell which build of Beelot they are on, so a report
such as "the bid is not counted" cannot be tied to a release. This phase shows
the version in the interface and links it to the release notes GitHub already
generates for every release.

**US-131 — Show the software version and link to its release notes**

As a player, I want to see which version of Beelot is running and open what
changed in it, so that I can tell whether a fix has reached me and describe the
version when I report a problem.

Acceptance criteria:

- The server knows the version of the release it was built for (for example
  `1.12.0`), the one `.github/scripts/next-version.sh` computes and the release
  workflow tags as `v<version>`. The release build receives it at compile time
  (an environment variable read with `env!` or `option_env!`), so the version is
  the same in the tarball, the Debian package and the server's answer. A build
  outside a release (local, CI on a pull request) reports `dev`.
- `GET /api/version` answers `{ "version": "1.12.0", "releaseUrl": "..." }`
  without signing in (`releaseUrl` is null for a `dev` build), and the response
  is cached for no more than five minutes by the browser.
- The interface shows `Beelot v1.12.0` in the home footer beside the privacy link
  (US-082), the only footer there is. It is selectable text, so it can be copied
  into a report.
- When the version is a release, it is a link to
  `<repository>/releases/tag/v<version>`, opened in a new
  tab with `rel="noopener noreferrer"`. A `dev` build shows the text without a
  link. The repository address is a server setting with the project's address as
  its default, documented in the README, so a fork links to its own releases.
- The Android app (US-127) shows the version only through the website it wraps;
  no separate version appears there.
- New texts are translated into French and Dutch. The version number itself is
  not translated.
- Tests: a server test for the endpoint and the `dev` fallback; a frontend test
  that a release version renders a link to the right tag and a `dev` one does
  not.

Decisions taken for this story:

- **Source of truth:** the git tag created by the release workflow, not the
  `version` in `Cargo.toml`, which stays `0.1.0`.
- **Where it is read:** by the server at runtime from the build, not by the
  browser from GitHub, so the page makes no request to GitHub until the player
  follows the link (no tracking, US-082).

Delivered: design in `docs/superpowers/specs/2026-11-12-software-version-design.md`.

### Phase 12 — A home on GitHub Pages

`https://mederel.github.io/beelot/` is the repository's homepage, but it serves
only the apt repository (US-087): a visitor lands on a directory of package
files. This phase makes it a page that presents Beelot.

**US-132 — Populate the GitHub Pages site**

As someone who finds Beelot on GitHub, I want a page that shows what the game is
and how to run or play it, so that I can decide to try it without reading the
source.

Acceptance criteria:

- The root of the Pages site (`/`) is a single static page, in the same release
  deployment as the apt repository (`.github/scripts/build-apt-repo.sh`), so the
  apt files (`dists/`, `pool/`, `beelot.asc`) keep their addresses and a release
  never serves the page without them.
- The page says in a few sentences what Beelot is: Belote and Contrée, against
  bots, with friends at a private table or on one device, with passkey accounts
  that are optional (guests play every mode). It shows the screenshots already in
  `docs/images/` (`home.jpg`, `bidding.jpg`) with alternative text, and the logo.
- It links to: the playable site when one is configured, the latest release and
  its notes on GitHub (US-131), the repository, the rules page of the game, and the
  privacy policy of the hosted game if there is one.
- It shows how to install the Debian package from the apt repository: the same
  commands as the README (key, source file, `apt install beelot`), copyable, with
  the current release number filled in at build time.
- It is available in English, French and Dutch with the language chosen from the
  browser and switchable on the page, and it works without scripts apart from the
  switch and the copy buttons.
- It needs no external requests (fonts, scripts, images, analytics), follows the
  game's colours and logo, adapts to a phone screen, and passes an automated
  accessibility check (landmarks, contrast, headings, keyboard use).
- The page is written once as a source file in the repository (for example
  `pages/index.html`) and copied by the apt script; the README's install section
  stays the reference and the two are checked to give the same commands.
- Tests: `test-apt-repo.sh` checks that `/index.html` is deployed beside the apt
  files; a test checks that every link on the page is relative or on an allowed
  list, and that the install commands match the README.

Decisions taken for this story:

- **Hosting:** the existing Pages deployment, not a second site or a custom
  domain; a custom domain can follow separately.
- **No generator:** one hand-written HTML file and one stylesheet, as for the game's
  frontend, so there is nothing to build or update beyond the existing script.
- **Not the game:** the hosted game is not served from Pages (it needs the
  server); the page only links to it.

Delivered: design in `docs/superpowers/specs/2026-11-12-github-pages-site-design.md`.

### Phase 13 — More than Debian

Today the server installs from a signed apt repository (Debian 13, Ubuntu 24.04+, amd64). Each story below adds one
way to run it elsewhere, and ships alone. Common rules: the same server binary, the same `beelot.env` settings and the
same `beelot` service name; the database stays MariaDB, recommended but never required by the package; nothing starts
before the operator has configured the database; an edited settings file survives an upgrade; every package is
checked in CI, and installed in a clean container of its target system, on every pull request.

**US-133 — An RPM package for Fedora and RHEL-family systems**

As an operator who runs Fedora, Rocky Linux or AlmaLinux, I want an RPM of Beelot, so that I can install it with
`dnf` and manage it as a normal service.

Acceptance criteria:

- Each release attaches `beelot-<version>-1.x86_64.rpm` to the GitHub release, built from the same release binary as
  the Debian package, from a spec file in `packaging/rpm/`.
- It installs the server, the frontend, the `beelot.service` unit (the Debian one, unchanged) and
  `/etc/beelot/beelot.env`, mode 0640, owner `root:beelot`, marked `%config(noreplace)` so an upgrade keeps edits.
- It creates the `beelot` system user and group, weakly recommends `mariadb-server`, and does not require it.
- It follows the RPM convention: the service is not enabled or started by the install (the README says
  `systemctl enable --now beelot`); an upgrade restarts a running service.
- Its dependencies include the glibc version of the build image, so `dnf` refuses it on a system too old to run it
  (RHEL 9 and its clones) instead of installing a server that cannot start.
- A script checks the package's metadata, files, modes, scriptlets and unit, and another installs it in a clean
  Fedora container and checks the user, the settings file, an edited file surviving a reinstall, the unit and the
  libraries, both on every pull request.
- The README says which systems it supports and how to install it from the downloaded file.
- Out of scope: a `dnf` repository (US-134) and a build for older glibc.

Delivered: design in `docs/superpowers/specs/2026-11-13-rpm-package-design.md`. Not yet verified: the package was
never built or installed where it was written (no `rpmbuild`, no Docker); the first run is the pull request's CI.

**US-134 — A dnf repository on GitHub Pages**

As an operator who installed the RPM, I want updates through `dnf upgrade`, so that I do not download each release.

Acceptance criteria:

- The Pages deployment of each release also serves a `dnf` repository (`rpm/`, with `repodata/`) rebuilt from every
  release's RPM, next to the apt repository and without moving its files.
- The repository metadata is signed with the same key as the apt repository, and the public key is served; the
  README gives the `.repo` file with `repo_gpgcheck` on. The signed metadata lists every package's SHA-256, so the
  packages are protected through it; signing each RPM (`gpgcheck=1`) is left for later.
- A test builds the repository from sample RPMs and checks it with `dnf` in a Fedora container.
- Without the signing secrets the job is skipped with a warning, as for apt.

Delivered: design in `docs/superpowers/specs/2026-11-13-dnf-repository-design.md`. Not yet verified: it was never run where
it was written (no `createrepo_c`, `dnf`, Docker or network); the first run is the pull request's CI.

**US-135 — A container image**

As an operator who runs containers, I want an image of Beelot, so that I can run it on any system with Docker or
Podman.

Acceptance criteria:

- Each release publishes `ghcr.io/mederel/beelot:<version>` and `:latest`, built from the release binary on a small
  base image, running as a non-root user, with the frontend inside and the settings read from the environment.
- A `compose.yaml` example runs it with MariaDB, with the privacy settings and the IP token secret as required
  variables.
- The image is started in CI against a MariaDB container and answers `/api/version`.
- The README explains the volume-free design (the database holds all state) and how to put a proxy in front.
- Out of scope: Kubernetes manifests.

Delivered: design in `docs/superpowers/specs/2026-11-13-container-image-design.md`. Not yet verified: never built or run
where it was written (no Docker or network); the first run is the pull request's CI. Making the package public is a
one-time manual step.

**US-136 — An Arch Linux package**

As an Arch Linux user, I want a `PKGBUILD`, so that I can build and install Beelot with `makepkg` or an AUR helper.

Acceptance criteria:

- `packaging/arch/PKGBUILD` builds the release tag from source (`cargo build --release --locked`) and installs the
  same files and unit as the other packages, with `backup=(etc/beelot/beelot.env)` and a `sysusers.d` file for the
  user.
- CI builds it in an `archlinux` container on every pull request and checks the result.
- The README explains how to use it; publishing to the AUR itself is left to a maintainer and is documented.

Delivered: design in `docs/superpowers/specs/2026-11-13-arch-package-design.md`. Not yet verified: the package was
never built where it was written (no Arch, Docker or network); the first run is the pull request's CI.

**US-137 — Packages for arm64**

As an operator with an ARM server or a Raspberry Pi, I want arm64 packages, so that I do not build from source.

Acceptance criteria:

- Each release also attaches the arm64 Debian package and RPM, built on an arm64 runner or cross-compiled, and the apt
  and dnf repositories list both architectures.
- The package checks and install tests run for both architectures.
- The README lists the supported architectures.

Delivered: design in `docs/superpowers/specs/2026-11-13-arm64-packages-design.md`, plan in
`docs/superpowers/plans/2026-11-13-arm64-packages.md`. Nothing is cross-compiled: the arm64 packages are built natively on an
`ubuntu-24.04-arm` runner, and the build, check and package scripts take the architecture of the machine they run on
(`dpkg --print-architecture`, `uname -m`; the RPM spec no longer sets `BuildArch`). The `package` job of a pull request is a matrix
over both runners (build, checks, lintian, install tests on Debian and Fedora); the site, apt-repository and dnf-repository script
tests run once, on amd64. On main, a `release-arm64` job builds, checks and uploads the arm64 `.deb` and `.rpm` to the release the
amd64 job made; the `apt-repo` job waits for it but runs even if it failed, so an arm64 failure never blocks the amd64 repository
and the next release repairs it. `build-apt-repo.sh` writes a `binary-<arch>` index for each architecture that has a package, the
apt source snippet no longer pins `Architectures: amd64`, and `build-rpm-repo.sh` takes both RPMs (dnf picks its own). The README
and the site list amd64 and arm64. Verified by CI on both runners; not tried on a Raspberry Pi or another real ARM machine. An arm64
release's packages appear a few minutes after the amd64 ones.

**US-138 — A Gentoo ebuild**

As a Gentoo user, I want an ebuild, so that I can install Beelot with `emerge` and have it built with my own flags and
managed by my init system.

Acceptance criteria:

- `packaging/gentoo/` is a small overlay (`metadata/layout.conf`, `profiles/repo_name`, `games-board/beelot/` with
  `metadata.xml`, `Manifest` and `beelot-<version>.ebuild`) that builds a release tag from source with
  `cargo.eclass`; the crates are listed in `CRATES` (generated with `pycargoebuild`, and checked against `Cargo.lock`),
  so the build fetches only distfiles Portage knows, and `LICENSE` names Beelot's licence and those of the crates.
- It installs the same files as the other packages: the server, the frontend in `/usr/share/beelot/static`, and
  `/etc/beelot/beelot.env` (`root:beelot`, mode 0640, protected from overwriting by `CONFIG_PROTECT`), with the
  `acct-user/beelot` and `acct-group/beelot` packages of the overlay creating the user.
- It supports both init systems: a systemd unit (the Debian one) and an OpenRC init script (`supervise-daemon`, running
  as `beelot`, reading `/etc/beelot/beelot.env`). Neither is started or enabled by the install; the post-install message
  says how.
- MariaDB is an optional runtime dependency behind a `mariadb` USE flag (on by default), never required, so the database
  can be on another machine.
- `pkgcheck scan` passes on the overlay in CI, and the ebuild's `src_compile` and `src_install` phases run in a
  `gentoo/stage3` container with a binary Rust toolchain (`dev-lang/rust-bin`), in a separate job that runs only when
  `packaging/gentoo/` changes, because compiling the server there takes long.
- The README explains how to add the overlay (a `repos.conf` entry, or `eselect repository`), install the package, and
  that publishing it to GURU or `::gentoo` is left to a maintainer.
- Out of scope: a live (`9999`) ebuild, binary packages (`binpkgs`), and arm64.

Delivered: design in `docs/superpowers/specs/2026-11-13-gentoo-ebuild-design.md`, plan in
`docs/superpowers/plans/2026-11-13-gentoo-ebuild.md`. `packaging/gentoo/` is the overlay (`metadata/layout.conf`,
`profiles/repo_name`, `games-board/beelot/` with `metadata.xml`, the OpenRC `supervise-daemon` script in `files/` and the ebuild
template, and `acct-user/beelot` and `acct-group/beelot`). Deviation from the criteria: the ebuild is generated, not committed,
and `pycargoebuild` is not used: `.github/scripts/prepare-ebuild.sh VERSION OUTDIR` fills `beelot.ebuild.in` with the crates of
`Cargo.lock` (`CRATES`) and their licences from `cargo metadata`, mapped to Gentoo's names by `gentoo-ebuild-data.py`, which fails
on a crate outside the registry or a licence it cannot name, then makes the `Manifest` with `ebuild manifest` when Portage is
present, because a Manifest is per version and needs the crates downloaded (US-143 attaches the generated overlay to each release).
It installs the server, the frontend, the Debian unit and `/etc/beelot/beelot.env` (`root:beelot`, 0640 in a 0750 directory, `/etc`
in `CONFIG_PROTECT`); `mariadb` is a USE flag (default on) that adds a runtime dependency; nothing is started or enabled, and
`pkg_postinst` says how. The `gentoo` CI job runs `test-gentoo-ebuild.sh` in a `gentoo/stage3` container (Portage sync, `rust-bin`,
`pkgcheck scan --exit error`, the install phases, a merge, the user and group, no enablement, removal) and only when
`packaging/gentoo/`, the three scripts or `Cargo.lock` change. Two fixes came from its first runs: the GPL and LGPL licences of
some crates needed Gentoo's names, and a source tarball already in the distfiles directory is accepted. The README explains how to
add the overlay and that publishing to GURU or `::gentoo` is left to a maintainer. Verified by the CI job; not tried on a real Gentoo
machine with a user's own flags.

**US-143 — The Gentoo overlay as a release asset**

As a Gentoo user, I want a ready-made overlay attached to each release, so that I install Beelot without running the
generator myself.

Acceptance criteria:

- Each release has `beelot-gentoo-overlay-<version>.tar.gz`: the overlay of US-138 with that release's ebuild (crates and
  licences filled in) and its `Manifest`, made from the release tag's own source tarball.
- It is built by a job of the release workflow in a `gentoo/stage3` container, after the release exists; the release
  stays published if the job fails, and the next release repairs it.
- The build fails if the Manifest does not list the source tarball, if the ebuild is missing or still holds a
  placeholder.
- The README installs from the asset (replace the overlay's directory, then `emerge`) and keeps how to generate it.
- Not verified before a release: the job only runs for a release on `main`; the overlay it builds is the one the pull
  request job already tries with a local tarball.
- Out of scope: publishing to GURU or `::gentoo`, and the overlay of older releases.

Delivered: design in `docs/superpowers/specs/2026-11-13-gentoo-overlay-asset-design.md`.

**US-144 — A container image for arm64**

As an operator with an ARM server or a Raspberry Pi, I want the container image to run on my machine, so that I use the
same image as everyone else.

Acceptance criteria:

- The image of each release, published to `ghcr.io/mederel/beelot`, is a multi-architecture manifest for amd64 and arm64,
  so `docker pull` picks the machine's own; `:latest` and `:<version>` both point to it.
- The arm64 image is built from the arm64 release binary that US-137 already builds on an arm64 runner; nothing is
  cross-compiled or emulated.
- The container test runs on both architectures in pull requests, as the package tests do.
- The README says that both architectures are published.
- Out of scope: other architectures, and a different base image.

Delivered: design in `docs/superpowers/specs/2026-11-13-container-multiarch-design.md`.

### Phase 14 — A more natural deal

Two details make the table feel scripted: the human player speaks first at the start of every match, and the cards land
in each hand already sorted. Both are corrected without changing the rules.

**US-139 — Start each match with a random dealer**

As a player, I want the first dealer of a match to be drawn at random, so that I am not the one who plays first at the
start of every match.

Acceptance criteria:

- At the start of a match, at a solo table, a private table and a public table, the first dealer is drawn at random among
  the four seats, instead of always being the seat before North. The seat to the dealer's left speaks first and leads the
  first trick, as today, so any of the four players, bot or human, can open the match.
- The draw uses the table's random source, so a seeded table (tests, the bot arena, the benchmark) gives the same first
  dealer for the same seed. The arena and benchmark keep their own dealers unchanged, so their reported results do not
  move.
- After the first deal the dealer rotates to the left as before, and a redeal after four passes keeps the same dealer
  rotation as today. Only the first dealer changes.
- When a bot speaks first, the table shows its call, then the next ones, in turn, with the usual pacing, before the player
  is asked to call; nothing waits for the player when it is a bot's turn.
- The dealer marker (US-097) shows the drawn dealer from the very first deal, and a match restored after a restart
  keeps its dealer.
- Tests: the first dealer follows the seed and covers the four seats over many seeds; a match started with a bot first
  reaches the player's first call without a click; the dealer rotation after the first deal is unchanged.

Out of scope: letting the player choose who deals, and drawing the player's seat.

Delivered: design in `docs/superpowers/specs/2026-11-13-random-first-dealer-design.md`.

**US-140 — Deal the cards in their pile order, then sort the hand**

As a player, I want the cards to arrive in my hand in the order and the packets in which they come off the pile, and
then see my hand being sorted, so that the deal looks like a real one: nobody receives a hand that is already ordered.

Acceptance criteria:

- During the opening deal animation, my cards land in my hand in the order they leave the dealer's pile, in the packets
  of the variant (Belote: 3 then 2 cards, the rest after the trump is taken; Contrée: 3, 2 then 3), after the dealer's
  cut. The cards of a packet arrive together, side by side, and the packets follow one another around the table starting
  with the player to the dealer's left. They are not sorted by suit and rank while they arrive.
- When the deal of a stage ends (the first cards, then the remaining cards after the bidding), my hand is sorted by the
  display order of US-023 with a short animation in which the cards slide into place, as a player arranges their
  cards, and not before. The sorted order is the same one the table already uses afterwards.
- The other players' hands are card backs and keep their counts; only their arrival in packets is shown.
- The frontend gets the hand in deal order (or the packet sizes with it) from the server or the solo engine, so the
  animation shows the real cards in the real order, never a made-up order. The order of cards is not exposed for any
  other player, and the hand a player can request stays the same set of cards.
- With reduced motion, or when the deal is not animated (a restored table, a bot-only view), the hand appears
  already sorted at once, as today.
- Tests: the first stage shows the cards in deal order before the sort, the sort ends with the display order, the
  second stage adds its cards in packets before the hand is sorted again, reduced motion skips both, and the hand's
  set of cards is the same before and after.

Out of scope: letting the player arrange the cards by hand, a choice of sort order, and showing the dealer's cut.

Delivered: design in `docs/superpowers/specs/2026-11-13-deal-in-pile-order-design.md`.

### Phase 15 — A game that holds on a bad connection

**US-141 — Keep playing on a bad connection**

As a player on a poor connection, I want the game to wait, retry and tell me what is happening, so that it never freezes
and never throws me out of my table.

Acceptance criteria:

- A request that gets no answer is given up after a few seconds, and a read of the table is repeated a few times with
  growing pauses before a failure is shown; a move is never sent twice.
- After a move that got no answer, the table is read again: if it is newer, the move arrived and play continues.
- A failed load at a table keeps the player there and loads again, instead of leaving for the home page; only a refusal
  by the server (the table is gone) still does.
- A note says that the connection is slow or lost and that the game is retrying, in English, French and Dutch, and goes
  away on the next answer; the table is read again when the connection returns or the app comes back to the front.
- Tests check the wiring; WebSockets were considered and not used (the event stream reconnects by itself).

Delivered: design in `docs/superpowers/specs/2026-11-13-bad-connection-design.md`.

**US-142 — Say when the live table is reconnecting**

As a player at an online table, I want to know when the live link to the table has dropped, so that I do not wait for a
move that will never appear, and so that I know the table is catching up when it is back.

Acceptance criteria:

- When the event stream of an online or private table has been down for about three seconds, the connection note shows
  ("The connection is slow or lost. Retrying…"); a short blip that recovers sooner shows nothing.
- Answers to ordinary requests do not hide the note while the stream is still down.
- When the stream is open again, the note goes away and the table is read again at once, so nothing that happened
  meanwhile is missed.
- Leaving the table, or the server refusing the stream (a bot took the seat), also removes the note.
- Tests check the timing rule and these transitions.

Out of scope: a manual "reconnect" button and a count of the missed moves.

Delivered: design in `docs/superpowers/specs/2026-11-13-stream-drop-note-design.md`.

### Phase 16 — Better at the table

**US-145 — Resume an online match**

As a player at an online table, I want to come back to my match after closing the app or losing signal, so that I do not
have to find my table again.

Acceptance criteria:

- An online table where the player holds a seat (private or public, not finished) is remembered in the browser as the solo
  table already is (US-122), and the "Resume your match" card of the home view offers it, with the variant and the score.
- The card opens the table with the seat's own token; the table shows its current state at once. The card disappears when
  the match is over, the table was closed, or the server no longer knows it.
- A bot covering the seat meanwhile (the existing takeover) hands the seat back when the player returns, as it does today.
- Several remembered matches are listed, newest first, up to three; each can be forgotten.
- Tests: the record is written and removed with the seat's life cycle; the card model is pure and tested; nothing is sent
  to the server beyond the table's own requests.

Out of scope: resuming on another device, and notifications.

Delivered: design in `docs/superpowers/specs/2026-11-13-online-resume-design.md`.

**US-146 — Undo my last card**

As a player at a solo table, I want to take back the card I just played within a few seconds, so that a slip of the finger
does not cost me the round.

Acceptance criteria:

- For a few seconds after a card is played at a solo table (not pass-and-play, not online), an "Undo" button is offered
  while the bots have not yet played on it.
- Undo returns the card to the hand and restores the state before the move; the bots' replies that followed are replayed from
  that state with the same decisions, so undoing and playing the same card again changes nothing else.
- A table allows a limited number of undos per match (three), shown on the button, and an undo is noted in the match history
  so ratings and statistics do not count a match played with more than the allowed number.
- Tests: undo restores hand, trick and turn; the limit is enforced by the server; bidding moves cannot be undone.

Out of scope: undoing a whole trick, and undo online.

Delivered: design in `docs/superpowers/specs/2026-11-13-undo-design.md`.

**US-147 — Choose how fast the bots play**

As a player, I want to set the pace of the bots and of the animations, so that a quick game does not wait on them and a
careful one is not rushed.

Acceptance criteria:

- Settings offers three paces (relaxed, normal, quick). The choice is remembered in the browser and applies to the pause
  before a bot's call or card, the reveal time of a trick, and the delays between dealt packets.
- "Quick" never skips information: a call or a card still appears before the next one, and the status text still names
  them. Reduced motion keeps its own rule and is never slower than the chosen pace.
- Online tables keep the server's own timings; the setting only changes how long the table shows what the server sent.
- Tests: the delays are computed from one table of paces; every existing delay constant goes through it.

Out of scope: per-bot speeds.

Delivered: design in `docs/superpowers/specs/2026-11-13-pace-design.md`.

**US-148 — Unlock table themes by playing**

As a player, I want new table and card-back themes to unlock as I play, so that progress shows on the table.

Acceptance criteria:

- Beyond the three themes of US-087, at least three more themes are locked at first and unlocked by goals the player
  already has (US-113): for example a first win, a streak, a hundred rounds. A locked theme shows what unlocks it.
- Unlocks are kept with the account when signed in, and in the browser otherwise; none is bought, and none changes play.
- Each theme has its own card back and passes the contrast checks of the existing themes.
- New texts are translated into French and Dutch; the locked state is announced to screen readers.

Out of scope: purchasable items, and avatars.

Delivered: design in `docs/superpowers/specs/2026-11-13-unlockable-themes-design.md`.

**US-149 — Why did the bot play that?**

As a player, I want to tap a bot's card or call in the round review and see why it chose it, so that I learn from them.

Acceptance criteria:

- In the round review (US-066, US-067), each bot play and call can be opened to show the reason the bot's strategy gives
  (for example "cash a master card", "keep trumps", "support the partner"), reusing the hint engine's reasons.
- The explanation is given for the bot's own view of the round, from its hand and what it had seen, never from cards it
  could not see.
- The reasons are available in English, French and Dutch; a play without a known reason shows nothing rather than a guess.
- Tests: reasons for fixed deals; a hidden card never appears in an explanation.

Out of scope: explaining other humans' plays, and a live mode during play.

Delivered for the bots' cards (not their calls): design in `docs/superpowers/specs/2026-11-13-bot-reasons-design.md`.

**US-150 — A daily deal**

As a player, I want one fixed deal each day, the same for everyone, so that I can compare how I play it.

Acceptance criteria:

- Each day (UTC) has one deal, derived from the date and a server secret, so it cannot be known in advance; its variant
  alternates between Belote and Contrée.
- A signed-in player plays it once against the Challenging bots in the seat the deal gives them; the score of that one round
  is recorded, and a guest may play it but is not ranked.
- A small leaderboard shows the day's best scores and the player's own rank; yesterday's remains visible.
- No data beyond what a result already stores (US-068, US-084) is kept, and the deal's cards stay hidden until it is played.
- Tests: the same date gives the same deal, two dates differ, a second attempt is refused, the leaderboard orders scores.

Out of scope: streaks, prizes, and replays of past deals.

Delivered: design in `docs/superpowers/specs/2026-11-13-daily-deal-design.md`.

### Phase 17 — Running Beelot

**US-151 — A health route**

As an operator, I want a route that tells whether the server and its database are well, so that a container, a proxy or a
monitor can check it.

Acceptance criteria:

- `GET /api/health` answers 200 with `{"status":"ok"}` when the server can reach its database, and 503 with
  `{"status":"unavailable"}` when it cannot; it takes no authentication, shows no detail and is not rate limited.
- The container image's `HEALTHCHECK` and the container test use it, and the README documents it next to
  `/api/version`.
- The route does not open a table, write anything or reveal configuration.
- Tests: ok with a database, unavailable without; the response never holds an error text.

Out of scope: metrics, and readiness versus liveness probes.

Delivered: the route `src/routes/health.rs`, the image's `HEALTHCHECK` (bash on `/dev/tcp`, so no curl is added), the container test and the README. Not verified before CI: the Rust, the Dockerfile and the container test were written without a toolchain or Docker.

**US-152 — An operator's status page**

As an operator, I want a page that shows the server's state, so that I can see whether it is well without logging into the
machine.

Acceptance criteria:

- `/admin/status` is off unless `BEELOT_ADMIN_TOKEN` is set; with it set, it needs the token (a bearer token or a form
  that sets a short cookie), and any other request gets 404.
- It shows the version, how long the server has run, the database state, the number of open tables by kind, the number of
  connected players, and the last errors of the log (without personal data: no names, no tokens, no addresses).
- It is read-only, makes no request to another site, and works without scripts.
- Tests: off without the variable, refused without the token, the page holds no personal data on a table with players.

Out of scope: acting on tables or accounts, and graphs.

Delivered: design in `docs/superpowers/specs/2026-11-14-operator-status-design.md`, plan in
`docs/superpowers/plans/2026-11-14-operator-status.md`. The route `src/routes/admin.rs`, the log layer `src/logs.rs`, the
`BEELOT_ADMIN_TOKEN` setting and the README. Not verified before CI: no Rust toolchain or crate registry was reachable, so
the code has not been compiled or tested.

**US-153 — Back up the database**

As an operator, I want the database backed up on a schedule and restorable, so that an incident does not lose the matches.

Acceptance criteria:

- The README documents a dump command and a restore command, and the Debian package installs a systemd timer and an
  OpenRC-free cron-style script that run the dump daily, keep a number of copies, and are not enabled by the install.
- The dumped file is written with the owner and mode of the settings file (root and the `beelot` group, 0640), because it
  holds personal data, and the README says to encrypt it before it leaves the machine.
- A CI job dumps a database holding a played match into a fresh one, restores it and checks the match is there, so the
  procedure is tried and not only written.
- Out of scope: off-site copies, point-in-time recovery, and encrypting the backup for the operator.

Delivered: design in `docs/superpowers/specs/2026-11-14-database-backup-design.md`, plan in
`docs/superpowers/plans/2026-11-14-database-backup.md`. The script `packaging/backup/beelot-backup`, the service and timer
(installed, not enabled), the package checks, the CI restore test `.github/scripts/test-backup.sh` and the README section
"Back up and restore". Not verified before CI: no Docker or MariaDB was reachable, so the script was tried only with stubbed
database tools and the CI test has not run.

**US-154 — Logs through OpenTelemetry**

As an operator, I want the server's logs sent to my OpenTelemetry collector, so that I read Beelot's logs next to the rest
of my services without logging into the machine.

Acceptance criteria:

- The server exports its `tracing` events as OpenTelemetry logs over OTLP, through the Logs Bridge API of the
  `opentelemetry` crate and the `opentelemetry-otlp` exporter (HTTP with protobuf, the default of the OTLP specification; the TLS stack
  is rustls, so the binary keeps its glibc floor and adds no OpenSSL). Metrics are US-155 and traces are out of scope.
- It is configured by the standard OpenTelemetry environment variables and by no Beelot-specific one:
  `OTEL_EXPORTER_OTLP_ENDPOINT` or `OTEL_EXPORTER_OTLP_LOGS_ENDPOINT`, `OTEL_EXPORTER_OTLP_HEADERS`,
  `OTEL_EXPORTER_OTLP_PROTOCOL`, `OTEL_SERVICE_NAME` (default `beelot`), `OTEL_RESOURCE_ATTRIBUTES` and
  `OTEL_SDK_DISABLED`. With no endpoint set, nothing is exported, no connection is opened and the server starts as it does
  today. A malformed endpoint stops the start with a message that names the variable.
- The records carry the resource attributes `service.name`, `service.version` (the version `/api/version` reports) and
  `service.instance.id` (generated at each start), the severity, the time, the body (the event's `message`) and the
  instrumentation scope (the event's target).
- The records hold no personal data: only events of Beelot's own crates are exported, and only their `message` is read, so
  no attribute is kept; every other field of an event (names, tokens, addresses) is dropped, as the status page's log
  already does (US-152).
- `RUST_LOG` selects what is exported as well as what is printed. The standard output and the status page's recent errors
  work as before. The exporter's own libraries (`opentelemetry*`, `hyper`, `reqwest`, `h2`) never feed back into the
  export.
- An unreachable collector never slows or stops a match: the export runs on its own thread with a bounded queue that drops
  records when full, and a failed export is reported by the SDK on the standard output. On `SIGTERM` the pending records are flushed, for at most five seconds.
- The README has a section "Send logs and metrics to OpenTelemetry" with the variables, a minimal collector configuration
  (an OTLP receiver and a `debug` exporter) and the list of attributes a record can hold; `beelot.env` lists the variables
  commented out. Renovate groups every `opentelemetry*` crate in one update, because they are released in lockstep.
- Tests: an in-memory exporter receives a Beelot warning with the expected severity, body, scope and resource attributes;
  an event with a `player` or `token` field arrives without it; an event of another crate does not arrive; with no
  endpoint the exporter is not built; a bad endpoint is refused by name. The CI runs a collector in a container
  (`otel/opentelemetry-collector`), starts the server against it, makes a failing request and finds the record in the
  collector's output.

Out of scope: log sampling and the `log` crate bridge. Traces are US-156 (which also puts the trace and span identifiers on the records), and the collector and dashboards are US-157.

Delivered: design in `docs/superpowers/specs/2026-11-14-opentelemetry-logs-design.md`, plan in
`docs/superpowers/plans/2026-11-14-opentelemetry-logs.md`. The layer and the SDK wiring are in `src/telemetry.rs`. Not
verified before CI: written without a toolchain registry, so the OpenTelemetry API calls have never been compiled.

**US-155 — Metrics through OpenTelemetry**

As an operator, I want the server's metrics sent to my OpenTelemetry collector, so that I can chart and alert on traffic
and tables.

Acceptance criteria:

- The server exports metrics over OTLP with the OpenTelemetry metrics SDK, with the same switch as US-154: off unless
  `OTEL_EXPORTER_OTLP_ENDPOINT` or `OTEL_EXPORTER_OTLP_METRICS_ENDPOINT` is set, `OTEL_METRIC_EXPORT_INTERVAL` (default
  60 seconds), the same resource attributes, and the same shutdown flush. The server serves no `/metrics` route: the
  collector converts to Prometheus, and the README shows how.
- The instruments, all with the cumulative temporality of the SDK default:
  - `http.server.request.duration`, a histogram in seconds, with `http.request.method`, `http.route` (the route
    template, such as `/api/tables/{id}`, never the path as requested) and `http.response.status_code`, following the
    OpenTelemetry HTTP semantic conventions; a request that matches no route has the route `unmatched`.
  - `beelot.tables.open`, an observable gauge by `beelot.table.kind`, with the kinds of the status page (US-152).
  - `beelot.players.connected`, an observable gauge, the number the status page shows.
  - `beelot.matches.started` and `beelot.matches.completed`, counters, by `beelot.table.kind`.
  - `beelot.database.up`, an observable gauge that is 1 when the database answers and 0 when it does not, from the check
    behind `/api/health` (US-151), at most once per export.
- No attribute holds a player, an account, a table identifier, an address, a token or a path as requested, so the number of
  series is bounded by the routes, the methods, the status codes and the table kinds.
- Recording a metric takes no lock a request waits on, and an unreachable collector changes nothing for the players, as in
  US-154.
- The README table lists each instrument with its name, unit, type and attributes, and gives an example collector
  configuration that exposes them to Prometheus.
- Tests: an in-memory reader sees a request recorded with its route template and status; two requests to the same route
  with different identifiers make one series; the gauges follow tables and players opening and closing; `database.up` is 0
  with the database down; no attribute value in a full match contains the player's name or a table identifier. The CI
  extends US-154's collector job: after a played match the collector's output holds `http.server.request.duration` and
  `beelot.matches.completed`.

Out of scope: exemplars, per-player or per-account metrics, and a `/metrics` route. Traces are US-156 and the dashboards and alerting rules are US-157.

Delivered: design in `docs/superpowers/specs/2026-11-14-opentelemetry-metrics-design.md`, plan in
`docs/superpowers/plans/2026-11-14-opentelemetry-metrics.md`. The instruments and the request middleware are in
`src/metrics.rs`, the meter provider in `src/telemetry.rs`. `beelot.database.up` comes from a task that asks the database
every 15 seconds (the export callback cannot wait on it), not from a check per export. Not verified before CI: the
OpenTelemetry metrics API calls were written without compiling them.

**US-156 — Traces through OpenTelemetry**

As an operator, I want a trace of each request, so that I see where the time of a slow request went and can follow a
log line to the request that wrote it.

Acceptance criteria:

- The server exports traces over OTLP (HTTP with protobuf) with the same switch and variables as US-154 and US-155:
  off unless `OTEL_EXPORTER_OTLP_ENDPOINT` or `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` is set, and the sampler is the
  standard one (`OTEL_TRACES_SAMPLER` and `OTEL_TRACES_SAMPLER_ARG`; `parentbased_always_on` when unset). The spans are
  made with the OpenTelemetry API itself, not bridged from `tracing` spans, so each carries only the attributes written in
  the code.
- Every request has a server span named `{method} {route}`, with `http.request.method`, `http.route` (the template, never
  the path as requested) and `http.response.status_code`, and the status `error` for a 5xx. A `traceparent`
  header from a proxy sets the parent (W3C Trace Context); the response carries none.
- The database calls of the repository functions in `db/` are child spans named `beelot.db {operation}` with
  `db.system.name` set to `mariadb` and no statement text; table actions are child spans `beelot.table {action}` with
  `beelot.table.kind`. Nothing else is instrumented.
- No span holds personal data: a span has only the attributes of the functions that build them, which tests list, so a
  field a handler knows cannot leak; no query string, path parameter, client address, user agent, name, token or
  identifier of a table, account or match is kept.
- The log records of US-154 carry the `trace_id` and `span_id` of the span they were written in, so a log line leads to
  its trace and back.
- A collector that does not answer changes nothing for the players, as in US-154; the pending spans are flushed on
  `SIGTERM`.
- Tests: an in-memory exporter receives a request's span with the route template and status, and its database child; two
  requests to one route with different identifiers give the same span name and no identifier; a `traceparent` becomes the
  parent; the attributes of each kind of span are exactly the ones listed; a log record has the trace identifier of the span it was
  written in. The CI collector job of US-154 finds the span of a request.
- The README documents the sampler variables and the span list.

Out of scope: traces from the browser or the Android app, span links, tail sampling, and spans for the bots' moves.

Delivered: design in `docs/superpowers/specs/2026-11-14-opentelemetry-traces-design.md`, plan in
`docs/superpowers/plans/2026-11-14-opentelemetry-traces.md`. The spans are in `src/traces.rs`; the repository functions of
`db/` run inside `traces::db`, and the table action in `TableRegistry::act` inside `traces::table_action`. Not verified
before CI: the OpenTelemetry tracing API calls were written without compiling them, and the in-memory exporter test of the
story is replaced by tests of the span names, attributes and parent extraction, and the CI collector.

**US-157 — A complete observability stack**

As an operator, I want to start a whole OpenTelemetry backend next to Beelot with one command, so that logs, metrics and
traces are stored, searched and charted without assembling the pieces myself.

Acceptance criteria:

- `packaging/container/compose.yaml` gains a profile `observability`: `docker compose --profile observability up -d` also
  starts one container of OpenObserve (one Rust binary that stores and searches logs, metrics and traces, with its own
  web interface and an OTLP/HTTP receiver, so no separate collector runs), with its image tag pinned and updated by
  Renovate. Its port is on the compose network, and the web interface is published on `127.0.0.1:5080` only. The
  password of its root user comes from `.env` (`OPENOBSERVE_ROOT_EMAIL`, `OPENOBSERVE_ROOT_PASSWORD`), which the compose
  file refuses to start without, like the other `change-me` values.
- Under the profile, Beelot is given `OTEL_EXPORTER_OTLP_ENDPOINT=http://openobserve:5080/api/default` and the
  `Authorization` header OpenObserve wants in `OTEL_EXPORTER_OTLP_HEADERS` (the Basic token is in `.env`, with the command
  that makes it in `.env.example`); without the profile nothing changes.
- A one-shot service of the profile loads, through OpenObserve's HTTP API and from files in the repository, a "Beelot"
  dashboard (the request rate, the 95th percentile of the request duration and the share of 5xx by route, the open tables
  by kind, the connected players, the completed matches, whether the database is up, and the recent warnings and errors
  of the log) and one alert: the database is down for two minutes. Loading it twice changes nothing. The alert has no
  destination, which the README says an operator adds.
- The data lives in a named volume, and the retention (14 days by default) is a variable of `.env`.
- The README has a section for it: what it costs (the CI prints the container's memory and the image size after a played
  match, and the README quotes them), that OpenObserve is AGPL-3.0 like Beelot, that the data stays on the operator's
  machine, and how to point Beelot at another backend (OpenObserve Cloud, Grafana Cloud, SigNoz, Honeycomb or any OTLP
  endpoint) with `OTEL_EXPORTER_OTLP_ENDPOINT` and `OTEL_EXPORTER_OTLP_HEADERS` instead.
- A CI job starts the stack with the profile, plays a solo match through the API, and then asks OpenObserve's search API for
  the match's log line, the request's trace (and that the log line carries its trace identifier) and the match counter,
  and asks for the "Beelot" dashboard and the alert; it fails if one is missing.

Out of scope: high availability, TLS or single sign-on in front of the web interface, other backends shipped in the
repository, Kubernetes manifests, and the alert destinations.

Delivered: design in `docs/superpowers/specs/2026-11-14-observability-stack-design.md`, plan in
`docs/superpowers/plans/2026-11-14-observability-stack.md`. Deviations: the `OTEL_*` lines are set in `.env` by the operator
(compose cannot give a service variables by profile); the CI sends traffic (version and health requests) instead of playing
a match, and the memory and image size are printed in its log, not yet quoted in the README. Not verified before CI: the
OpenObserve image tag, its dashboard (version 5) and alert (v2) JSON, the stream and metric names, and the search calls were
written from its documentation without running OpenObserve.

**US-158 — Traces from the browser**

As an operator, I want the web client's requests to join the server's traces, so that I see a slow action from the click to
the database, and the errors players hit in their browser.

Acceptance criteria:

- Off by default and enabled by the operator (`BEELOT_BROWSER_TRACES=true`) only when the server exports traces (US-156);
  when it is off, the client loads and sends nothing and its code is not fetched.
- The client makes a span per API call and per WebSocket connection, and puts a `traceparent` header on its API calls
  (W3C Trace Context), so the server span of US-156 is its child. The spans are sent to a route of the server, which
  forwards them to the collector, so the browser never holds the collector's address or credentials and no CORS rule is
  needed.
- The route accepts only OTLP/HTTP spans of the client, at most 64 KiB per request and a fixed rate per client address
  (the token of US-148, never the address), drops every attribute but the ones the client sets (`http.request.method`,
  `http.route`, `http.response.status_code`, and `beelot.client.error` for a failed call), and rewrites the resource to
  `service.name=beelot-web`.
- Uncaught errors and unhandled rejections of the client become a span event `exception` with the error type only, never
  the message, the stack, the URL or anything typed by the player.
- No cookie, local storage entry or identifier is created for it; the trace identifiers live in memory for one page.
  The privacy page (US-130) says what is sent and that it stays on the operator's machine unless the operator points the
  collector elsewhere.
- Tests: the client's `traceparent` header and span attributes; the route refuses a body over the limit, a foreign
  attribute and an unknown content type, and drops the attributes outside the list; the CI collector finds a
  `beelot-web` span whose child on the server is the request's span.

Out of scope: session replay, web vitals, the Android app, and sampling decisions made by the client.

Delivered: design in `docs/superpowers/specs/2026-11-15-browser-traces-design.md`, plan in
`docs/superpowers/plans/2026-11-15-browser-traces.md`. The client is `static/telemetry.js`, the route and its checks
`src/browser_traces.rs`, and the `beelot-web` provider is built in `telemetry.rs`. Deviations: the client sends its own small
JSON, not OTLP; the route is under the usual per-client limit, not a stricter one; the route template is rebuilt from the path
by replacing the segments with a digit or longer than 24 characters; the privacy policy says it in a paragraph of its "data" section (version
2026-11-15), the sections being fixed by US-130. The client's span identifiers are handed to the SDK by the `beelot-web` provider's id generator (the span builder of 0.33 cannot set them).

**US-159 — Alert destinations**

As an operator, I want the alerts of the observability stack to reach me, so that I am told when the database is down
without watching the dashboard.

Acceptance criteria:

- The `.env` of the compose file takes an optional destination for the alerts: `OPENOBSERVE_ALERT_WEBHOOK_URL` (any HTTP
  webhook, which covers Slack, Discord, Mattermost and ntfy), and optionally `OPENOBSERVE_ALERT_EMAIL` with the SMTP
  settings OpenObserve needs. With none set, nothing is created, as today.
- The one-shot service of US-157 creates the destination and the message template through OpenObserve's API, once (what
  exists is left alone), and attaches the destination to `beelot-database-down`.
- Two more alerts, with the same destination: the request error share (5xx over 5 % of requests for 5 minutes) and no
  telemetry received for 10 minutes (the server or the export is down). Each has a "resolved" message when it clears.
- The message holds the alert's name, its state, the time and a link to the dashboard (`OPENOBSERVE_PUBLIC_URL`, the
  address the operator reaches it by), and nothing else: no log line, no value from a player.
- The README explains the three alerts, the variables and a webhook example for ntfy and for Slack, and says how to add a
  destination by hand instead.
- A CI job starts the stack with a webhook pointing at a small listener container, stops the database, and waits for the
  listener to receive the alert; it fails if none arrives within five minutes.

Out of scope: on-call schedules, escalation, paging services other than a webhook or email, and alerts on business figures.

Delivered: design in `docs/superpowers/specs/2026-11-17-alert-destinations-design.md`, plan in
`docs/superpowers/plans/2026-11-17-alert-destinations.md`. Deviations: OpenObserve has no recovery notification, so a
"resolved" message comes from a companion alert (`<name>-resolved`) that is true for up to 15 minutes after the recovery and
sends once; the error share's recovery compares the 15-minute and the 5-minute shares instead of using a subquery. Without a
destination the alerts stay on the placeholder of US-157. Not verified before CI: `load.sh` was run only against a mock of
the API, so the alert PUT, the email destination and template schemas, the `absent_over_time` and `offset` PromQL support,
and the dashboard link format were written from the documentation without running OpenObserve.

### Phase 18 — Loose ends

**US-160 — Remove the legacy table views**

As a maintainer, I want the old solo table, bidding view and online table deleted, so that the client has one table to keep
working and no flag to test both ways.

Acceptance criteria:

- The `?table=legacy` and `?table=new` switches, the `beelot.legacy-table` entry and the `legacyTable()` helper are gone,
  and so are the `legacy` entries of `soloScreens` and `auctionScreens`, the old bidding view and the old online table
  with its `private-table` DOM and `private-*` IDs (left on purpose by US-121).
- A device that still holds the `beelot.legacy-table` entry loses it on the next load, and `?table=legacy` is ignored
  without an error; the player sees the one table.
- No player-visible behaviour changes: every frontend test that checks the new table still passes, and the tests that only
  checked the flag or the old views are deleted with them.
- The README drops the paragraph on the flag, and US-119, US-120 and US-121 say that the old views were removed by this story.
- Done only after the browser checks of US-119 to US-121 (solo, auction, online lobby and cards, pass and play) pass on a
  real server; the pull request lists them.

Out of scope: a redesign of the table, and removing the pass-and-play handoff.

Delivered: design in `docs/superpowers/specs/2026-11-19-remove-legacy-table-design.md`, plan in
`docs/superpowers/plans/2026-11-19-remove-legacy-table.md`. The `bot-game`, `bidding` and `private-table` views, their
handlers and the styles that only served them are deleted (about 900 lines of script, 170 of markup, 220 of CSS); `viewForPath`
is now the route's view. `?table=` is not read at all, and every load drops `beelot.legacy-table` from `localStorage`. The online
lobby, cards and auction already ran on the new table (US-121), so no player-visible behaviour changed. Deviations: the
`private-form-message` and `join-private-table-form` ids stay, they are the lobby's join form and not the old table; the
`beelot.private-table-session` session key stays as well, the new table still reads the tab's seat from it. Browser checks on a real
server (Chromium at 375x667, MariaDB from `compose.yaml`) were run before the removal and again after it: see the pull request.
Not verified: a device with the old flag set in a real phone browser (checked in Chromium by setting the entry by hand).

**US-161 — Load every alert however late the first request comes**

As an operator, I want the observability setup to load all its alerts on its own, so that a fresh install is never left
with alerts missing until I run the setup again by hand.

Acceptance criteria:

- The alerts that need a metric stream (the request error share and its "resolved" companion) are loaded as soon as the
  stream exists, whether that is after one minute or after a day, without the operator running the setup again. The setup
  no longer ends with "not loaded; run this again" for them.
- A fresh install that has served no request yet is covered: the stream of the request metric only appears with the first
  request, so the setup may not depend on its being there within a fixed time. The design says whether the one-shot
  service stays up and keeps looking, or a periodic run takes over.
- The alerts already loaded are left alone, and the setup stays safe to run again (US-157 and US-159 behaviour).
- The setup says in its log what it is waiting for and when each alert is loaded; it never loops without a delay or fills
  the log.
- The CI observability job starts the stack, plays its match and finds all the alerts loaded, without the 3-minute wait
  that ends in "not loaded" today; it fails if any alert is missing after the match.

Out of scope: new alerts, and changing the thresholds or the destinations of US-159.

Delivered: design in `docs/superpowers/specs/2026-11-19-late-alerts-design.md`, plan in
`docs/superpowers/plans/2026-11-19-late-alerts.md`. `load.sh` no longer waits per alert: it loads what it can, then looks again
every `OPENOBSERVE_SETUP_INTERVAL` seconds (30 by default) until every alert is loaded, says what it waits for when that changes
and every ten minutes, and ends with "all the alerts are loaded"; the service stays up for that (`restart: on-failure`, so a finished
run is not restarted) and the destinations and templates no longer wait for any metric. Deviation, found by reproducing: the
cause was not only the late first request. The stream the alerts and the dashboard waited for, `http_server_request_duration_seconds_count`,
never exists, even after requests: OpenObserve names the histogram's streams `http_server_request_duration_count`, `_bucket`,
`_sum`, `_min` and `_max` (no unit in the name). With the old script the error-share alerts were never loaded and the three request
panels of the dashboard queried nothing, and the CI stayed green because it only checked the database alert. The names are fixed in
`beelot-alerts.json` and `beelot-dashboard.json` (the thresholds and destinations are unchanged), and the CI now fails when any of the
six alerts is missing after the match. Verified: a unit test of `load.sh` against a fake of the API with a virtual clock (a stream that
appears 400 s late, never creating an alert twice) and the full `test-observability.sh` run locally (see the pull request). Not
verified: a real stream that appears days after the start (only the clock is simulated), and that the two request panels of the
dashboard draw in the web interface (the queries were run by the alerts, the panels were not looked at).

**US-162 — Tell the Android app's traces apart**

As an operator, I want to see which traces come from the Android app, so that I can tell a problem of the app from a
problem of the website.

Acceptance criteria:

- The Android app is a Trusted Web Activity (the website in Chrome, full screen), so the spans of US-158 already reach the
  collector from it; this story only labels them. Spans of the client carry `beelot.client.platform` with the value
  `android-app` when the page was opened by the app (its `android-app://` referrer or the standalone display mode, the
  design picks and tries one) and `web` otherwise, and nothing else about the device or the player.
- The browser traces route (US-158) keeps `beelot.client.platform` and the two values only, and drops any other value of it.
- The dashboard of US-157 gets a panel of requests and errors by platform, and the privacy page (US-130) says that the kind
  of client, app or website, is sent with the traces.
- Nothing is sent when browser traces are off (US-158), and nothing new is stored on the device.
- Tests: the platform value for each way of opening the page, the route drops a foreign value, and the CI collector finds
  a span with each value.

Out of scope: native crash reports (the app has no native code), the device model, the Android version, and the app's
version or build.

Delivered: design in `docs/superpowers/specs/2026-11-19-android-trace-platform-design.md`, plan in
`docs/superpowers/plans/2026-11-19-android-trace-platform.md`. `telemetry.js` reads the page's referrer once (`android-app://`
means the app) and puts `platform` on every span; the route turns anything but `android-app` into `web` through a two-value enum
and adds `beelot.client.platform` last on fetch and WebSocket spans, and alone on error spans. The dashboard has the panel
"Requests and errors by platform" (an SQL query on the traces of `beelot-web`; OpenObserve v1.1.2 names the columns
`beelot_client_platform` and `beelot_client_error`, found on a running instance), the privacy policy says it in three languages
(version `2026-11-19`), and the CI posts a span of each value and finds both. Deviations: the compose file now passes
`BEELOT_BROWSER_TRACES` through (empty, so off), because the CI could not otherwise switch the route on; the detection is the
referrer only, so a page loaded again by a navigation inside the app (after signing out, say) counts as `web` (the answer is not stored, as the story demands). Verified: the unit
and frontend tests, and the panel's SQL and the dashboard JSON against a live OpenObserve v1.1.2. Not verified: the referrer Chrome
gives a Trusted Web Activity on a real phone (a simulated one only), the panel drawn in the web interface, and the whole
`test-observability.sh` run (Docker's bridge network does not work on the development machine; the CI runs it).

**US-163 — Reconnect by hand and count the missed moves**

As a player at an online table on a poor connection, I want a button to reconnect and a line saying what I missed, so that
I do not wait on a silent screen and I know what happened meanwhile.

Acceptance criteria:

- The connection note of US-141 and US-142 shows a "Reconnect now" button once the live link has been down for about ten
  seconds; tapping it opens the event stream again and reads the table at once. It is disabled while it tries and the note
  keeps saying that the game is retrying.
- When the link is back after a gap, a short line says how many plays happened at the table meanwhile ("You missed 3
  plays"), and nothing is shown when none were missed; it goes away by itself after a few seconds and never hides the cards.
  The design says where the count comes from (the table's version or its plays, whichever the snapshot already holds).
- A refusal by the server (the table is gone, a bot took the seat) still removes the note and the button as US-142 says,
  and a move is never sent twice by a reconnect.
- The button and the line are translated into French and Dutch (native review pending, as for earlier texts) and work with
  the keyboard and a screen reader (the line is a polite live region).
- Tests: the timing of the button, the count for zero, one and several missed plays, and the transitions of US-142 that must
  not change.

Out of scope: reconnecting by itself faster, replaying the missed plays one by one, and notifications.

Delivered: design in `docs/superpowers/specs/2026-11-19-reconnect-and-missed-moves-design.md`, plan in
`docs/superpowers/plans/2026-11-19-reconnect-and-missed-moves.md`. `reconnect.js` holds the rules and `makeGapTracker`, which
`app-core.js` uses for the stream's gaps: the note after 3 s (US-142, unchanged), the "Reconnect now" button after 10 s (disabled
while it tries, enabled again at the next failure; a tap reopens the stream at once and reads the table fresh), and, when the stream
is open again after a gap that showed the note, a polite status line that stays 5 s above the table. Deviation: the story's "plays" is "moves" (a call is a move too), and the count comes from a new `moves` field
of the snapshot (the calls and cards, the bots' included), not from the table's `version`: the review found that the version also
rises when the seat's own stream drops and returns, so a gap with no move would have said "You missed 2 moves". The gap logic is in `reconnect.js` with injected timers rather than in `app-core.js`, so it is tested with a
fake clock (`stream-reconnect.test.cjs`); the wiring is checked by source assertions. Verified: the frontend tests, the Rust test of the counter (presence and reactions do not count) and the contract fixtures, and in Chromium at
375x667 against a real server and MariaDB (the stream was cut by closing the page's `EventSource` and refusing new ones): note at 4 s,
button at 11 s, a tap disables it and a failed retry enables it again, a gap in which nobody played (the seat's own drop and return
raised the version by 2) shows nothing, and a gap in which the player's call and three bot calls were made showed "Vous avez manqué
4 coups" (the counter went from 1 to 5) and faded after 5 s. Not verified: a real network cut on a phone, and the FR and NL wording (native review
pending).

**US-164 — Play a background music matching the table theme**

As a player, I want an optional background music that matches the theme of my table, so that the game feels pleasant and
matches its look, without anything I did not ask for.

Acceptance criteria:

- Settings gets a "Music" switch, off by default, and a "Music volume" choice (low, medium, high; medium by default). Both
  stay on the device (`beelot.music-enabled`, `beelot.music-volume`) and work with the keyboard and a screen reader.
- Each of the seven table themes (comic, classic-green, midnight, sunset, forest, ruby, gilded) has its own loop, named like
  the theme (`/music/<theme>.ogg`). The loop follows the active theme and changes, with a short fade, when the theme does.
- The music plays only while a table is on screen (cards, lobby or auction) and the page is visible; it pauses when the tab
  is hidden and resumes when it is shown. It is independent from the sound effects switch.
- A browser that refuses to start sound before a tap does not show an error: the start is tried again at the next tap or key.
- The files are loaded only when the music is on, are not kept by the service worker, and each weighs less than 1 MB.
- The tracks are generated by a script kept in the repository (`tools/music/compose.py`), so they are ours and can be redone.
- The new texts are translated into French and Dutch (native review pending, as for earlier texts).
- Tests: the track of each theme, the files, the volume mapping, the conditions to play, the fades, the refused start, the
  service worker, the wiring of the settings and the translations.

Out of scope: a different track per game phase, a mute button on the table, music in the lobby of the app outside tables,
and the Android app's own audio session handling.

Delivered: design in `docs/superpowers/specs/2026-11-20-theme-music-design.md`, plan in
`docs/superpowers/plans/2026-11-20-theme-music.md`. `music.js` holds the rules and `createMusicPlayer` (one looping
`Audio`, driven with an injected clock in the tests); `app.js` and `app-core.js` call `syncMusic()` after a setting, a theme or a
view changes. Not verified: how the tracks sound on real speakers (they were composed and checked by numbers only: no
clipping, no silence, a small seam at the loop point), and the autoplay rules of every mobile browser.

### Phase 19 — Tables that survive a restart

Decided in ADR-006 (Proposed): the table becomes a pure state machine whose changes are events, one task owns each table, the
moves are streamed, and the log is saved so that a deploy no longer ends the games in progress. Build the stories in order; each
ships alone and changes nothing for the player until US-167. Before US-169, the product owner decides the retention of the saved
tables (two hours is proposed) and the wording of the privacy policy. Every story has its own design and plan, written before its
code (see AGENTS.md).

**US-165 — Keep the table's rules in a pure crate**

As a maintainer, I want the rules of a table (seats, lobby, actions, bots' turns, undo, rematch) in a crate with no web or
database code, so that they can be tested, replayed and reasoned about without a server.

Acceptance criteria:

- A new crate `beelot-table` holds the lobby, the seats, the table, the actions, the reactions, the hints and the data of a
  finished match. It depends on `beelot-game`, `serde`, `thiserror`, `time` and `uuid` and on no web, database or async
  crate; a test fails if that changes.
- A refusal is a `Refusal` with a stable code, not the HTTP error type. The server turns each into the response it sends today:
  the same status, the same code, the same English message (a test lists every code against the old messages).
- Before anything moves, a golden run records the snapshot of every seat after every action of scripted, seeded matches (solo
  Classic, solo Contrée with all-trumps, pass-and-play, a private table of four humans, a public table filled with bots, a
  reconnect and a bot takeover, an undo, a rematch). It stays byte-identical after the move.
- The contract files and every existing test pass; no route, JSON, stream, database table, metric name or screen changes.

Out of scope: phases, events, and any change to the rules or the bots.

Design: `docs/superpowers/specs/2026-11-21-table-state-machine-design.md`; plan: `docs/superpowers/plans/2026-11-21-table-state-machine.md`
(items 1 to 6).

Delivered: the crate `crates/beelot-table` (lobby, seats, table, actions, reactions, hints, `Refusal`, `Observer`, the
English messages), the golden run `crates/beelot-server/tests/golden/` (five scenarios, 1,295 hashed snapshots, recorded on the
code before the move and unchanged after it), the purity test and the mapping test of `Refusal`. Deviations: the English text
moved into the crate with the rules, since several refusals share one code (US-170 turns them into codes); the metrics go
through an `Observer` instead of a direct call; `CardView` and `DailyResult` moved with the table. Verified: `cargo fmt`,
`cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace` apart from the tests that start MariaDB with
Docker, which could not run where the story was written (`db`, `health`, `history`, `passkeys`, `privacy`, `sessions`); CI runs them.

**US-166 — Make every table change an event that can be replayed**

As a maintainer, I want each accepted change of a table to be an event, so that a table can be rebuilt from its events and the
later stories can send and save them.

Acceptance criteria:

- The table has a phase (`Lobby`, `Auction`, `Play`) in place of the optional fields that imply it, and one struct for the
  state of the match.
- A command is checked and turned into events (`decide`), and the events are the only thing that changes the table
  (`apply_event`). A bot's call or card is recorded as an event, as is the seed of each deal and the ids of each auction and
  match; applying an event never runs a bot and never draws a random number.
- The table keeps its events and can be rebuilt from them. For every scenario of the golden run, the rebuilt table shows every
  seat the same snapshot as the live one at every version, also when the log is cut at any version, under another clock, and
  with a strategy and an entropy source that fail the test if they are called.
- The golden files of US-165 stay byte-identical, as do the contract files; the registry and the routes do not change.
- Production deals come from a 64-bit seed drawn from the operating system, one per deal (ADR-006, Consequences).

Out of scope: saving or sending events, and any change a player can see.

Design: `docs/superpowers/specs/2026-11-21-table-state-machine-design.md`; plan: `docs/superpowers/plans/2026-11-21-table-state-machine.md`
(items 7 to 12).

Delivered: `crates/beelot-table/src/table.rs` now has a `Phase` (`Lobby`, `Auction`, `Play`) and a `MatchState`, every change is an
`Event` (`event.rs`: 22 kinds) applied by `apply_event` and kept in the table's entries, and `Table::replay` rebuilds a table from
its `Origin` and its entries. The golden files of US-165 are unchanged, and the replay check of `tests/table_golden.rs` passes for
every version of the five scenarios. Deviations (see the design, "What the build changed"): the check and the change are one
`emit`/`apply_event` pattern rather than two separate functions, because `BiddingState` cannot be copied; auction ids are derived
from the deal's seed; and a refused action or a too-late undo no longer forfeits the chance to undo. Verified as for US-165;
the Docker tests could not run here.

**US-167 — Give each table its own task and its own deadlines**

As a player at an online table, I want a completed trick collected, a public table filled with bots and an absent seat taken over
at the moment each is due, and as an operator I want reading a table never to wait for a bot's search, so that the game is
steady and one table's trouble stays at that table.

Acceptance criteria:

- Each table runs as its own task: its commands arrive in order over a channel, and it publishes its state so that the table
  route, the hint, the explanations and every stream read it without locking the table. No read of a table goes through the
  blocking pool; the Challenging bot's search does.
- The table keeps its own deadlines: a completed trick is collected 4 seconds after it was shown (not 4 to 9), a public table
  gets its bots after 60 seconds, a seat disconnected for 2 minutes is taken over, and a table idle for 2 hours is removed. The
  5-second sweep and the minute-long eviction loop of the jobs are gone; the durations stay configurable as today.
- A panic in a table ends that table only: its players get the usual "table closed" answer, the error is logged, and the
  other tables go on. Poisoned locks no longer exist.
- Capacities, tokens, stream tickets, spectator limits and the answers of every route are as before; a graceful shutdown stops
  the tasks.
- Tests with a paused clock: each deadline fires at its time and not before, a read answers while a bot is thinking, a panic
  removes one table, and the golden run and the contract files are unchanged.

Out of scope: saving tables, and several server instances.

Design: `docs/superpowers/specs/2026-11-21-table-task-design.md`; plan: `docs/superpowers/plans/2026-11-21-table-task.md`.

Delivered: each table runs as a tokio task (`crates/beelot-server/src/tables/task.rs`) that owns the `Table`, takes commands
from an unbounded channel and publishes a read model (`tables/published.rs`: one snapshot per viewer, a summary for matchmaking
and the metrics, and the inputs of the hint and the review) after every change. The table route, the stream, the explanations
and the hint's view read it with no lock; where a bot may search (`Table::needs_blocking_bot`) the task moves the table into
`spawn_blocking` and takes it back, so the published state keeps answering. The deadlines are the table's own
(`Table::next_deadline` and `Table::tick`): the bots of a public table at 60 s, a takeover at 120 s, a shown trick collected
exactly 4 s after it was shown, and the idle expiry at 2 h (a read postpones it); the 5-second sweep, the idle-eviction loop and
`matchmaking_sweep_interval` / `idle_sweep_interval` are gone. A panic (in the task or in a search) ends that table only: its
guard removes it and its code from the registry and its callers get the `NotFound` answer a removed table gave. The registry has
no poisoned lock, `shutdown()` stops the tasks, and `main` calls it. Deviations: the golden run is unchanged because it drives
`Table` directly; `TableRegistry::act`, `join`, `quick_match` and `release_account` are now `async`; the test for outcomes the
task produces by itself (a takeover that ends a match) is not written, since a match cannot end without a click; and
`needs_blocking_bot` now holds for any strategy but the Relaxed one, so that a test strategy can stand for a search. Verified:
`cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`.

**US-168 — Stream the moves a player missed**

As a player who comes back after a gap, I want the table to tell me the moves I missed, so that the cards, the sounds, the
screen reader's announcements and the "you missed N moves" note follow what really happened.

Acceptance criteria:

- The stream sends a `snapshot` when it opens and then one `event` for each change, with the event's sequence number as its
  `id`. Each event is built for the seat that receives it: nobody gets another seat's hand, and a deal gives a seat its own
  cards only.
- On reconnect the browser's `Last-Event-ID` gets the events it missed; when the server no longer holds that far back, it
  gets a fresh `snapshot`.
- The table routes and the snapshot's JSON do not change. A page loaded before the deploy keeps receiving `snapshot` events
  for one release.
- The client applies the events to its copy of the table. The comparison of two snapshots in `game-events.js` goes, and the
  announcements for a screen reader (US-074), the bots' expressions and comments (US-088, US-112) and the count of
  US-163 read the events; a gap that held no move still says nothing.
- Tests: a seat never receives another's cards in any event, a gap of any length rebuilds the same table as a fresh snapshot,
  the old `snapshot` events still arrive, and the existing frontend tests pass.


Delivered: the table's task records each change as numbered moments (`tables/stream.rs`: `call`, `card`, `deal`, `trick`, `round`,
`match` and the table's other events without account, seed or match id; the last 400 are kept). `GET /api/tables/{id}/events?events=1`
sends a `snapshot` with the number of the last moment as its `id`, then one `event` per moment with `id` = `seq`; the last of a batch
carries `state`, the snapshot for the receiving seat, and a `deal` carries only that seat's own cards. `lastEventId` or the browser's
`Last-Event-ID` gets the moments after it; a number the table no longer holds gets a fresh `snapshot`. Without `events=1` the stream
still sends one `snapshot` per change, for pages loaded before the deploy (to remove in the next release). The routes and the
snapshot JSON are unchanged. The client (`table-events.js`, `app-core.js`) opens the stream with `events=1`, remembers the last number
and asks again from it, and online tables are announced to a screen reader from the events. Deviations: `game-events.js` stays for
solo tables, which use no stream; the bots' expressions and comments (US-088, US-112) and the missed-moves count (US-163) still read
the snapshot carried as `state`; the moments are not saved (US-169). Verified: `cargo fmt --check`,
`cargo clippy --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `node --test crates/beelot-server/frontend-tests/*.cjs`.
Out of scope: saving events, and WebSocket (ADR-001).

**US-169 — Keep my game through a restart**

As a player, I want my game, solo, pass-and-play or online, to be there when the server restarts for an update, so that a new
version never ends a match.

Acceptance criteria:

- Each table's events and the hashes of its player tokens are saved in MariaDB as the table changes. A match's last move and
  the match's entry in the history are stored in the same transaction, replacing the fire-and-forget write of today.
- At startup the server restores the tables active in the last two hours (the retention the product owner chose): the same
  table ids, seats, tokens, invitation codes and scores. The client's reconnection (US-141 to US-142, US-163) and the "Resume
  your match" card (US-145) bring players back; the seats are disconnected until a stream opens, and the time before a bot takes
  one over starts at the restart.
- A table's saved events are deleted when the table is removed or two hours after its last activity; the nightly retention job
  removes any left.
- Privacy: events refer to seats, and the link from a seat to an account is kept in its own table, which the deletion of an
  account (US-081) clears with one statement; the privacy policy, in its three languages, says what is kept and for how long,
  and `docs/privacy/policy-review.md` records the review, in the same pull request. The export (US-082) and the deletion
  tests cover the new tables.
- A write that fails is logged and the table goes on in memory, as the history does; a saved log the server cannot read (the
  format changed) is dropped with a warning and the server starts.
- Tests with MariaDB: a table restored after a restart answers a stored token and shows the same snapshot; a finished match
  is stored once; deleting an account clears its seats' links; a log of an unknown format is dropped.

Out of scope: several server instances, moving a table between servers, and keeping tables for longer than the retention.

Design: `docs/superpowers/specs/2026-11-21-table-persistence-design.md`; plan: `docs/superpowers/plans/2026-11-21-table-persistence.md`.

Delivered: migration `0009_saved_tables.sql` (`saved_table`, `table_event`, `table_token`, `table_seat_link`); `tables/store.rs`
(the `TableStore` trait, a writer task that takes each table's changes in order, and the revival of a saved table) and
`db/tables.rs` (the MariaDB store). Each table's task sends what it did after every change, with its token hashes; a match a change
finishes is stored in the history in the same transaction as the change (`HistoryRecorder::store_in`) and no longer through the
fire-and-forget sink. The events and the origin hold links, not accounts: `table_seat_link` says whose a link is, and the deletion of
an account clears its links. At startup `TableRegistry::keep_in` restores the tables active in the last two hours (same ids, seats,
tokens, codes, scores), disconnects their human seats at the restart time and drops a table whose log it cannot read, with a warning.
A table that ends deletes its rows (not when the server stops); the nightly job removes tables idle for two hours. The export lists
`savedTables`; the policy (en, fr, nl) says what is kept and for how long (version 2026-11-21) and `docs/privacy/policy-review.md`
has a pending row for it. Product owner: the wording and the two-hour retention still need your decision, so this pull request is
not auto-merged. Deviations: events and origins are stored as JSON text; a write that fails leaves a hole in the log, and a table
restored from a log with a hole is dropped like an unreadable one; the restart itself is not an event of the table. Verified: `cargo fmt --check`,
`cargo clippy --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `node --test crates/beelot-server/frontend-tests/*.cjs`.

**US-170 — Send message codes, not English sentences**

As a maintainer, I want errors and auction lines sent as codes with parameters, so that rewording an English sentence cannot
silently break its French and Dutch translations.

Acceptance criteria:

- Every error and every auction, call and announcement line of the table is sent as `{code, params}`; the English `message`
  stays in the responses for one release, for pages loaded before the deploy.
- The three dictionaries are keyed by code; the patterns of `translateServer` (`i18n.js`) are gone.
- Every text a player reads in English, French and Dutch is the same as today; a test renders each code in each language and
  compares it with the text of today.
- A test fails when a code has no text in a language, and when the server sends a code the client does not know.

Out of scope: new languages, and rewording any text.

Design: `docs/superpowers/specs/2026-11-21-message-codes-design.md`; plan: `docs/superpowers/plans/2026-11-21-message-codes.md`

Delivered: `beelot_table::messages` makes every text (a code, string parameters, the English written beside it) and lists them in
`catalogue()`; error bodies carry `code` and `params` beside `error` (which keeps what it was, since several texts share it) and
`message`; the snapshot carries `messageCode`, `callCode` and `declarationCode`, and the stream's `call` event `callCode`. The page
has the three dictionaries keyed by code (`i18n-messages.js`), the patterns of `translateServer` are gone, and the page no longer
reads English as data: the call kind, the contract badge, the call sound, the bots' coinche, the live region and the Belote
celebration read the codes. `frontend-tests/fixtures/message-texts-today.json` records what the old page showed in each language
and `message-codes.test.cjs` compares every code and sample with it; the catalogue file is kept up to date by a server test, so a
language lacking a code, or a code the page does not know, fails a test. The golden hashes are unchanged (they leave the new fields
out) and the contract files only gain fields. Deviation: seven texts (the daily deal, the undo, the unfinished round and
"Forbidden") were never translated, and stay English in French and Dutch, as today; translating them is a rewording. The English
`message`, `call` and `declarationMessage` stay for one release and are to be removed after it. Verified in a browser at 375x667 and
1280x800, in English, French and Dutch: the call bubbles, the history line, taking a trump, and an invalid invitation code; a Belote
announcement and the online-table texts were covered by tests only.

**US-171 — Load the frontend as ES modules**

As a maintainer, I want each script to import what it uses, so that the order of `index.html` stops mattering and tests import
the real modules instead of reading their source.

Acceptance criteria:

- The scripts are ES modules loaded with `type="module"`, with no bundler, no build step and no new dependency; the content
  security policy (`script-src 'self'`) stays as it is, and so does the service worker's list of files.
- Each module names what it imports and exports; nothing is left in the global scope except what the page needs to start.
  The move is made in steps that each ship, starting with the pure scripts and ending with the `app-*` files.
- The wiring tests import the modules; `app-source.cjs` and the regular expressions over concatenated source are gone, and no
  frontend test is lost. (Delivered with a deviation: see the note below.)
- Verified in a browser at 375×667 and on a desktop width against a real server: solo, auction, online lobby and cards,
  pass-and-play, the settings and the sign-in (as US-160 did), and in the Android app.

Out of scope: a framework, TypeScript, a bundler, and any visual change.

Design: `docs/superpowers/specs/2026-11-21-frontend-es-modules-design.md`; plan: `docs/superpowers/plans/2026-11-21-frontend-es-modules.md`
Delivered in two steps. Step 1: every script outside the `app*` files and `offline.js` became a module (`i18n-nl.js` exports
`dutchLocale` instead of registering on `window`) behind a temporary `globals-bridge.js`. Step 2: the `app*` files and `offline.js` are
modules too; the bridge and the `defer`s are gone; state that several files write (`lastDealKey`, `leaveState`, ...) is changed through
setters of its owner; `main.js`, the last tag, calls `start()` once every module (they import each other in a cycle) has been evaluated.
`index.html` still lists every script, so the service worker's list and the policy are unchanged. `frontend-tests/modules.test.cjs`
checks that every import names an export of its target. `app-source.cjs` and the concatenation of all the `app*` files are gone: the
tests that check DOM wiring in the `app*` modules (they cannot be imported in Node without a page) read the named modules through
`source.cjs`, so those regular expressions remain, per module. Verified in a browser at 375x667 and 1280x800: home, solo auction and a full
round with the round result and review, the next deal, pass-and-play setup, settings (sign-in panel, theme, pace), a private online
table through to its auction; the Android app was not run.

### Phase 20 — Hardening and consistency

Found by a read-through of the server and the frontend (no measurement yet: each performance story starts by measuring, and its
acceptance criteria name the figure to beat). The stories are independent and each ships alone; the first five are the ones
with the most effect. Every story has its own design and plan, written before its code (see AGENTS.md); a story that fixes a bug
needs a test that fails before the fix.

#### The five main ones

**US-172 — Save tables with fewer, cheaper writes**

As an operator, I want the saving of tables to keep up with many busy tables, so that a slow database never makes the server's
memory grow or the saved games fall behind.

Acceptance criteria:

- Before the change, a test or benchmark against MariaDB records the number of queries and the time to save 1,000 changes
  spread over 100 tables; after it, both are lower, and the figures are in the design.
- A change's events are inserted in one multi-row statement; the number of events already saved is kept in memory, not counted
  with `SELECT COUNT(*)` on each change; the origin and the seat links are sent only when they changed; the tokens are written
  as a difference, not deleted and inserted again.
- Pending changes of the same table are merged, and the writer's queue is bounded or sharded by table, so that one slow write
  holds back no other table, and a full queue is logged and counted instead of growing without limit.
- The restart reads the saved tables with a few queries (`IN (...)`), not three per table; the saved tables come back exactly
  as before (the persistence and golden tests pass unchanged).
- Every function of `db/tables.rs` has a `beelot.db` span (see US-188).

Out of scope: a new storage engine, and any change to the saved format.

Delivered: `DbTableStore` keeps in memory what it has saved of each table (the events held, the tokens, the links), so a change sends only
the difference: one `UPDATE` of the activity instead of the upsert with the origin, multi-row inserts for the events (200 at a time), the
tokens as a `DELETE ... IN` and an insert with `ON DUPLICATE KEY UPDATE`, each link once, and no `COUNT(*)` after the first change of a table.
The writer is eight tasks with a bounded queue each (1,024 messages), a table always on the same one: they merge the queued changes of a
table into one save, a slow write holds back only its shard, and a full queue refuses the change with a warning and the count
`beelot.tables.saves_refused`. The restart reads the saved tables with four statements (`IN (...)`, 500 tables at a time) instead of three
per table. `save`, `remove` and `load_active` run under `tables.save`, `tables.remove` and `tables.load_active`, checked by `tests/db_spans.rs`,
and the bodies of `db/tables.rs` are formatted. `tests/table_save_cost.rs` measures 1,000 changes over 100 tables and the read of the 100 tables
(about 7,500 and 301 queries before; the figures after are in the design and in the pull request, from CI's log, because this host cannot run
MariaDB). Not done: the shard count and the queue size are constants, not `Limits`.

**US-173 — Cap the solver endpoints**

As an operator, I want the hint and the round analysis to use a bounded share of the CPU, so that one client cannot slow down
every table.

Acceptance criteria:

- `GET /api/tables/{id}/hint` and `/analysis` run under a limit on how many solves run at once (sized to the cores, configurable
  in `Limits`); over it, the answer is 503 with `Retry-After`, in the usual error body with its own code, and the client says
  so in the three languages.
- Both routes also count against a stricter per-client limit than the general one.
- The analysis of a round is computed once: asking again for the same finished round returns the first answer, which the table's
  version proves is still current.
- The solves and the bots' searches no longer fight over one pool: a test fills the solver limit and shows that a Challenging
  table still plays.

Design: `docs/superpowers/specs/2026-11-22-solver-caps-design.md`; plan: `docs/superpowers/plans/2026-11-22-solver-caps.md`
Delivered: `SolverGate` lets `max_concurrent_solves` hints and analyses run at once (half the cores, at least one, in `Limits`);
over it the answer is 503 with `Retry-After` and the new code `solver-busy`, which has its French and Dutch texts in the
frontend (`static/` rebuilt). Both routes also count against `solves_per_window` (30 per window, against 300 for the general
limit) in the rate limiter. The analysis of a finished round is kept on the table's handle with the version it was made at, so a
repeated request is answered with the first result, without a permit. The solves keep to a few threads of the shared blocking
pool, so a test that holds every permit still sees a Challenging table play; a separate pool was not added. Not done: waiting
briefly for a permit, and coalescing two simultaneous first requests.

**US-174 — Limit the event streams of a token**

As an operator, I want a bound on the open event streams per seat and per table, so that one token cannot hold the server's
memory and CPU.

Acceptance criteria:

- A seat, a device or a spectator token may have at most a few streams open at once (the constant is documented); one more
  closes the oldest or is refused with a code the client understands, and the seat's presence stays right (the existing counter
  is reused).
- The total streams per table are bounded too.
- A change is serialized once per viewer and version, and the bytes are shared by all the streams of that viewer; the moments
  kept for the streams are shared, not copied on each change. A test counts the serializations of a change with ten streams open.
- The stream's behaviour for a normal client (ids, `lastEventId`, snapshot after a gap) is unchanged: `sse.rs` and `event_stream.rs`
  pass as they are.

Design: `docs/superpowers/specs/2026-11-22-stream-limits-design.md`; plan: `docs/superpowers/plans/2026-11-22-stream-limits.md`
Delivered: a table keeps a book of its open streams. A token has at most 4 (`STREAMS_PER_TOKEN`): the fifth closes the token's
oldest, and the seat's presence counter stays right; a ticket remembers the token it was issued to, so streams opened with
tickets count against that token. A table has at most 100 (`MAX_STREAMS_PER_TABLE`); one more is refused with the existing
`capacity-exceeded`. What a change sends is built once per viewer and version and shared by their streams (a test counts the
builds with four streams open), and the moments of a table are one log shared by every version instead of a copy per change.
`sse.rs` and `event_stream.rs` pass unchanged. Not done: a limit per client address.

**US-175 — Make the rate limiter scale and fail open for new clients**

As a player, I want to be able to play even when someone is flooding the server from many addresses, and as an operator I want
the limiter not to be a bottleneck.

Acceptance criteria:

- The limiter does not take one lock for every request: it is sharded (or uses a concurrent map) and is keyed by the address,
  not by a `String` built for each request.
- Expired windows are removed by a background sweep, and a full map evicts its oldest entries instead of refusing every new
  client; a test fills the map with 50,000 clients and shows that a new one is still served, within its own limit.
- The limits keep their values and their messages; the tests of `limits.rs` pass, and a benchmark shows the cost of the
  limiter under concurrent requests before and after.

Design: `docs/superpowers/specs/2026-11-22-rate-limiter-scale-design.md`; plan: `docs/superpowers/plans/2026-11-22-rate-limiter-scale.md`
Delivered: `FixedWindowLimiter<K>` is split over 16 shards, each under its own lock, chosen by a randomly seeded hash; `limit_key`
returns the `IpAddr` (the /64 prefix for IPv6), so a request allocates no key. A full shard drops its expired windows and then
its oldest eighth, so a new client is always served within its own limit (the test fills the map with 50,000 clients); a job
sweeps the expired windows every minute. Benchmark (8 threads, 1,000,000 calls, release, a shared machine): a median of about
350 ms before and about 160 ms after. The test of `limits.rs` that asserted the old refusal of a newcomer on a full map was
changed, as the story reverses that behaviour; the limits, messages and every other test are unchanged.

**US-176 — Untangle the frontend's application layer**

As a maintainer, I want the `app*` modules to depend on each other in one direction and to share their state through one place,
so that a screen can be changed without reading the other ten files.

Acceptance criteria:

- One state module owns what several files write today (the module-level variables of `app-core`, `app-table-ui`,
  `app-celebrations` and the others), with named reads and changes; no other file keeps a mutable variable that another reads.
- The imports go one way: views, then controllers, then the API and the state. No cycle remains among the `app*` files, and
  `modules.test.cjs` fails if one comes back. `main.js` no longer depends on the order of the scripts in `index.html`.
- It is done screen by screen, each step shipping alone with no visible change; a test per step shows the behaviour is kept.
- Verified in a browser at 375×667 and on a desktop width: solo, auction, online lobby and cards, pass-and-play, settings and
  sign-in.

Out of scope: a framework, TypeScript, a bundler and any visual change.

Design: `docs/superpowers/specs/2026-11-22-import-layers-design.md`; plan: `docs/superpowers/plans/2026-11-22-import-layers.md`.

Delivered (satisfied by the rewrite of US-198, plus the test that keeps it so): the `app*.js` files and their script order are gone;
the state is in the rune stores of `web/src/lib/stores/` and in the table's controller, with named reads and changes; the 94
source files have no import cycle, and the layers go one way (views, then the table's controller, then the API and the stores,
then the models, which import none of them). `web/tests/imports.test.ts` replaces `modules.test.cjs` and fails for an import
cycle or for a layer that imports one above it. No source changed. The browser check of the story is US-198's.

#### Backend: security

**US-177 — Trust a caller's trace only when the proxy is trusted**

As an operator, I want the traces I sample to be the ones I chose, so that a client cannot force sampling or pick its trace id.

Acceptance criteria:

- The `traceparent` of a request is used as the parent only when `BEELOT_TRUST_FORWARDED_HEADERS` is on and the request comes from
  that proxy; otherwise the request starts its own trace, and the sampler decides.
- The browser's own spans (US-158) keep working: the page's `traceparent` is accepted for calls the page makes, and a test shows
  both cases.
- The README says when the header is trusted.

Delivered: `traces::caller_trace_trusted` decides whether a request's `traceparent` is a parent: when `BEELOT_TRUST_FORWARDED_HEADERS` is
on, or when `BEELOT_BROWSER_TRACES` is on and the browser marks the call `Sec-Fetch-Site: same-origin` (the page's own calls, US-158).
Any other request starts its own trace and the sampler decides. Unit tests cover each combination and the parent context used. The
`Sec-Fetch-Site` header can be written by a non-browser client, so the page's case is bounded by the operator's opt-in, not
authenticated; the design says so. Design: `docs/superpowers/specs/2026-11-22-trusted-trace-parent-design.md`; plan:
`docs/superpowers/plans/2026-11-22-trusted-trace-parent.md`.

**US-178 — Build every cookie in one place, and mark them secure**

As a player, I want my cookies to carry the same protections everywhere, so that none is sent over plain HTTP by mistake.

Acceptance criteria:

- One module builds the session, CSRF, ceremony and admin cookies; no handler formats a `Set-Cookie` by hand.
- Over HTTPS (`secure_cookies`), every cookie has `Secure`, including `XSRF-TOKEN` and `BEELOT_CEREMONY`, and the clearing
  cookie of the ceremony matches its attributes.
- The session and CSRF cookies take the `__Host-` prefix when served over HTTPS (with the migration of the client's reading of
  the CSRF cookie and a fallback of one release for pages already open); a test lists the attributes of each cookie.
- The tests of `sessions.rs`, `passkeys.rs` and the CSRF rule pass, and a signed-in player is not signed out by the change.

Delivered: `auth/cookies.rs` builds the session, CSRF, ceremony and admin cookies and reads them; no handler formats a `Set-Cookie`
any more. Over HTTPS every cookie has `Secure` (the CSRF and ceremony cookies too, and the ceremony's clearing cookie has the same
attributes), and the session and CSRF cookies are `__Host-BEELOT_SESSION` and `__Host-XSRF-TOKEN`; the ceremony and admin cookies
keep their paths, which `__Host-` forbids. For one release the server still reads `BEELOT_SESSION` (nobody is signed out), sets the
CSRF token under both names over HTTPS and accepts either; the frontend reads the prefixed cookie first (`static/` rebuilt). The
plain names are to go in a later release. Unit tests list the attributes of each cookie; `tests/cookies.rs` shows them over HTTP and
HTTPS. Design: `docs/superpowers/specs/2026-11-22-cookies-one-place-design.md`; plan:
`docs/superpowers/plans/2026-11-22-cookies-one-place.md`.

**US-179 — Remove the compatibility paths that US-170 and the stream change kept for one release**

As a maintainer, I want the temporary paths gone, so that the long-lived player token is never in a URL again and the error
bodies carry one text.

Acceptance criteria:

- `GET /api/tables/{id}/events` refuses `?token=`; only a header or a ticket opens a stream.
- The stream without `events=1` is removed, with the snapshot-per-change mode; every client in the repository (web, Android) uses
  `events=1`, checked by a test.
- The English `message` of the error bodies is removed once a release has shipped US-170; the contract files change in the same
  commit and the release notes say so (a breaking change: `feat!:`).
- Planned only after the release that carries US-170 is out for a full release.

Delivered (in part): `GET /api/tables/{id}/events` no longer reads `?token=`: only the `Authorization` header or a ticket opens a
stream (a real or forged token in the URL is a 401). The snapshot-per-change mode is removed: the stream is always the numbered
one, and a leftover `events=1` is ignored. `frontend-tests/stream-clients.test.cjs` checks that every client of the repository
(web, Android) opens the stream with `ticket=` and `events=1` and never with `token=`. Not done: the English `message` of the
error bodies stays, with the frontend's fallback to it, because removing it is a breaking change (`feat!:`); it is left for a
later major release. Design: `docs/superpowers/specs/2026-11-22-remove-compat-paths-design.md`; plan:
`docs/superpowers/plans/2026-11-22-remove-compat-paths.md`.

**US-180 — Tell a taken passkey from a failed insert**

As a player, I want a database failure not to look like a refused passkey, so that I am not told to try another key when the
server is at fault.

Acceptance criteria:

- Signing up answers 400 only for the unique-key violation on the credential id; any other error is a 500 that is logged, and
  the recorded event is not a `SIGN_UP` failure of the player.
- A test makes the insert fail for another reason and sees the 500; the existing duplicate case still answers 400.
- The deprecated webauthn sign-in call is replaced by its `_v2` form in the same story, with the signature-counter check kept.

Delivered: `db::passkeys::credential_taken` is true only for a unique violation that names the key `passkey_credential_unique`; the
sign-up answers 400 and records the `SIGN_UP` failure for that case alone. Any other insert error is returned as a 500, logged by
the error layer, with no `SIGN_UP` event, and the transaction (the account too) rolls back. `finish_sign_in` calls
`finish_discoverable_authentication_v2` with the identified passkey, and the counter check is unchanged. Unit tests cover
`credential_taken`; `tests/passkeys.rs` has the duplicate case (400) and a failing insert (500, no event, no account). Design:
`docs/superpowers/specs/2026-11-22-passkey-insert-failure-design.md`; plan: `docs/superpowers/plans/2026-11-22-passkey-insert-failure.md`.

**US-181 — Close the small gaps in the limits and comparisons**

As an operator, I want the small limits to be exact, so that none can be passed by luck or by timing.

Acceptance criteria:

- `equal()` compares in time that does not depend on the lengths: both values are hashed, or padded, before they are compared;
  a test covers equal, different and different-length inputs.
- Each table's command channel is bounded, with a clear refusal when it is full.
- Creating a table checks and takes its place in one step, so that concurrent creations never exceed `max_local_tables` or
  `max_online_tables`; a test creates tables in parallel at the limit.

Design: `docs/superpowers/specs/2026-11-22-exact-limits-design.md`; plan: `docs/superpowers/plans/2026-11-22-exact-limits.md`
Delivered: `equal()` hashes both values with SHA-256 and compares the digests, so neither where they differ nor a length
difference shows in the time (a test covers equal, different and different-length inputs; the timing itself is not asserted, as
such a test is flaky). A table's command queue holds 256 commands; a request sent to a full queue is refused with the existing
`capacity-exceeded` (503, `Retry-After`), while the commands sent from destructors (`Disconnect`, `Watcher`, `Stop`) wait for room
in a task of their own. `TableCounts::reserve` checks the cap and takes the place in one atomic step (an `online` gate spans the
private and public kinds), and a `Place` guard gives it back if the creation fails before the table is inserted; a test creates
200 tables in parallel against caps of 10 and 7 and gets exactly those numbers. Not done: sweeping the passkey and events limiters.

#### Backend: performance

**US-182 — Make the leaderboard cheap**

As a player, I want the leaderboard to open quickly even with many players, so that it stays fast as Beelot grows.

Acceptance criteria:

- A migration adds an index that serves `top` and `listed_above` (by variant and rating); `EXPLAIN` of both queries is in the
  design and shows the index used.
- The top of a variant is cached for a short time (a minute, configurable) and refreshed in the background, so the same request
  from many players reads the database once; a player's own rank stays exact.
- The contract of `/api/leaderboard` is unchanged.

Delivered: migration `0010` adds `rating_board_idx (variant, rating, matches)`; `top` and `listed_above` are constants shared with a
test that runs `EXPLAIN` and asserts the index is the key used. `top_cache::TopCache` keeps the top of each variant for
`Limits::leaderboard_cache` (a minute): one load serves concurrent requests, and a stale value is served while one background task
renews it. The player's own rank is still read per request, so it stays exact; hiding oneself invalidates the cache so that it takes
effect at once. The endpoint's contract is unchanged.

**US-183 — Count tables without scanning them**

As an operator, I want the table counts to cost nothing, so that creating a table and the metrics do not walk every table.

Acceptance criteria:

- `counts()`, `kind_counts()` and the capacity check read counters kept per kind, updated when a table is added or removed
  (including a table that ends by a panic); a test compares the counters with a scan after many creations and removals.
- The numbers of the metrics and the status page are unchanged.

Delivered: `tables/counts.rs` keeps three atomic counters (local, private, public). The registry counts a table when it enters
its map and `Removal` (the guard whose `Drop` ends every table, a panic included) uncounts it when it leaves, so the counters
equal the map by construction. `counts()`, `kind_counts()` and so the capacity check and the metrics read three loads instead of
walking every table; their values and order are unchanged. A test compares the counters with a scan after creations and
removals of every kind, including removals by a panic. Not done: making the capacity check and the insertion one step (US-181).

**US-184 — Find an account's tables without asking every table**

As an operator, I want deleting an account (and the nightly retention job) not to message every table, so that the cost does not
grow with the number of tables.

Acceptance criteria:

- The registry keeps an index from an account to the tables where it sits, kept up to date as seats are taken and left, and
  `release_account` messages only those tables.
- The effects of deleting an account are unchanged (seats go to bots, empty tables are removed, saved links are cleared); the
  existing privacy tests pass.

Delivered: `tables/accounts.rs` keeps an index from an account to its tables. Each table's task records the accounts at its
occupied seats (a new `accounts` field of the published summary) when it first publishes and after every change, and `Removal`
clears the entry when the table ends however it ends, so the index follows seats taken and left by construction.
`release_account` reads the index and messages only those tables; the tasks still check the seats themselves, so the effects
are unchanged (the existing release and privacy tests pass). A test counts the commands: one table is asked among thirty-two,
where every one was asked before.

**US-185 — Use the blocking pool only when a bot searches**

As an operator, I want a table to leave the async threads only for commands that make a bot search, so that disconnects and
spectator counts cost nothing.

Acceptance criteria:

- `Table` says, for a command, whether it can make a Challenging bot search (a move, a call, a deadline that makes a bot play);
  other commands run in place.
- A test shows that a disconnect and a watcher change at a Challenging table do not use the blocking pool, and that every
  command that does search still does.
- The golden run is unchanged.

Delivered: `beelot-table` names the kinds of change a task asks of a table (`Work`) and says which can make a bot play
(`Work::can_make_a_bot_play`: an action, a join, a deadline, a released account; not a reconnection, a disconnection or a
spectator). `Table::may_search_for(work)` adds the table's own test (a bot that searches is seated), and the task's `with_table`
goes to the blocking pool only when it says yes. A test shows that a disconnect and watcher changes at a Challenging table leave the
handle's hand-off counter (`blocking_runs`) at 0 while an action that makes the bots play raises it; the golden run is unchanged.

**US-186 — Sweep expired sessions in a batch**

As an operator, I want the sweep of expired sessions to use few queries, so that it stays short after a long outage.

Acceptance criteria:

- The sweep deletes in batches and records the `SESSION_EXPIRED` events in a multi-row insert, still once per session; a test
  with 5,000 expired sessions counts the queries before and after.
- Each session still ends exactly once, even when a request ends it at the same moment.

Delivered: `sweep_expired` ends sessions in transactions of 500 (`db::sessions::end_expired_batch`): the expired rows are read
`FOR UPDATE`, deleted by one `DELETE ... IN`, and their `SESSION_EXPIRED` events go in one multi-row `INSERT`
(`db::events::insert_many`) in the same transaction, so a request that ends a session at the same moment waits and finds it gone:
one end, one event. A test with 5,000 expired sessions counts the server's statements on a one-connection pool: at most 60, against
10,001 before (a delete and an insert per session).

#### Backend: consistency

**US-187 — Keep every SQL statement in `db/`**

As a maintainer, I want one place for the queries, so that the schema is read in one module and each query is traced.

Acceptance criteria:

- The statements of `privacy/deletion.rs`, `privacy/export.rs`, `privacy/retention.rs` and `routes/health.rs` move to functions
  of `db/`; no `sqlx::query` is left outside `db/` and the saved-table writer, and a test (a grep in the test suite) fails if one
  appears.
- The deletion of an account stays one transaction, passed to the `db/` functions as a connection.

Delivered: the nine statements of `privacy/deletion.rs`, `privacy/export.rs`, `privacy/retention.rs` and `routes/health.rs` are functions of
`db/` (`matches::anonymize_seats`, `events::{delete_of_account, last_export, of_account, purge_before}`, `passkeys::dates`,
`accounts::inactive_since`, the existing `accounts::delete`, and `db::ping`), each under `traces::db`, and they take an `Executor`, so the
deletion of an account is still one transaction (it passes `&mut *transaction`). `tests/sql_in_db.rs` fails when a file outside `src/db/`
contains `sqlx::query(`, `query_as`, `query_scalar`, `query_with` or `QueryBuilder`; there is no other exception, the saved-table
writer being in `db/tables.rs`. The privacy, retention and health tests pass unchanged. Not done: the names of the spans, which US-188 changes.

**US-188 — Trace every database call, with a name that tells them apart**

As an operator, I want each database span to say which call it is, so that a slow query can be found in a trace.

Acceptance criteria:

- Every public function of `db/` runs under `traces::db`, with a name made of its module and function (`sessions.insert`,
  not `insert`); the spans' attribute stays the only one (no statement, no value).
- A test fails when a `db/` function is added without a span.
- The span helper takes its block in a form that rustfmt formats, so the bodies are indented like any other code.

Delivered: every `traces::db` span of `db/` is named `{module}.{function}` (`beelot.db sessions.insert`, `accounts.find`, `db.ping`), still with
`db.system.name` as its only attribute. The functions that had no span got one (`tables.purge`, `tables.forget_account`, `tables.of_account`,
and `matches.played_by`, which wraps its `matches.played_by_page` reads); `connect` and `migrate` run once at the start and have none.
`tests/db_spans.rs` fails when a public async function of `db/` has no span of its own name, when a name is used twice, and when a line of code
in `db/` is over 100 characters. That last one is what kept rustfmt from indenting the bodies: it skips a statement with a line that long, so the
SQL strings are cut with a trailing backslash and `cargo fmt` now formats every body. The helper keeps its form, `traces::db(name, async move { .. })`, which
rustfmt formats once the lines are short. The README names the new span. Not done: the trait methods of `DbTableStore` (`save`, `remove`,
`load_active`), which US-172 rewrites with their spans.

**US-189 — Let the spans route take its own body size**

As an operator, I want the browser's spans to reach the collector, so that the traces of the web client are not silently lost.

Acceptance criteria:

- A test sends a batch of 50 realistic spans (over 4 KiB) to `/api/telemetry/spans` with traces on, and gets 204; before the fix
  it gets 413 (this is the regression test).
- The route has its own limit (64 KiB) outside the global one, and the client sends at most the number of spans the server
  accepts (100), in several requests when it holds more.
- The test that sends 70 KB stays, and still gets 413.

Delivered: `limits::size::limit` replaces the fixed layer and picks the limit by path: the spans route gets `browser_traces::MAX_BODY`
(64 KiB), every other route `max_request_bytes`; a declared length over it is a 413 at once, an undeclared one is read through
`Limited`. The page sends at most 100 spans per request (`MAX_SPANS_PER_REQUEST`), in several when it holds more. Tests: 50 spans
(over 4 KiB) get 204, 70 KB still 413, the path-by-path limit, and the client's batches of 100, 100 and 50. Design:
`docs/superpowers/specs/2026-11-22-spans-body-size-design.md`; plan: `docs/superpowers/plans/2026-11-22-spans-body-size.md`.

**US-190 — Refuse a bad database URL the same way everywhere**

As an operator, I want a wrong `BEELOT_DATABASE_URL` to stop the start with a clear message, so that the server never runs with
default options.

Acceptance criteria:

- `AppState::new` returns an error for a URL that does not parse (as `db::connect` does), instead of falling back to the
  defaults, and `main` reports it with the variable's name; the tests build their state through one constructor.
- The README names the variable in the failure message.

Delivered: `db::options` parses the URL and adds the context "BEELOT_DATABASE_URL is not a valid database URL"; `db::connect` and
`AppState::new` (now returning a `Result`) both use it, so a URL that does not parse no longer falls back to the default options. `main`
checks it before connecting and reports it with the variable's name; the README says so. The integration tests build their states
through `tests/common::state_on`. `tests/database_url.rs` covers it without a database.

#### Frontend

**US-191 — Make repeat page loads cheap**

As a player, I want the page to open fast on a second visit, so that Beelot starts at once on a phone with a poor connection.

Acceptance criteria:

- Before the change, the number of requests and bytes of a second load are recorded (browser, 375×667, throttled network); after
  it, the scripts, the styles and the images are served from the browser's cache without revalidation.
- Files are served under names that change with their content (a hash, made by the server at start or by a small script in the
  release step; no bundler), with `Cache-Control: immutable`; `index.html`, the service worker and the manifest stay `no-cache`.
- The service worker's precache follows the new names, and a new version is still seen on the next load, never a new page with
  old scripts (the guarantee of the current worker).
- The content security policy is unchanged.

Design: `docs/superpowers/specs/2026-11-22-immutable-assets-design.md`; plan: `docs/superpowers/plans/2026-11-22-immutable-assets.md`.

Delivered: Vite writes the scripts, styles and fonts as `assets/name-HASH.ext` (the build stays deterministic) and the server sends
`/assets/*` with `Cache-Control: public, max-age=31536000, immutable` (a 404 is never kept); `index.html`, `sw.js`, the manifest,
the icons and the policy keep their names and `no-cache`. The service worker serves the hashed files from its cache first and
still asks for everything else every time, so a new page always names new files (the cache's name follows the content of the
build). The second load at 375x667 on an emulated Fast 3G went from 7 revalidations of the page's files (10 requests with the API
calls) to 1 (4 in all); the figures and how they were taken (a Node server with the same headers, as this host cannot start the
database) are in the design. The CSP is unchanged. The design lists the tests that changed because they named `/app.js`; ADR-007 is
amended. Not verified in a real browser against the Rust server, nor on Firefox or Safari.

**US-192 — Load only the player's language**

As a player, I want my phone to download only my language, so that the first load is smaller.

Acceptance criteria:

- The French, Dutch and message dictionaries are separate modules loaded with `import()` for the language in use (and when the
  player changes it); English needs none.
- About 115 KB of script is no longer loaded for a player in one language; the figure measured before and after is in the design.
- The offline shell still has the language the player chose, and `message-codes.test.cjs` still fails when a language lacks a code.

Design: `docs/superpowers/specs/2026-11-22-lazy-messages-design.md`; plan: `docs/superpowers/plans/2026-11-22-lazy-messages.md`.

Delivered: the dictionaries were already `import()`ed per language (US-198); what stayed in the main script were the French
and Dutch texts of the server's codes (`messageTexts`). They now live in `fr.ts` and `nl.ts` (`frMessages`, `nlMessages`) and
`loadLanguage` fetches them with the dictionary, so a player in one language downloads only that language's texts; English
texts stay in the main script, as they are the fallback. The main script went from 343,060 to 329,491 bytes (111,983 to
108,287 gzipped), the French chunk and the Dutch chunk grew by the same amount. `tests/i18n/lazy-messages.test.ts` fails
when the built main script holds a French or a Dutch text of a code, or when a language answers before it is loaded;
`message-codes.test.ts` still fails for a language lacking a code. The service worker's precache lists every chunk of the build,
so the offline shell has the language the player chose.

**US-193 — Call the API through one wrapper**

As a maintainer, I want every request to the server to share its timeout, its retries, its CSRF header and its error messages,
so that a bad connection behaves the same on every screen.

Acceptance criteria:

- The eight direct `fetch` calls of `app.js` (leaderboard, ratings, statistics, export, delete, sign-out, the passkey ceremony)
  go through `apiJson` or a sibling that shares its code; no `.catch(() => null)` hides a failure from the player, who sees the
  usual connection note.
- One function reads the CSRF cookie, used by the wrapper and by `telemetry.js`.
- A test lists the `fetch` calls of the frontend and fails for one outside the wrapper, the service worker and the telemetry.

Design: `docs/superpowers/specs/2026-11-22-api-wrapper-design.md`; plan: `docs/superpowers/plans/2026-11-22-api-wrapper.md`.

Delivered: in `web/src/lib/api/client.ts` `apiJson` and the new `apiResponse` (the answer whatever its status, for the export, the
account deletion, the sign-out and the passkey ceremony) share one code path for the timeout, the retries of reads, the CSRF
echo and the connection note. The leaderboard, the statistics, the ratings, the version and the privacy page's files use `apiJson`,
with no `.catch(() => null)`: a failed connection shows the usual note and the page its own error state. `lib/api/csrf.ts`
holds the one reader of the CSRF cookie, used by the wrapper and the telemetry. `tests/api/one-wrapper.test.ts` fails for a
`fetch(` outside the wrapper (the telemetry wraps the browser's own) or a second reader of the cookie; the service worker
is outside `src/`.

**US-194 — Keep the browser's storage in one module**

As a maintainer, I want the names and the shapes of what Beelot keeps in the browser in one place, so that a key is never
misspelt or forgotten.

Acceptance criteria:

- One module owns every `localStorage` and `sessionStorage` key (the `beelot.*` names), with typed reads and writes that survive
  a disabled or full storage; no other file calls `localStorage` or `sessionStorage` (a test checks).
- The existing helpers for resumes, unlocked themes and the tutorial use it; what players already stored is read as before.
- The privacy policy's list of what the browser keeps is checked against the module's keys by a test.

Design: `docs/superpowers/specs/2026-11-22-browser-storage-design.md`; plan: `docs/superpowers/plans/2026-11-22-browser-storage.md`.

Delivered: `web/src/lib/storage.ts` owns the 18 device keys and the 3 tab keys (`beelot.*`, the names already in use, pinned by a
test) and the safe `local` and `session` stores, with `readJson` and `writeJson` for the typed values; a disabled, full or
missing storage reads as empty and ignores writes. The helpers for resumes, unlocked themes, the tutorial, goals, the account
offer and the setup, and the sound, vibration, language, settings, table-token and greeting code use it; no other file in `src/`
names `localStorage`, `sessionStorage` or a `beelot.*` key (a test reads the sources). The privacy policy's storage section,
which named a key that does not exist and left out most, now lists every key in French, Dutch and English (its version is the
date of the change), and a test fails when the policy and the module differ.

**US-195 — Keep the player token safe in the page**

As a player, I want a script injected into the page not to be able to steal my games, so that the strict content policy does not
stand alone.

Acceptance criteria:

- A test fails when frontend code uses `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write`, `eval` or `new Function`
  (none does today); the rule lives with the lint of US-196.
- The design records where player tokens are kept and why (the tokens of online tables in `localStorage` for resuming) and what a
  shorter life would change, and the decision is taken with the product owner: keep, or move to `sessionStorage` with a resume
  that asks the server.

Design: `docs/superpowers/specs/2026-11-22-html-sinks-design.md`; plan: `docs/superpowers/plans/2026-11-22-html-sinks.md`.

Delivered: `web/tests/source-rules.test.ts` fails when the sources (`.ts` and `.svelte`) use `innerHTML`, `outerHTML`,
`insertAdjacentHTML`, `document.write`, `eval`, `new Function`, `{@html}`, a string given to a timer, `createContextualFragment`
or `srcdoc` (none does), and checks that its patterns catch each of them; the same sinks are an error of `npm run lint` through
a Biome plugin (`crates/beelot-server/lint/no-html-sinks.grit`). The design records where the tokens are kept (the tab's
`sessionStorage` for every table, the device's `localStorage` for the solo and online resume records), what each holds, and what
a shorter life would cost (guests and the Android app could not resume). The decision recorded is to keep them, proposed to the
product owner and still to be confirmed by them: it is not settled until they say so.

**US-196 — Check the JavaScript in CI**

As a maintainer, I want the frontend checked as the Rust is, so that style and common mistakes do not need a reviewer.

Acceptance criteria:

- A formatter and a linter (Biome, or ESLint with Prettier, chosen in the design for having no build step and few dependencies)
  run in the `check` job over `crates/beelot-server/static` and `frontend-tests`, with a configuration committed.
- The existing code is formatted in one commit that changes nothing else; rules that would need a rewrite are listed in the
  design, not switched on.
- `AGENTS.md` and the README give the command to run locally.

Design: `docs/superpowers/specs/2026-11-22-js-lint-design.md`; plan: `docs/superpowers/plans/2026-11-22-js-lint.md`.

Delivered: Biome (one pinned development dependency, no build step) formats and lints the frontend's TypeScript, JavaScript and
JSON in `crates/beelot-server/web/` (`src/`, `tests/`, `build/`, `e2e/`) and the repository's `frontend-tests/`, with
`biome.json` (in `crates/beelot-server/`, so that it reaches both folders); `static/` is build output and the `.svelte` files and the CSS stay with `svelte-check` (the design says why).
`npm run lint` runs in the `check` job after the type check, and `npm run format` fixes the format; AGENTS.md, the README and the
develop page give the command. The existing code was formatted in one commit that changes nothing else (the build is identical),
then a few lint findings were fixed. The rules that would need a rewrite (`noExplicitAny` 190, `noNonNullAssertion` 88,
`useIterableCallbackReturn` 17, `noAssignInExpressions` 8, `noCommaOperator` 5, `noDocumentCookie` 2) are listed in the design
and not switched on.

**US-197 — Remove files that should not be in the repository**

As a maintainer, I want only sources in the repository, so that a clone holds no build leftovers.

Acceptance criteria:

- `tools/music/__pycache__/` is removed and ignored; the `.idea/` files are removed or ignored by a decision recorded in the pull
  request.
- A check in CI fails when a `__pycache__` or a compiled `.pyc` is tracked.

Design: `docs/superpowers/specs/2026-11-22-repo-leftovers-design.md`; plan: `docs/superpowers/plans/2026-11-22-repo-leftovers.md`.

Delivered: `tools/music/__pycache__/` and the four tracked `.idea/` files are removed from the index, and `__pycache__/`, `*.pyc`
and `/.idea/` are in `.gitignore` (the editor's project files carry no shared configuration and each IDE regenerates them: ignored
rather than kept). `.github/scripts/check-no-build-leftovers.sh` fails when git tracks a `__pycache__/` path or a `.pyc`/`.pyo`
file; the `check` job runs it first, and `frontend-tests/repo-hygiene.test.cjs` tests it on scratch repositories, on this one and
on the ignore rules.

### Phase 21 — A fresh new look

**US-198 — Redesign the look, the motion and the sound**

As a player, I want Beelot to look modern, move smoothly and sound good on my phone, in the browser and in the Android app,
so that it is a pleasure to open and I want to come back; as the product owner, I want it to attract players at first sight.

Acceptance criteria:

- Every screen, sheet and overlay has a new look, the "Honey Night" design of the spec: dark glass surfaces, honey gold as
  the accent, new fonts served from the site, a new deck of cards and card backs, and new looks for the seven table themes
  (their keys, unlocks and music stay).
- Every feature of today stays, with the same addresses, stored settings, API calls and timings of the pace setting: the
  modes (solo, pass-and-play, private and public tables, the daily deal, the tutorial), the table (auction, play, hints,
  undo, announcements, reactions, bot faces and comments, spectators, round result and review, match end and rematch), the
  crew and friends, statistics and leaderboard, settings, account, passkeys and your data, privacy, offline and reconnection.
- New animations for dealing, playing, winning a trick, calls, celebrations, the match end and page changes, following the
  effects setting; a new synthesised sound kit with the same switch; a "your turn" chime; a Vibration switch for phones.
- The frontend is Svelte 5 and TypeScript built with Vite and Tailwind CSS 4 (ADR-007); the build is committed in
  `crates/beelot-server/static/` and CI fails when it does not match the sources. The content security policy is unchanged.
- It works at 320 px wide and up, in portrait and landscape, with a keyboard and a screen reader, in the latest Chrome,
  Firefox and Safari and in the Android app.
- New texts are translated into French and Dutch.
- Tests: the ported logic modules keep their tests; the built page has no inline script or style; the translations cover
  every text of the page.

Out of scope: new game rules, a light mode, new music.

Design: `docs/superpowers/specs/2026-11-22-ui-overhaul-design.md`; plan: `docs/superpowers/plans/2026-11-22-ui-overhaul.md`;
decision: `docs/adr/007-svelte-frontend.md`.

Delivered (it supersedes US-176, the frontend application layer, which this rewrite replaces): the page is rewritten in `crates/beelot-server/web/` (Svelte 5, TypeScript, Tailwind CSS 4, Vite) and built into
`static/`, committed; CI type-checks, tests, builds and fails when the build differs from the committed files (the build is
deterministic). The pure modules were ported to TypeScript with their behaviour and their tests (286 of them, now under Vitest), and the rest of the page is tested too: the stores, the API client and the table's event stream, the effects and the sound kit, the music player, the table's controller driven by the server's recorded snapshots (`tests/contract`), the components mounted in a DOM (the building blocks, the hand, the auction, the round result, the table) and every screen of the page in English, French and Dutch (487 tests in all);
the old page's tests that read its markup and CSS as text went with it, and new tests check the built page against the CSP, the
sources (no markup or style attribute written), the routes against the server's `SPA_PATHS`, the installable app and its offline
shell, the contrast of the colours, and that every text has French and Dutch. `src/table/game.svelte.ts` holds what the table shows
and when: the deal's packets, the calls with their thinking beat, each card's flight (from the tapped card, or from the seat with a
back-to-face flip), the trick gathered to its winner on a layer of its own (an online stream's quick snapshots cannot leave half a
trick), the round's result, the match end and the review. The sound kit is synthesised (FM marimbas and bells, filtered noise,
a compressor and a generated reverb); a "your turn" chime and a Vibration switch are new; the language changes without a reload and
only its dictionary is downloaded. New mark (the bee in a honey hexagon), icons with a maskable one, the Android app's colour, the
README's screenshots and the GitHub Pages site follow the new look; `privacy-policy.json` and the music moved to `web/public/` (the
server embeds the policy from there). Verified with the server's real policy in Chromium at 375×667, 390×844 and 1280×800: home,
setup, solo Classic and Contrée from the deal to the match end, hints, help, undo, leave, the resume card, pass-and-play's cover
(in French), a private table with two players from the lobby to the play, the crew, public, tutorial, statistics as a guest,
leaderboard, settings (live language, themes) and privacy pages; no CSP violation or script error. Not verified: Firefox and Safari,
the Android app on a device, passkeys (no authenticator in the test browser), and the music, which is unchanged.

**US-199 — Learn by playing a coached game with every hand face up**

As a new player, I want to play a real game at a table where I can see every player's cards and am told exactly which card to
play and why, so that I learn how to choose a card rather than only what the rules are.

Acceptance criteria:

- `/tutorial` opens a real table (the table, hand, trick and score of a solo game) against three bots, with the four hands face
  up. The four-question quiz of US-012 remains as its first, short lesson.
- The tutorial starts with scripted lessons: fixed deals with a preset contract, each about one idea (leading trump, winning a
  trick cheaply, following suit, cutting, leaving a trick to the partner, giving points to the partner). After them it goes on
  with a free game on a random deal, with the auction played.
- On each of the player's turns, the coach names the one card to play and says why, in terms of the cards on the table. For every
  other legal card it says why that card is worse ("not the 7, because the partner already wins and the 7 gives away nothing").
- A card other than the coached one is refused with its "why not" explanation, and the player chooses again. In the free game the
  coached card is the Challenging bot's.
- The coach also explains the calls of the free game's auction, with the reasons the hints already give.
- A tutorial game is never saved, counted in the statistics or the rating, or listed; leaving it loses nothing. The lessons done
  are remembered on the device, and the tutorial counts as seen (US-104) when the last lesson is done.
- Every coach text is available in English, French and Dutch.
- It is usable at 375×667: the coach does not hide the player's hand or the trick.

Functional tasks:

- Write the lessons: deals, coached cards and the texts.
- Explain each legal card of a free-game turn, not only the best one.
- Add the tutorial table kind, its refusal and the coach in the table's snapshot.
- Build the coach panel on the table's page.

Design: `docs/superpowers/specs/2026-11-23-coached-tutorial-design.md`; plan: `docs/superpowers/plans/2026-11-23-coached-tutorial.md`.

Delivered: six scripted lessons and a free game on a `Local` table whose origin carries the tutorial; the coach, the face-up hands
and the refusal `tutorial-card` come from the table's snapshot. In the free game the coached card is the rule-based Relaxed bot's
(its reasons can be explained, the Challenging search's cannot), and calls are advised, not enforced (see the spec's amendments).

### Phase 22 — A screen that fits every device

Beelot's browser tests (`crates/beelot-server/web/e2e`) run Chromium on five viewports (320 px, 375 px, an Android profile in
portrait and landscape, a desktop) and check that every page loads and does not scroll sideways. That finds a broken page, not
a broken table: the bidding hand pushed off a short phone (#254) and the partner's seat off-centre (#253) were both found by a
person. This phase turns each of those bugs into a class of automated checks, from the cheapest to the most thorough, and ends
with a few real devices. Build US-201 first: the other stories reuse its checks and its matrix. The rest are independent and
each ships alone.

Every story of the phase only adds tests, CI jobs and documents: none changes what a player sees, except to fix what its own
new checks find (each such fix is a `fix:` commit of its own, with its regression test, as the repository's rules ask).

**US-201 — Check that no screen overflows, clips or overlaps, on every key screen**

As a maintainer, I want the browser tests to check the layout itself rather than only that the page loads, so that a control
pushed off the screen or hidden under another one fails a pull request before a player sees it.

Acceptance criteria:

- A shared helper, `e2e/layout.ts`, asserts four invariants on the current page and is called after each step of the
  scripted flows below:
  - no horizontal scroll: `documentElement.scrollWidth <= clientWidth`, and no element of the page is wider than the
    viewport;
  - nothing important is clipped: every visible button, link, input and card of the player's hand has a bounding box inside
    the viewport, or inside a scrollable container made for it (the hand of a phone, a sheet);
  - nothing overlaps: the hand does not cover the auction panel, the played cards or the scores, and no two interactive
    elements cover each other, except an overlay and the page below it;
  - touch targets: on a touch profile every interactive element is at least 44×44 CSS pixels, or has an exemption written in
    the test with its reason.
- A failure names the element (role and name), the invariant and the numbers, so that the log says what to fix.
- The key screens are driven with the existing fixtures and checked: home, setup, the auction (Classic and Contrée, with the
  coinche choices), mid-trick, the round result, the match end, the review, a private table's lobby (two browser contexts),
  the crew and friends tab, statistics, leaderboard, settings, the Me tab with the sign-in panel, privacy and the tutorial
  (US-199).
- The existing `auction-layout`, `partner-seat` and `pages` tests use the helper instead of their own measurements, and keep
  their regression value: each still fails when its fix (#253, #254) is reverted.
- The helper has a self-test (a page that overflows, clips, overlaps and has a small target) so that it cannot silently stop
  detecting.
- Tests: the self-test; the key screens on the five existing projects.

Functional tasks:

- Write `e2e/layout.ts` and its self-test.
- Script the screens that the solo-round test does not reach.
- List the exemptions found, and fix or justify each.

**US-202 — Test on the sizes of the phones, tablets and desktops that exist**

As a maintainer, I want the browser tests to run on a matrix that follows real device sizes, so that a size between the ones
we try today does not hide a bug.

Acceptance criteria:

- The Playwright projects cover, in addition to today's five: a 360×640 Android, 390×844 and 430×932 iPhones, 768×1024 and
  1024×768 tablets, a 667×375 and an 844×390 landscape phone (the shortest screens), a 1920×1080 and a 2560×1440 desktop.
- The phone and tablet projects use Playwright's device descriptors (user agent, touch, pixel ratio, `isMobile`), and the
  profiles that Playwright does not know keep an explicit one, as the Android ones do now.
- The sizes are one list in one file, each with a reason ("smallest iPhone still sold", "common Android"), so that adding a
  device is one line.
- The layout checks of US-201 run on every project; the long solo round runs on a few of them only (320, a landscape phone, a
  tablet, a desktop), so that the CI job stays under its 30-minute limit. If it does not, the projects are sharded across
  jobs (`--shard`), not dropped.
- A page that ignores the sizes between two breakpoints is caught: a test sweeps the width from 320 to 1280 px in steps of
  40 px, at two heights, on the home page, the setup and the table, with the layout checks.
- Tests: the matrix itself; the sweep.

**US-203 — Run the browser tests in Safari's and Firefox's engines**

As a maintainer, I want the layout tests to run in WebKit and Firefox as well as Chromium, so that a bug that exists only on
an iPhone or in Firefox is found without owning one.

Acceptance criteria:

- Playwright projects for WebKit (iPhone profiles, portrait and landscape, and an iPad) and Firefox (a phone-sized and a
  desktop viewport) run the layout checks of US-201; CI installs `webkit` and `firefox` beside `chromium`.
- WebKit and Firefox run a smaller set than Chromium: the layout checks on the key screens and one scripted solo round on
  WebKit. A test that cannot pass in an engine is skipped there with the reason written in the test, never silently.
- The differences found are fixed, or listed with their cause in the test file when they cannot be (an engine bug).
- The Rust server's and the page's content security policy checks stay the same in every engine.
- Tests: the CI job; one test that fails if a project name of the matrix is missing from the reports.

Not covered: the Android app's WebView on a device (US-209).

**US-204 — Test the longest texts, the largest numbers and the biggest fonts**

As a Dutch-speaking player with a long name, or one who has set a bigger font in their phone, I want the table to stay usable,
so that a long word does not hide a button.

Acceptance criteria:

- The layout checks of US-201 run in English, French and Dutch (the language is a stored setting, so a test sets it before
  the page loads), on every key screen.
- A "worst-case content" fixture seeds: the longest allowed player name, with accents and an emoji, in a name without spaces;
  four such names at a table; the largest scores and the longest list of announcements; a hand of eight cards; a long
  invitation code and a long crew name.
- No label is cut where it matters: a check flags a button, tab or heading whose text is truncated (`scrollWidth >
  clientWidth` with no ellipsis made on purpose) or wraps to more than the lines its layout allows.
- The text-size cases run: the browser's default font size at 200% (the setting, not a zoom), the page zoomed to 200% at 1280
  px, and a page that asks for "large text" on a phone; the controls stay inside the viewport and reachable by scrolling.
- Every text still goes through `t()` with its French and Dutch (AGENTS.md); the test that every text has both stays.
- Tests: the fixture; the three languages; the text-size cases.

**US-205 — Compare screenshots of the key screens**

As a maintainer, I want a screenshot of each key screen on a few sizes compared with the last approved one, so that a change
of look that nobody meant shows in the pull request.

Acceptance criteria:

- Playwright's `toHaveScreenshot()` compares the home, setup, auction, mid-trick, round result, match end, lobby and settings
  on six sizes (320×568, 375×667, 390×844, a landscape phone, a tablet, a 1280×800 desktop), in English; and one screen per
  size in French and in Dutch.
- What moves is frozen so that the images are stable: animations and transitions are off (the page already follows an effects
  setting and `prefers-reduced-motion`), the deal is fixed (the recorded deals of `fixtures/`), the clock, the bots'
  faces and the random names are fixed.
- The images are made and compared in one container image pinned in the repository (Playwright's Docker image of the version
  in `package.json`), because fonts and anti-aliasing differ by machine; a documented command regenerates them there.
- The approved images are committed (under 20 MB in all, as WebP or PNG at 1×) and a changed one fails the job with the
  expected, actual and diff images attached to the run.
- A change of look is approved by committing the new images with it. CI never updates them by itself.
- `pages/docs/develop.html` says when to approve a diff and when to fix the page.
- Tests: the job; one deliberate difference that must fail it.

Out of scope: a hosted review service (Chromatic, Percy); the repository's own images are enough for a project of this size.

**US-206 — Test what a phone's browser does to the page**

As a player on a phone, I want the table to stay usable when the browser's bars move, the keyboard opens or the screen has a
notch, so that the bottom controls are never out of reach.

Acceptance criteria:

- The page's full-height layouts use the dynamic viewport units (`dvh`/`svh`), not `100vh`, and a test fails on a `100vh` in
  the sources (the existing `source-rules` test of the page is where such a rule lives).
- Safe areas: the page declares `viewport-fit=cover` and pads the top, bottom and sides with `env(safe-area-inset-*)`; a
  browser test sets insets (an emulated notch, a home indicator, a landscape notch on the side) and checks that no control sits
  under them.
- The on-screen keyboard: with the keyboard open (the visual viewport shrunk by about 45% of the height), the focused field
  and the button that submits it stay visible on the sign-in panel, the name field and the invitation code boxes, on a 375×667
  and a 360×640 screen.
- Zoom: pinch zoom is never disabled (no `user-scalable=no` or `maximum-scale=1`; a source test fails if it appears), and the
  page stays usable at the browser's 200% zoom.
- The browser's bars: a test resizes the viewport as a mobile browser does when its address bar hides (a height change of
  about 56 px) in the middle of an auction, and checks that the hand and the panel follow without a jump off-screen.
- Rotation: a test rotates a phone from portrait to landscape and back in the middle of a trick, and the table keeps its state
  and its layout.
- Tests: the source rules; the inset, keyboard, resize and rotation cases, on the Chromium phone projects and, when US-203 has
  shipped, on WebKit's.

**US-207 — Check accessibility on every size**

As a player who uses a screen reader, a keyboard or a high-contrast setting, I want the checks that guard it to run on every
screen size, so that the small-screen layout never hides a control from me.

Acceptance criteria:

- `@axe-core/playwright` runs on the key screens of US-201 at a phone, a landscape phone, a tablet and a desktop size, with
  no violation of WCAG 2.2 level AA, except exemptions written in the test with their reason.
- Keyboard: on each key screen, Tab reaches every control in a sensible order, the focus is always visible and inside the
  viewport, and an open sheet traps the focus and gives it back when it closes (a test tabs through and counts).
- Media queries: the screens are checked with `prefers-reduced-motion: reduce` (no animation left that moves a control), with
  `forced-colors: active` and with `prefers-contrast: more`, and the existing contrast test of the colours stays.
- Orientation is never locked: no screen asks the player to rotate the phone.
- Tests: the axe runs; the keyboard run; the three media settings.

**US-208 — Measure how the page loads on a slow phone**

As a player on a low-end phone and a slow network, I want the page to load and respond quickly, so that "it displays
correctly" also means it displays soon.

Acceptance criteria:

- Lighthouse CI runs against the built page served by the server, with the mobile profile (a 4× slower CPU, a slow-4G network)
  on the home page, the setup and a solo table.
- Budgets fail the job: a Performance score of at least 85, a largest contentful paint under 2.5 s, a total blocking time under
  300 ms, a cumulative layout shift under 0.1, and a script and style transfer of a set size (the current size plus 15%).
  The numbers are written in `lighthouserc.json` with the measurements they were taken from.
- The layout shift is also checked by a browser test on the table: playing a trick, opening a sheet and changing the language
  must not move the controls under a finger (a shift score near 0 on those steps).
- The report is attached to the run, and the budgets are rounded up on purpose so that a noisy run does not fail a pull
  request: a budget fails twice in a row before it blocks.
- Tests: the job; one deliberate regression (a large script) that must fail it.

**US-209 — Try Beelot on real devices before a release**

As the product owner, I want a short, repeatable check on real phones before a release, so that what emulation cannot show
(real touch, real fonts, the browser's own bars, the GPU) is seen by a person.

Acceptance criteria:

- A checklist in `docs/` lists the real devices to try and why: one iPhone with a notch (Safari), one small or old iPhone, one
  recent Android (Chrome and the installed Android app of Phase 9), one low-end Android, and one tablet.
- It lists what to do on each, in about fifteen minutes: install the app, play a solo round to the end in both orientations,
  open the keyboard on the sign-in panel, switch the language, join a private table from a second device, lose and regain the
  network (US-141), and what to look for (a clipped control, a jump, a slow animation, an unreadable text).
- A cloud device service (BrowserStack, Sauce Labs or Firebase Test Lab; the choice is made in this story's design) runs the browser
  tests of US-201 on at least three real devices on a release candidate: a workflow dispatched by hand or when a release
  pull request opens, never on every pull request. The credentials are repository secrets, and the workflow does nothing when
  they are absent.
- The result of a run (devices, date, version, what was found) is added to the release's notes or to the pull request, so that
  a regression has a date.
- Tests: the workflow runs on a branch with the secrets absent and succeeds without doing anything; the checklist is linked
  from `pages/docs/release.html`.

Out of scope: a device lab of the project's own.

**US-210 — Document how to test a screen's layout and add a device**

As a contributor, I want one page that says how the layout checks work, so that I can add a screen or a device without
reading all the tests.

Acceptance criteria:

- A page `pages/docs/layout-tests.html`, linked from the documentation index and from `develop.html`, explains: the layers
  (US-201 to US-209), what each catches and what it costs in CI time; how to run one project or one test locally against a
  running server (the command of the repository's guidelines and `BEELOT_URL`); how to open a failure's trace and the diff of a
  screenshot; how to add a screen to the key list; how to add a device to the matrix (US-202); how to regenerate the
  screenshots in the pinned container (US-205).
- AGENTS.md's bug-fix rule for a layout bug points to it: a layout bug fix adds its viewport to the matrix or its screen to
  the layout checks, as its regression test.
- The page follows the design of the other pages of the site, in English like the other documentation pages.
- Tests: every link of the new page and every link to it resolves (a check of the page's links, run in CI with the site's other checks, or added by this story if none exists).

### Decisions required for the roadmap

- ~~Select the rule source for announcements (US-060)~~ (FFB-style, delivered)
  and ~~the tout-atout and sans-atout scales (US-063)~~ (FFB §11, delivered).
- ~~Choose the rating system for US-068~~ (Glicko-2, chosen; delivered with US-068).
- ~~Accept ADR-004 (email links in Spring, Google and GitHub directly).~~
  Accepted; ADR-004 supersedes ADR-003.
- ~~Choose the SMTP provider for production.~~ Not needed since US-084.
- Name the data controller and the privacy contact for the privacy policy:
  set through `BEELOT_PRIVACY_CONTROLLER` and `BEELOT_PRIVACY_CONTACT` where
  Beelot runs (see the README).

**US-228 — Get an opt-in notification when my table is waiting**

- Delivered: design in `docs/superpowers/specs/2026-12-04-notifications-design.md`, plan in `docs/superpowers/plans/2026-12-04-notifications.md`. Opt-in switch in Settings (off by default, kept as `beelot.notifications`); the browser's own `Notification` is shown only while the tab is hidden, for the player's turn and for a friend's invitation; no third-party service, texts in every language.

## Decisions required before implementation

- Confirm the initial platform: web, mobile, or both.
- Confirm whether online play is in scope for the first release or follows the
  AI-only playable version.
- Select the authoritative classic-Belote rules source and regional options.
- ~~Decide whether guests may play online and what account model is required.~~
  Guests play every mode; accounts sign in with a passkey (US-084, ADR-005).
- Define the privacy, moderation, and age requirements before adding chat or
  public matchmaking. (US-020 offers preset reactions only, with no free text,
  so it needs none of them.)

**US-200 — Show whether the player is signed in**

As a player, I want to see at a glance whether I am signed in, and to reach my account from any page, so that I know I can keep
my results and do not wonder where to sign in.

Acceptance criteria:

- A round account button sits at the top right of every page, the table included, on phones and on the desktop.
- A guest sees an outlined user icon with the words "Sign in"; activating it opens the sign-in panel of the Me tab.
- A signed-in player sees a filled user icon with no text, named "Signed in as {name}"; activating it opens the Me tab.
- Nothing is shown until the account has loaded, so no state flashes.
- Every text is available in English, French and Dutch.

Design: `docs/superpowers/specs/2026-11-23-account-icon-design.md`; plan: `docs/superpowers/plans/2026-11-23-account-icon.md`.

Delivered: `AccountButton` in the shell (`web/src/shell/AccountButton.svelte`), mounted in `App.svelte` beside the banners. The
guest pill opens the sign-in panel through `signInRequest`; the texts reuse the existing "Sign in" and "Signed in as {0}" keys.
