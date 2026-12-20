# Design: Beelot’s complete experience remake

**Status:** design decisions approved on 2026-12-19; program specification for review. No production implementation has started.

**Artifacts:** [complete wireframe and mockup gallery](2026-12-19-complete-experience-remake-mockups.html) · [first implementation slice: foundation and first-game funnel](2026-12-19-first-game-funnel-design.md) · [design review and visual polish (2026-12-20)](2026-12-20-remake-design-review.md)

## 1. Mandate

Beelot has a strong game engine and many features, but its experience grew one story at a time. The remake turns it into a coherent product that gets an experienced card player from arrival to the first card with less friction, then gives every social, learning, progress and operator feature a permanent home.

The following decisions are fixed:

| Decision | Approved choice |
| --- | --- |
| Scope | Experience, not engine: preserve game rules, existing API/SSE contracts, accounts, saves and every current capability. |
| First audience | Existing Belote, Contrée, Klaverjas, Jass and regional card-game players. Beginners, groups and operators remain fully served. |
| North star | More visitors successfully deal and play their first hand, without sign-up. |
| Delivery | Player app first, then localized acquisition pages and operator/docs surfaces. No big-bang cutover. |
| Frontend | Retain Svelte 5, TypeScript, Vite and Tailwind as build tools; replace the product, component, routing and style architecture. |
| Visual system | One shared component system with three expressions: Modern Card Club (default), Midnight Hive and European Café. |
| Coverage | Every current player, public and operator surface. Clubs/tournaments web UI remains explicitly deferred by US-232; their APIs stay untouched and no unrelated features are added. |

### Non-goals

- No game-rule, rating, auction, account or save-format redesign.
- No framework migration, account requirement, analytics vendor, consent banner or third-party font/tracker.
- No automatic translation of legal/privacy text and no unreviewed native-language copy.
- No new clubs or tournaments screens. US-232 explicitly defers that web UI; their existing APIs remain untouched and any future UI needs its own story, spec and plan.
- No permanent dual frontend. Fallback means a compatibility release with legacy aliases remains immediately deployable while each slice is verified.

## 2. Evidence from the current product

- **Play now opens Setup instead of playing.** The current path is hero → CTA → setup → Deal → loading → deal → auction (`web/src/pages/Home.svelte`, `SetupSheet.svelte`).
- **Navigation competes with itself.** Home mode cards, the setup mode selector and four tabs expose overlapping choices; Pass & play and Public have no dedicated tab (`web/src/lib/models/routes.ts`).
- **Returning players can lose context.** Public quick match leaves and forgets a previous private seat; invite joining redirects through generic Crew; solo exit reopens Setup (`Public.svelte`, `Crew.svelte`, `table/game.svelte.ts`).
- **Related tools are separated.** Daily start is on Home while its board is in Leaderboard; Rules is a sheet over Home; stats, rankings and account offers are easy to miss.
- **The table accumulates chrome.** A floating account button competes with the header, Match End has too many peer actions, and the 1,964-line table controller mixes connection, sequencing and derivation (`App.svelte`, `MatchEnd.svelte`, `table/game.svelte.ts`).
- **The public system is fragmented.** GitHub Pages has EN/FR/NL inline spans and 25 copied doc sidebars; server landings have ten languages in Rust structs; docs are English; invite/privacy translations are EN/FR/NL (`pages/`, `src/routes/landing.rs`, `invite.rs`).
- **Some surfaces are easy to overlook.** `/admin/status` is a scriptless token-protected operator page; seat takeback and public `leaver-wait` states must remain visible (`src/routes/admin.rs`, US-231/233 specs).

## 3. Experience principles

1. **Deal before decorating.** The primary action starts a game; marketing and customization never block it.
2. **One destination per job.** Play, Tables, Daily, Progress and Me have distinct jobs; Rules/Help are utilities, not another tab.
3. **Preserve context.** Resume, setup choices, active seats and connection state survive navigation and failure.
4. **One table state machine.** Lobby, auction, play, result and review are layers of one table, not separate implementations.
5. **Progressive disclosure.** Advanced rules and secondary utilities stay available without competing with the primary action.
6. **Accessible expression.** Three visual families may change tokens and motion, never readability, keyboard operation or game behavior.
7. **Privacy by default.** No new identifier, profile, cookie or third party is needed to improve the product.

## 4. Information architecture

