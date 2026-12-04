# Players and tables active in the lobby (US-229)

Issue #555. A player looking for a public game sees how many players wait and how many tables are in play, so they know
whether humans are around before bots fill the seats.

## Behaviour

- The "Find a game" page (`/online/public`) shows two numbers above the quick-match card: **Players waiting** and **Tables in
  play**. They are shown only once the server has answered; if the request fails the line is simply absent.
- *Players waiting*: the humans seated at public tables that still wait for players (bots are not counted).
- *Tables in play*: the public tables that have started and hold at least one human. Private and local tables are never
  counted.
- Numbers are formatted in the language's digits (`formatNumber`). The two labels go through `t()` and exist in every
  language that has the page's other texts.

## Server

- `TableRegistry::lobby_activity()` reads the summaries the public tables already publish (no new tracking, no table lock).
- `GET /api/lobby/activity` returns `{ "waiting": n, "tables": n }`. No name, id or account appears.
- The answer is cached in a `TopCache` (the leaderboard's cache, US-182) for `limits.lobby_activity_cache`, 15 seconds by
  default: however many players open the page, the registry is walked at most once per lifetime, and nobody waits for a
  refresh.
- The route is public and under the general rate limit like every `/api` route.

## Out of scope

- A list of who is online.
- The optional announced "play hours": left for a later story; it needs a product decision on who announces them and when.

## Tests

- Registry: humans waiting and tables in play are counted, private tables and other variants' waiting players are handled
  as specified (`registry_tests.rs`).
- Router (`tests/lobby_activity.rs`): the JSON shape, no name in the answer, the answer is cached.
- Layout (`e2e/key-screens.spec.ts`): the public lobby with large numbers, in the default language and in Arabic.
