# Report a problem or rate a game from the app (US-245) — design

Issue #571. Two small ways for a player to tell us what they feel, without an account and without being identified.

## Goals

- A "Report a problem" link opens a prefilled GitHub issue holding the version, the screen and the language.
- After a finished match, an optional, dismissible "Was this game fun?" with Yes / No. It is not asked again for a while.
- The answer is kept as an anonymous counter and the privacy policy says so, in every language it has.
- Every new text goes through `t()` in all the UI languages.

## Non-goals and anti-goals

- No support inbox, no free text sent to the server (out of scope in the story).
- Never keep a player id, a session, an IP address, a table id or a finer time than the day with an answer.
- The prompt never blocks the rematch or hides the other buttons of the match end.

## Approaches (for the answers)

1. **Anonymous daily counters (chosen by the product owner).** One row per day, mode, language and answer, with a count.
   Nothing links an answer to a player, so there is little to say on the privacy page.
2. Anonymous rows per answer: allows finer analysis, but a timestamp plus a mode plus a language can single someone out.
3. A metric only: no schema, but nothing persists across restarts.

## Design

**Server.** Migration `0020_game_feedback.sql`: `game_feedback(day DATE, variant VARCHAR(16), language VARCHAR(8),
answer VARCHAR(3), total INT UNSIGNED, PRIMARY KEY (day, variant, language, answer))`. `POST /api/feedback/fun` takes
`{"answer":"yes"|"no","variant":<code>,"language":<code>}` and answers 204. It reads no session and no cookie. The variant
and the language must be on the lists of the server (the variant codes of `beelot_game::Variant`, the UI language codes);
anything else is a bad request, so the table cannot be filled with free text. The count is an upsert
(`INSERT … ON DUPLICATE KEY UPDATE total = total + 1`), the day comes from the server's clock. The general per-client
rate limit already applies to `/api/*`. The counters are never deleted: they hold no personal data.
`/api/version` also gives `repositoryUrl` (the operator's `BEELOT_REPOSITORY_URL`) so the client can build the issue link.

**Client.**
- `models/game-feedback.ts`: the device state `{matches, askedAt}` under the new key `beelot.feedback` (listed in
  `storage.ts` and in the policy's "storage" section); `shouldAsk` is true when nothing was asked yet or at least
  `FEEDBACK_COOLDOWN` (5) finished matches passed since a Yes, a No or a dismissal; a corrupt or blocked storage asks again.
  The same file builds the issue URL: `${repositoryUrl}/issues/new?title=…&body=…` with the version, the screen (the first
  segment of the path only, so no table id or invite code leaves the device) and the language, then an empty "What happened?"
  section. Only `http(s)` repository URLs are used; without one the link is not shown.
- `table/FeedbackPrompt.svelte` in `MatchEnd.svelte`, below the recap, hidden while the account offer is showing:
  "Was this game fun?" Yes / No / Not now. An answer posts and thanks; a failed post is silent (the answer is optional).
- `ui/ReportLink.svelte`: "Report a problem", used in the home footer next to the version and in the match end.

**Privacy.** A section of the policy (en, fr, nl) says the answer is a counter by day, mode and language, kept without
account, address or table; `beelot.feedback` is added to the storage list.

## Left to the builder

The exact wording of the texts (English is the key; fr and nl required, the other languages as the repository does for
new texts), the styling, and the placement within the match end.

## Tests

Server: the route stores and increments, refuses an unknown answer, variant or language, keeps no other column. Client:
the model (cooldown, corrupt storage, URL with no table id), the storage test that lists keys, the policy's keys test, and
a layout check of the match end with the prompt (`e2e/key-screens.spec.ts`).