```text
Player shell
├── Play        /                 Deal now · Repeat last setup · Resume · Game library · Pass & play · Learn
├── Tables      /tables           Quick match · Private create/join/watch · Friends · Invites · Open tables
├── Daily       /daily            Today’s deal · Goals/streak · Result · Today/yesterday board
├── Progress    /stats            Overview · Ratings · Mistakes · Contracts · Matches
│               /leaderboard      Variants · All-time/seasons · Own rank · Top 50
└── Me          /settings         Account · Preferences · Privacy/data · Help · About/version

Utilities and full-screen flows
├── Learn       /tutorial         12 coached lessons + free game
├── Rules       /rules            Search · Card order · Every variant · Offline reference
├── Join        /join/{code}      Dedicated confirmation · Join/watch · Inline errors
├── Friend      /friends/add/{code} Dedicated friend confirmation
├── Hand        /hand/{token}     Card stepper · Every hand · What if? · Share
└── Table       existing IDs      Lobby → Auction → Play → Result → Review → Match end

Operator (separate server-rendered surface)
└── /admin/status                Token sign-in · Health · Tables · Reconnections · Recent errors
```

Goals and streaks move from the transient Home line to **Daily**; longer-term goals and theme-unlock progress are visible in **Progress** and **Me → Appearance**. Privacy, reporting and version move to **Me → About/Privacy** and the match overflow menu. The floating account button disappears; account remains optional in Me and as a dismissible match-end offer.

### Route contract

One classified, language-neutral manifest at `web/src/lib/models/route-manifest.json` is consumed by the Rust server, TypeScript router and contract tests. Entries distinguish generic SPA pages, the existing invite-handler + SPA flow, server compatibility redirects, and server-only landing/admin/asset routes; redirect and server-only entries never enter the generic SPA path set or shadow their handlers. Router registration, ETag computation and table-preload classification all consume explicit manifest metadata rather than path-substring checks. Existing addresses remain valid aliases; shared table, invite, friend and hand URLs keep their exact shapes.

Manifest tests classify client-only entries such as `/index.html` separately from Rust paths and keep `/join/{code}` solely on the existing invite-handler + client flow. Redirect-class entries are network-only in the service worker and never precached. The Phase 7 compatibility artifact specifically carries `/play/now → /play/bot` so rollback cannot strand a shared direct-deal link.

| Destination | Canonical address | Existing addresses that keep working |
| --- | --- | --- |
| Play | `/` | `/index.html` |
| Game library/setup | `/games` | `/play/bot`, `/play/local`, `/online/private/new` with mode preset |
| Direct deal | `/play/now` | Additive public route in Phase 7; Phase 1 proves the controller from Home, and old landing CTAs remain setup aliases until migrated |
| Tables | `/tables` | `/online/private`, `/online/public` open the corresponding panel |
| Daily | `/daily` | Existing Home and leaderboard cards deep-link here |
| Progress | `/stats` = Overview (default), `/stats?panel=matches` = Matches, `/leaderboard` = Rankings | The three segments are links between these addresses; existing addresses render the corresponding panel directly |
| Me / Privacy | `/settings`, `/privacy` | Existing addresses remain valid |
| Learn / Rules | `/tutorial`, `/rules` | Existing addresses open full destinations, not a generic redirect chain |
| Table / Join / Friend / Hand | Existing parameterized paths | Byte-identical |

Unknown document navigations produce a localized, branded 404 with Play, Learn, Docs and Retry actions; `app.rs` serves the SPA shell with HTTP 404 for HTML navigations while API and missing-asset paths keep their existing 404 behavior. In-SPA unknown paths no longer silently select Home. New routes are additive to the classified manifest and Android’s existing URL handling. Before each new canonical route is exposed, a compatibility release ships its legacy redirect/alias and becomes the rollback target—for example, Phase 0 ships `/games → /play/bot` before Phase 1 replaces it with the new library.

## 5. Player experience

### 5.1 Play and the first-game funnel

```text
First visit                         Returning visitor
┌────────────────────────┐          ┌────────────────────────┐
│ Beelot       ● online  │          │ Beelot       ● online  │
│ Your table is ready.   │          │ [Resume Contrée 640–520]│
│ [ Classic Belote ]     │          │ [ Your usual setup ]   │
│ [   DEAL NOW   ]       │          │ [   DEAL NOW   ]       │
│   Choose game          │          │   Choose game          │
│ Daily · Pass · Tables  │          │ Daily · Pass · Tables  │
│ Optional Learn card    │          │ Recent games · Learn   │
│ Play Tables Daily …    │          │ Play Tables Daily …    │
└────────────────────────┘          └────────────────────────┘
```

