# Design: Daily — one hub for today's deal, your result and the boards

**Status:** draft for approval. Story US-274 (issue #719, Phase 23.4, story 23.4.2) within [Beelot's complete experience remake](2026-12-19-complete-experience-remake-design.md) (§4 route contract, §5.4 Daily). Visual reference: the Daily section of the [mockup gallery](2026-12-19-complete-experience-remake-mockups.html), refined by the [visual polish gallery](2026-12-20-remake-visual-polish-mockups.html). Follows US-273 (#718, Tables) and the daily deal of US-150 and US-239 (the server's `/api/daily`, unchanged).

## 1. Intent

Today the Daily tab opens the leaderboard page (US-268): the Daily board is a card at the bottom of Rankings, and the home screen's Daily card starts the deal straight away. A player who wants to know what to play, what they did and where they rank has to look in two places, and a guest sees the board but no explanation of what the deal is.

Success: one **Daily hub** at `/daily` shows today's deal, its variant, the Challenging-bot rules, the one-attempt and played state, the result, your own rank and eligibility, and the Today and Yesterday boards. The home Daily card and the Rankings page deep-link to it. Every load state has its own text.

## 2. Scope

In (the acceptance criteria of #719):

1. **One hub** at `/daily` (view `daily`, tab Daily) with: today's deal and its variant name, the Challenging-bot rules, the one-attempt and played state (not started, started, finished with the score), the result, the Today and Yesterday boards (a segmented control on the page).
2. **Own rank and eligibility are explicit.** The hub says in words what the viewer's state means: a signed-in player who has finished sees "Your rank: N (score)"; a signed-in player who has started but not finished is told the attempt is open; a guest reads "Guests can play it but are not ranked."; a signed-in player who has not played yet is told the first attempt is ranked.
3. **Entry points deep-link.** The home screen's Daily card opens `/daily` (it no longer starts the deal itself); the Rankings page keeps a Daily card that opens `/daily`, and its own Daily board section is removed (the board now lives in the hub).
4. **Guests can read the boards** (the server already allows it) and can play the deal unranked.
5. **States.** Loading, empty board ("No score yet for this day."), guest, offline (the connection is down: an ApiError flagged `network`), error (any other failure) with Retry, and played. Each is a separate text on the page.
6. **Tests.** Daily journeys: played, not played, and offline, as component tests and as pure model tests.
7. **Texts and layouts.** Every new text goes through `t()` with its translations in the dictionaries (English is the key, so each new text is also added to each language file). Layout checks in the device matrix, large text, RTL and long names are the existing `e2e/` cases; this change adds the hub to the screen list.

Out:

- **Goals and streak.** The server's daily API has no streak. The hub shows the existing goal line (`goalText()`, which is not a daily figure) and no streak number. A daily streak needs a server field and is a separate story.
- **Seasonal rankings** (US-276).
- **Any server or API change.** `GET /api/daily` and `POST /api/daily` are unchanged; the route `/api/daily` is still read with `?day=today` and `?day=yesterday`.

### Anti-goals

- No second Daily page: `pages/Leaderboard.svelte` keeps the Rankings only; the Daily board section is moved, not copied.
- No new storage key; the attempt state comes from the API.
- No change to the start rule: a signed-in player has one attempt a day, a guest may play it as often as they like, unranked.

## 3. Approaches

1. **A hub page `pages/Daily.svelte` (chosen).** One page with the deal card, the result, and the boards. Smallest change; the existing `DailyInfo` model and `dailyCard()` cover the data.
2. A Daily feature folder with sub-components. More files for a page of about 200 lines; rejected for now.
3. Keep the board on Rankings and add a link. Rejected: the story asks for one hub with the board in it.

## 4. The hub

- **Header:** eyebrow "Today's deal" (localized), the page title "Daily", and the day's date.
- **Deal card:** the variant's name (Classic Belote, Contrée, or Bela, from `dailyCard()`), one line on the rules ("The bots play at the Challenging level. The same deal for everyone.") and one of four states:
  - not started: a "Play today's deal" button (opens the table through `api.startDaily()`);
  - started, signed in, not finished: "Your attempt is open. Finish it or wait for tomorrow's deal." (no button, the table is in Tables);
  - finished: "Your score: N." and the rank line below;
  - guest: "Guests can play it but are not ranked." with the Play button.
- **Result line:** `mine.rank` and `mine.score` when finished (the existing `dailyMineNote()`), else the eligibility sentence.
- **Board:** a segmented control Today / Yesterday; the table of rows (rank, player, score) or the empty note; a loading line while loading; the error text with Retry; the offline text with Retry.
- **Footer note:** the rule of one attempt for signed-in players and the guest rule.

The page loads `/api/daily?day=today` for the card and `/api/daily?day=yesterday` on the Yesterday choice. Both are read with `apiJson`. A failure is an ApiError: `network` means offline, any other is the error state.

## 5. Entry points

- Home Daily card: `href="/daily"`. Its click no longer starts the deal; the Play button lives in the hub.
- Rankings (`/leaderboard`): the Daily section becomes a card "Daily deal: see today's board" linking to `/daily`.
- Tab Daily: `href="/daily"`.
- Route manifest: `{ "path": "/daily", "class": "spa", "view": "daily", "tab": "daily" }`. The server reads the manifest (US-268), so the SPA paths test lists `/daily`.

## 6. Tests

- `tests/models/daily-hub.test.ts`: the pure state of the card (`dailyStatus`), the Yesterday/Today labels, the eligibility text.
- `tests/components/daily-page.test.ts`: played (score and rank shown), not played (Play button, start call), offline (offline text and Retry), error (Retry recovers), guest (not-ranked sentence, boards visible), empty board note.
- `tests/components/app.test.ts` and `crates/beelot-server/tests/skeleton.rs`: `/daily` is a page route.

## 7. Open questions

- The Challenging-bot rules line is one sentence, reviewed with the owner. It names the level and nothing else.
- Goals and streak: the hub shows the goal line only. A streak is a separate server change.