- **Deal now** immediately creates the last successful setup. The first success-only Recent `{variant, mode}` pair supplies the cross-mode choice and that mode’s per-variant memory supplies options; with no Recent history, a legacy install uses the normalized solo fallback rather than inventing a Pass/Crew success. A first visit uses the authoritative `DEFAULT_SETUP` and `defaultTarget` from `setup-form.ts`: Classic Belote, Relaxed bots, announcements on, all-trumps on and Classic’s real default target; no hard-coded target is applied to every variant.
- **Choose game** opens two steps: searchable library → table setup. All eleven variants remain available, with Recent, Favorites and player-count filters. Step two contains mode, seats/names, bots and variant-valid options; advanced rules are collapsed.
- Recent stores at most five successfully created variant/mode pairs; Favorites stores explicit variant toggles. Their additive local-only `beelot.recent-games` and `beelot.favorite-games` keys are documented in the privacy policy, never synchronized to an account and never sent to telemetry.
- Setup memory is per variant **and** mode. Additive `beelot.setup-memory-solo|pass|crew` values hold the last successful setup and per-variant map; legacy `beelot.setup.solo|pass|crew` and `beelot.bot-game` remain readable and receive a rollback-compatible last-setup write. Old-UI writes cannot erase the additive map. The exact schema and legacy crew fallback are specified in the first-slice document.
- Resume cards remain visible without preventing a new game. Quick match or a new private table explicitly asks before replacing an active seat.
- Dealing, failure and Retry appear on the table. Tutorial and sign-in are optional. The complete interaction and storage contract is in the [first-game slice](2026-12-19-first-game-funnel-design.md).

### 5.2 Tables

Three peer panels—**Find game**, **Private**, **Friends**—replace the generic Crew destination:

- Find game: variant, display name, players online, Quick match, open tables and localized `leaver-wait` minutes. Private tables, solo play and watching are not blocked by a public leaver wait.
- Private: create, six-character join, Watch, invite code/copy/share/QR, open tables and explicit Forget.
- Friends: friend link copy/share, requests, presence and Invite to table. `/join/{code}` and `/friends/add/{code}` open dedicated confirmations rather than redirecting through a generic page.
- Lobby is the table: four seats, Sit here, readiness, owner rules, spectators, bot-fill countdown, Start and Start with bots.

### 5.3 One table and the complete match loop

```text
Lobby → Auction → Play → Round result → Review or next deal → Match end → Rematch
  └────────────── pass-and-play handoff · leave · reconnect · spectator ──────────────┘
```

- No tab bar or floating account button appears at a table. Scores, variant/trick status, seats, central trick and hand share one responsive stage.
- Auction is a sheet over the visible table/hand. It supports take/suit/bid/coinche, contra/recontra, kaput, schieben, Coiffeur slate and Differenzler prediction; every disabled action explains itself.
- Tap once lifts a card and tap again plays it. Enter/Space and swipe remain available. Legal cards rise and carry a non-color signal; illegal cards explain the rule.
- Hint, declarations, reactions, bot expressions/comments, Undo’s existing window, spectators and the Coiffeur/Differenzler scoreboards retain their behavior.
- A returning player sees “A bot plays your seat until the next trick” and the existing handover/takeback toasts. Reconnect preserves the table and shows missed moves.
- Pass-and-play covers the next player’s cards until explicit confirmation. Leave explains bot takeover/seat consequences and exits to Play, not Setup.
- Round Result prioritizes outcome and Next deal; Details and Review are secondary. Review provides every hand, trick stepping, per-card reasons, costly-card summary and Share hand.
- Match End prioritizes Rematch. Back to Play is secondary; View table, New game, Download debug file, Feedback and Report move into overflow. The account offer is optional and dismissible.
- Portrait, landscape, desktop, spectator, large-text, RTL and long-name layouts are required cases, not exceptions.

### 5.4 Daily

Today’s deal, variant details, Challenging-bot rules, one-attempt/played state, goals/streak, result and Today/Yesterday boards share one hub. Own rank and eligibility are explicit. Existing Home and Leaderboard entry points deep-link here.

### 5.5 Progress

Overview, Rankings and Matches are peer segments of one Progress feature with explicit addresses: `/stats` renders Overview (and is the default), `/stats?panel=matches` renders Matches, and `/leaderboard` renders Rankings directly. The segmented control navigates among those URLs; it does not hide all three under an undefined single route.

- Overview: overall/variant/difficulty record, win rate, Glicko rating/history, mistake trend, contracts and recent matches.
- Rankings: variant selector, all-time/quarterly seasons, own rank, eligibility explanation and top 50; Daily links to its board.
- Matches: result, variant, difficulty, score and Review/Replay.
- Guests are not walled off from public rankings or Daily. Sign-in is an inline optional offer explaining synchronization, not a barrier around public content.

### 5.6 Me, Learn and utility screens

- **Me:** optional passkey account, display name/avatar, ten languages + RTL, seven themes/unlocks, effects, pace, text size, four card faces, sound/music/volume/vibration, reactions, bot comments, notifications, leaderboard visibility, export/delete, privacy, help/report and version.
- **Learn:** Lessons and Rules are two views of one utility. The course retains twelve lessons + free game and local progress. Rules provides search, card order and every variant offline. Table Help opens current-variant/legal-card guidance first.
- **Hand replay:** full-screen card stepper, every hand, What if?, explanation and Share; it reuses the review player.
- **Privacy:** readable reviewed translations, effective date and export/delete links.
- Every hub has loading, empty, guest, offline, error and Retry states. Existing operator-gated browser traces remain unchanged and disabled unless the operator enables them.

## 6. Design system: one system, three looks

```text
Primitive tokens → semantic tokens → shared primitives/composites → screen anatomy
                                      ↓
                         Club / Hive / Café expression
```

Themes never change navigation, component structure, game behavior or accessibility. Static CSS custom properties implement the tokens; no runtime CSS-in-JS or inline `style="…"` is introduced.

| Family | Expression | Shape and motion | Typography |
| --- | --- | --- | --- |
| **Club — default** | Warm paper `#f5f0e6`, club green `#0e4f41`, honey `#f2b84b`, ink `#17231f` | 16–20px radii; 160–220ms ease-out; 4px lift | Bricolage display + Geist UI |
| **Hive — dark** | Indigo night/glass, violet `#8b6cff`, luminous honey `#ffc22e` | 20–26px radii; 240–360ms spring, glow and particles | Bricolage display + Geist UI |
| **Café — editorial** | Cream `#f2e8d5`, burgundy `#7a2638`, forest `#244d3a` | 6–10px radii; 120–180ms fade/slide; no bounce | Fraunces display + Geist UI |

Fraunces is self-hosted under SIL OFL 1.1 with Latin/Latin-ext subsets and loads only when Café is selected. It is used for display headings only; card ranks/body copy stay in legible UI fonts, with existing Noto fallbacks for unsupported scripts. Its upstream license and subsets were verified on 2026-12-19; the font and license must be committed together when implemented.

### Existing theme keys remain valid

| Stored key | New expression | Family | Unlock |
| --- | --- | --- | --- |
| `comic` | Club Honey | Club | Free; default key unchanged |
| `classic-green` | Club Green | Club | Free |
| `midnight` | Hive Neon | Hive | Free |
| `sunset` | Café Dusk | Café | Free |
| `forest` | Café Grove | Café | Earned; unchanged |
| `ruby` | Hive Ruby | Hive | Earned; unchanged |
| `gilded` | Hive Gold | Hive | Earned; unchanged |

There is no storage migration and no second theme setting. `beelot.theme`, unlock rules and music associations keep their keys and meaning. Settings groups the same seven swatches under three family headings. During Phases 1–5, `comic` maps to **Club Honey** and the other six keys to a frozen **Legacy Night** compatibility expression: current dark Honey Night chrome plus each key’s existing felt/ring/card-back tokens, reproduced with the new semantic tokens. This is not a fourth target family or a permanent old stylesheet; Phase 6 retires it. Phase 1 atomically updates `THEME_NAMES.comic` and all required dictionaries to the reviewed Club Honey label, and later renames land with their Phase 6 mappings. No key, unlock, music association or player selection is reset.

### Shared accessibility and performance rules

- WCAG AA contrast for every family/felt pair; 44px targets, visible focus, keyboard operation and forced-colors support.
- Legal/selected states never rely on color alone. Ten languages, RTL, large text and long variant names are test matrices.
- OS Reduce Motion forces Reduced; otherwise the existing Full/Reduced/Off setting applies. This deliberately changes the current stored-choice-wins behavior when the OS requests reduction: accessibility needs take precedence, and the stored choice still applies when that OS request is absent. A live `matchMedia` listener applies OS changes mid-session and restores the stored choice when the request ends. All animation continues through the shared motion wrapper.
- Club/Hive reuse existing self-hosted font subsets. Café’s font is conditional. The current 85 kB initial, 143 kB table and 26 kB style gzip budgets remain gates.
- Default Club artwork regenerates the favicon, PWA/Android icons, splash/theme colors, OG image and marketing screenshots. External brand assets do not change with a player’s local theme choice.

## 7. Public and operator surfaces

### Two origins, one content model

| Surface | Role | Required redesign |
| --- | --- | --- |
| GitHub Pages `pages/` | Player marketing plus project/download/hosting path | Club hero, game library, social/learn/privacy proof, distinct Host & Docs band, releases/source/footer |
| Server `/{code}` landings | Localized search acquisition | Scriptless localized hero, direct-deal CTA, game choices, canonical/hreflang/OG and lightweight CSS |
| `/join/{code}` | Invite preview and human join | Safe generic localized crawler card; dedicated name/join/watch confirmation and inline errors; `noindex` |
| `pages/docs/` | 25 operator/rules/developer pages | Five navigation groups, search, breadcrumbs, TOC, prev/next, copyable commands and mobile layouts |
| `/admin/status` | Token-protected operator health | Scriptless Club sign-in/status, health cards, tables, reconnections and recent errors |
| PWA/Android/privacy | Install, offline, verification and data rights | New icons/colors/screenshots, offline/404 pages, unchanged URLs/assetlinks/passkeys and synchronized policy |

Structured content and shared tokens replace duplicated Rust copy, inline language spans and copied sidebars. Two thin renderers preserve the two deployment pipelines; no heavy docs framework is introduced. `{{VERSION}}`, `{{PLAY_URL}}`, `data-play`, fixed asset names and invite `</head>` injection remain compatibility contracts.

### Docs and operator status

The five docs groups are **Get started** (Overview, Install, Configuration, HTTPS), **Operate** (Back up & restore, OpenTelemetry, OpenObserve, Release), **Games & rules** (ten variant guides, Table music, Game debug file), **Build & verify** (Develop, Layout tests, Android) and **Tools & benchmarks** (Bot arena, Solver benchmark). Together they cover all 25 pages. Search is static and self-hosted; grouped navigation and every article work without JavaScript. Articles use a 65–75ch measure, responsive code/tables and an on-this-page TOC on wide screens.

`/admin/status` remains separate from the SPA. It keeps bearer/30-minute-cookie authentication, rate limits, disabled-when-unconfigured 404, `noindex`/`no-store`, escaped logs and no names/tokens/addresses. A self-hosted `/operator.css` styles the scriptless sign-in and status page. Health includes version, uptime, database, connected players, Local/Private/Public tables, reconnect average, takeovers/takebacks, abandoned matches and recent UTC warnings/errors.

### Localization, SEO and offline

- Player marketing targets all ten app languages from one content model. Technical docs remain intentionally English.
- Privacy/invite text ships only in reviewed languages with visible fallback; no machine-translated legal claims.
- Each origin publishes its own canonicals, reciprocal hreflang, sitemap and robots. Only public marketing/docs are indexed; app, invite and private destinations are not.
- Localized Club OG images and all screenshots are regenerated from the new UI. Invite crawlers never receive private table state.
- The service worker precaches the new shell plus Learn/Rules and never replaces server landings with the app fallback. Offline and 404 pages offer Play, Learn, Docs and Retry.
- Existing TWA URLs, assetlinks and passkey relations remain unchanged.

## 8. Technical architecture

### Boundaries

```text
Pure domain models
      ↓
Platform adapters: existing API / SSE / storage / i18n / audio / effects
      ↓
Feature controllers: Play / Tables / Daily / Progress / Me / Learn / Hand
      ↓
Feature UI + shared design-system primitives/composites
      ↓
App shell: route manifest · navigation · error boundaries · offline states
```

The design system depends on no feature. Feature controllers depend on no Svelte component. Import-direction and cycle tests enforce these boundaries.

The table is split into **connection/session**, **paced animation sequencing** and **pure view-model derivation**. Existing snapshots and SSE remain the source of truth:

```text
UI intent → feature controller → existing API/SSE → snapshot → pure view model → UI
```

Characterization tests cover the current controller before it is split. Local selection/sheet/dialog state is distinct from server state; shareable state belongs in the route manifest.

### Safe direct deal

`POST /api/tables` keeps its existing body/response schema and gains an optional `Idempotency-Key` header. The exact algorithms, constants, recovery matrix and fault tests are binding in [first-slice §5](2026-12-19-first-game-funnel-design.md#5-direct-deal-idempotency-contract):

- `BEELOT_IDEMPOTENT_TABLE_CREATION` controls the additive `/api/version` capability and defaults to false. Capability responses and client reads are `no-store`, excluded from service-worker caches and refreshed immediately before every idempotent POST. Definitive missing/false capability or unavailable Web Crypto selects legacy Setup with no header/retry; transient/non-2xx reads send no POST and preserve the intent for explicit revalidated Retry. A disabled compatibility server rejects a supplied header without creating a table.
- The client persists the secret and exact request-body text in additive session-only storage and sends them through `api.createTableRaw`. The server preserves current body-size middleware, Content-Type and JSON error mappings, validates the 43-character key and fingerprints the exact bytes. Raw secrets, bodies and player tokens are never logged or sent to telemetry.
- The intent stores key/request hashes, prepared table/invite references, `actor_code`, nullable `account_id`, status, lease, durability/revocation markers and timestamps—never plaintext key/body/token. The recovery window is 24h, creation lease 30s, server write timeout 10s inside the client’s existing 12s timeout, and tombstone/stale-`creating` retention 48h.
- A new registry-wide `TableRegistry::creation` mutex covers header-less and idempotent private creation plus restore insertion. Invite codes use insert-if-absent under that lock and a non-null unique intent index; complete codes never change. The design retains the current one-process-per-database deployment assumption.
- Origin and derived token are written together in one atomic `Change`/database transaction. `Writer::try_change` returns a real database result receipt and new `Writer::flush_shard(table)` supplies the per-shard barrier; queue refusal, write/receipt/flush failure or timeout leaves the intent `creating`. A crash after commit/before `complete` is verified and marked without rewriting. Missing/mismatched token rows get `410`, never partial-token repair.
- Replay uses the live registry or additive get-by-id restore-on-demand only inside the table’s existing idle/retention lifetime. Missing/expired tables become tombstones with `410`; a legitimate seat move is accepted when the derived hash belongs to any current actor at that table.
- Every deliberate server revocation writes `access_revoked` directly before access removal, with validate → marker → apply/compensation ordering for Leave and an awaited `Task::run` async exit rather than database work in synchronous `Drop`. Client-only Forget adds no API call. Account erasure marks intents by `account_id` or `table_id`/account link before unlinking, including null-table `creating` rows. Intent-bearing removal and purge use confirmed reliable transactions; failures remain visible/retryable and cannot restore access.
- Automatic retry is accepted for 24h only while the table lives and access remains valid; otherwise `410` requires an explicit new game. Every POST attempt consumes existing rate budgets, idempotent responses alone are `no-store`, and header-less clients retain current behavior. Rollback uses the post-`0021` capability-disabled server+static compatibility build in §9, not a migration-incompatible older binary.

### Error handling

Each hub and the table have an error boundary. Typed network, validation, rate-limit, conflict, expired-invite and connection errors render inline with Retry where safe. Inputs, setup choices and server state survive. Active-seat replacement, leaver waits and idempotency conflicts are explicit; no error produces a blank screen or silent data loss.

## 9. Delivery phases

| Phase | Deliverable | Exit evidence |
| --- | --- | --- |
| 0 · Foundation | Classified route manifest, legacy-route compatibility release, coverage matrix, tokens/primitives, characterization tests and baseline | Existing suites pass; baseline recorded; rollback target contains legacy aliases |
| 1 · First game | Home, direct deal, library and two-step setup | First-visit/returning/legacy-storage tests plus capability-cache, migrated-rollback, atomic-write, revocation and table-lifetime recovery tests |
| 2 · Table core | Unified lobby, auction and play | Unchanged contracts; every variant/device |
| 3 · Match loop | Results, review, match end, replay, handoff and reconnect | Complete match/recovery journeys |
| 4 · Social and learning | Tables, Daily and Learn | Invite, quick-match, leaver-wait, Daily and offline journeys |
| 5 · Progress and Me | Stats, rankings, account, settings and privacy | Storage, unlock, guest, export/delete tests |
| 6 · Three looks/assets | Club, Hive, Café; PWA/Android/OG | Seven keys, ten languages, RTL and contrast matrix |
| 7 · Public acquisition | Both marketing surfaces, landings, invites, `/play/now` and SEO | Deployment, metadata, link/privacy checks and public-route refresh/no-duplicate tests |
| 8 · Docs/operators | Generated docs navigation/search and admin status | All 25 pages, no-JS reading, admin security tests |

Every slice includes its translations, tests, screenshots and documentation. The compatibility release with legacy aliases remains immediately deployable; a route-less older artifact is not a valid rollback target for newly shared links. The additive backend release applies migration `0021`, documents `BEELOT_IDEMPOTENT_TABLE_CREATION` in `pages/docs/configuration.html` and ships it as `false` with the legacy static UI; from that point, this **post-`0021` server+static build is the mandatory rollback target**, and a pre-`0021` binary is not migration-compatible. Rollback redeploys that build with capability disabled and its intent-aging job retained. Fresh `no-store` capability reads stop cached clients from automatic POSTs (definitive refusal opens Setup; transient reads preserve intent for explicit revalidated Retry), and any header that arrives is rejected without creation. Active tables/saves remain valid; intent rows are inert but continue aging under the 24h/48h rules. Phases 1–5 retain Club Honey for `comic` and Legacy Night for the other six keys. A slice does not ship if its coverage checklist regresses. Later slices receive their own implementation plans; this program document is not a substitute for them.

## 10. Measurement and privacy

- **Product north star:** more eligible public-landing visits end in a first card, without sign-up. The intended ratio is first-card starts divided by eligible **server-rendered landing** views for the same bounded, named source. An eligible view would be a successful HTML `GET /{code}` with an HTML Accept header, excluding identified crawlers and prefetch requests.
- **Current sources and their limits:** existing `http.server.request.duration` counts can be read by matched route/method/status, including successful `POST /api/tables` creations and a future `/play/now` route. `beelot.matches.started` counts matches **dealt**, not first cards. Current metrics have no eligible-landing denominator and no first-card numerator, and request counts alone cannot exclude every crawler/prefetch. Do not relabel them as those measures; until approved counters exist, report north-star conversion as **unavailable**.
- **Privacy-approved future measurement:** eligible-landing and first-card counters, and any source label they require, ship disabled by default and only after a separate documented privacy review. Sources use a fixed allowlist such as `landing-en` or `pages`, never arbitrary query cardinality. With approval, `/play/now?source=…` can carry that non-personal label as memory-only table metadata until the first card or table removal; the metadata is never saved, exported or joined to a visitor identifier. Logs may contain only the bounded allowlisted label, never arbitrary query values or identifiers. Aggregate landing/deal/creation/first-card counters per named source produce aggregate ratios, not reconstructed user paths. Unknown values collapse to a bounded `other` label. The Phase 7 plan must name `app.rs::request_span` as the only tracing change site: it currently drops the entire query string for token safety, so any source field requires a structural allowlist parser for `/play/now`, never raw query logging.
- **GitHub Pages:** its static host supplies no privacy-approved view denominator. Even if approved deal/first-card counts are reported separately, mark its conversion **not measured** rather than adding a vendor, pixel or fingerprint.
- **Secondary loops and guardrails:** invite accepted, resume used, Daily started and rematch started; setup abandonment, time to first card, errors/reconnects, bundle size, Lighthouse and accessibility. Use existing operational data only for its actual meaning and task-based usability for journeys; mark an unavailable source unavailable rather than adding tracking.
- **Success:** evaluate improvement only after a privacy-approved baseline exists, with no guardrail regression. Reports include absolute counts, rates and uncertainty; no unsupported numeric target is invented.

Any product counter is aggregate, operator-controlled and disabled by default. It uses no client identifier, fingerprint, new cookie, card content or third party and never reconstructs an individual’s cross-session journey. Raw direct-deal secrets, exact bodies and player tokens are excluded. The current “no analytics” promise and its ten-language landing copy remain unless a separate privacy review explicitly approves and documents a change. Existing operator-gated OpenTelemetry/browser traces are a separate existing capability, retain their current controls and do not silently become product analytics.

## 11. Verification

The existing gates remain mandatory:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
cd crates/beelot-server/web
npm ci && npm run check && npm run lint && npm test && npm run build
```

Additional acceptance matrices:

| Area | Required proof |
| --- | --- |
| Routes/storage | Every old alias, classified server/SPA route, HTML/API/asset 404, legacy setup/crew/`beelot.bot-game` reads, old-UI write rollback, theme key/unlock/music mapping and documented additive setup-memory/Recent/Favorites/local-intent keys |
| First game | First visit to first card, Recent-driven cross-mode setup, exact-body/Content-Type/size refresh/retry, uncached capability skew and Web-Crypto fallback, concurrent/restart/restore-on-demand recovery, atomic origin+token receipt/per-shard flush failure, invite-code locking, async-exit/Leave-compensation and direct revocation/account-erasure blocking, seat moves, restore capacity/code collisions, reliable removal/purge failure, 24h/48h/30s/10s fake-clock boundaries, post-`0021` rollback startup, no duplicates/plaintext tokens, blocked/expired storage handling and active-seat protection |
| Table | Every variant/auction, unchanged snapshots, hints/undo/declarations, handoff privacy, takeback, reconnect/missed moves and leaver wait |
| Devices/localization | Existing 20 device/engine projects, 320px through desktop, landscape, ten languages, Arabic RTL, large text and long names/numbers |
| Visual system | All seven keys across the three target families plus interim Legacy Night, atomic name/dictionary changes, contrast/focus/forced colors, live reduced motion and conditional Café font |
| Public/operator | Both deployment pipelines, all 25 docs, metadata/hreflang/sitemaps, invite injection, admin authentication/no-store/escaping |
| Privacy/performance | CSP, no third-party requests, no undocumented cookie/key, existing gzip budgets, Lighthouse and service-worker/offline routes |
| Visual regression | Deliberately re-approved Playwright baselines per slice; regenerated marketing screenshots and OG assets |

## 12. Risks and controls

| Risk | Control |
| --- | --- |
| Program scope causes a big-bang rewrite | Nine vertical slices, per-slice coverage checklists, plans and a compatibility release with legacy aliases |
| Direct deal duplicates a table, resurrects revoked access or exposes a token | Uncached capability negotiation, persistent atomic intent lease, exact-body fingerprint, deterministic token derivation, atomic origin+token write with result receipt/per-shard barrier, registry-wide invite locking, direct revocation/account-erasure markers, restore-on-demand lifetime checks and 24h/48h fault tests; no plaintext token at rest |
| Setup/schema change strands players | Legacy setup and `beelot.bot-game` reads remain valid; additive setup-memory keys survive old-UI writes, and legacy last-setup writes remain rollback-readable |
| Rollback strands a new link, fails on a newer migration or retries against an old server | Each canonical route gets a legacy redirect/alias before exposure. After `0021`, rollback uses the post-migration capability-disabled server+static build with aging retained; `no-store` capability revalidation and header rejection fail closed |
| Table refactor changes rules or reconnects | Frozen API/SSE/snapshots and characterization tests before controller separation |
| Three looks reduce contrast or performance | Token-pair tests, conditional font loading, budgets and device matrices |
| Two public pipelines drift | Shared structured content plus parity/deployment tests |
| Unreviewed translations create legal/product harm | Reviewed-language fallback and native review workflow |
| New measurement violates trust or misreports conversion | Current metric limits are stated and unavailable baselines stay unavailable; any new counter/source label is disabled by default, aggregate/bounded and separately privacy-approved, with no identifiers/third parties |

## 13. Scope decomposition and governance

This is a **program specification**, not a single implementation plan. The first independently plannable slice is [foundation and first-game funnel](2026-12-19-first-game-funnel-design.md). Each later phase requires its own focused implementation plan and, where the repository’s user-story process applies, its own GitHub issue and spec/plan linkage.

The approved [HTML gallery](2026-12-19-complete-experience-remake-mockups.html) is the visual reference for all screens. It is a design artifact, not production frontend code; `crates/beelot-server/static/` remains generated and untouched.
