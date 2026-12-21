# Design: foundation and the first-game funnel

**Status:** first-slice specification within [Beelot’s complete experience remake](2026-12-19-complete-experience-remake-design.md), for US-268 (issue #707). Amended on 2026-12-20 with the accepted proposals of the [design review](2026-12-20-remake-design-review.md): idempotent creation moved to a [deferred specification](2026-12-20-idempotent-table-creation-design.md); the first-visit game follows the interface language; Club ships in Day and Night with a light/dark setting, which delivers US-255 (#583) for the default theme; and the visual system uses one material per action role. No production implementation has started.

**Visual reference:** [mockup gallery](2026-12-19-complete-experience-remake-mockups.html), sections “The first-game funnel” and “One design system, three looks”, refined by the [visual polish gallery](2026-12-20-remake-visual-polish-mockups.html), whose materials, Home, library, setup, deal moment and Day/Night sections are binding for this slice where they differ.

## 1. Outcome and scope

Prove the remake’s primary journey without changing the game engine:

```text
First visit:  / → Deal now (the interface language’s game) → table creation → auction → first legal card
Returning:    / → Resume or Deal now with the last successful variant + mode
Custom:       / → Choose game → library → setup → create → table/lobby
Failure:      pending creation → inline Retry on the felt → a new creation; one request in flight per tap
```

This slice includes the minimal Phase 23.0 foundations it consumes and all of Phase 23.1:

- A classified route manifest shared by Rust, TypeScript and tests, plus HTML/API/asset-specific 404 behavior.
- A **compatibility release** containing `/games → /play/bot`; it is the rollback target for the UI release (§9). A route-less older artifact is never a rollback target.
- Initial semantic design tokens, the action materials of §3.6 and the primitives used by these screens.
- Club Honey in **Day and Night**, with a System/Day/Night setting (§3.6), which delivers US-255 (#583) for the default theme key.
- New Play Home with first-visit, returning, resume, offline and error states.
- Direct-deal controller with additive per-variant memory, one in-flight creation per tap and an inline Retry; the first-visit game follows the interface language.
- Searchable game library and two-step setup for every existing variant and mode.
- Local Recent and Favorites, which are explicit elements of the approved mockups.
- A minimal confirmation in the existing Public quick-match screen before it leaves/forgets an active private seat. This changes only the confirmation UI, not table-action rules.
- Baseline and acceptance measurements for the first-game funnel.

### Out of scope for this slice

- Changes to game rules, bots, snapshots, SSE, scoring, account features, existing table-action semantics or resume-record write sites.
- **Idempotent table creation** (the `Idempotency-Key` header, migration `0021`, intent records, the capability flag and the post-`0021` rollback artifact). It moved unchanged to the [deferred specification](2026-12-20-idempotent-table-creation-design.md), story US-269 (#710). This slice creates tables through the existing header-less `POST /api/tables`.
- The external `/play/now` public landing route. Phase 23.7 adds it, with its own compatibility alias, using this slice’s proven controller.
- The full Tables, Daily, Progress, Me and Learn redesigns, the unified table renderer (including single-tap play with an optional confirmation, the auction sheet that never covers the hand, the tagged legal card and the stamped round result: program §5.3), Hive/Café rollout and their Day/Night schemes, public marketing and docs generation.
- Clubs/tournaments UI, new analytics, accounts or backend synchronization of local preferences.
- A permanent old/new dual frontend.

## 2. Routes, compatibility and boundaries

### 2.1 Classified route manifest

Create `crates/beelot-server/web/src/lib/models/route-manifest.json` as the language-neutral source for fixed paths, parameterized prefixes, view ID, tab, phase, setup mode, legacy aliases and serving class. Serving classes are:

| Class | Meaning | Examples |
| --- | --- | --- |
| `spa` | Generic `index.html` route plus a client view | `/`, `/games`, `/friends/add/{code}`, `/hand/{token}`, existing table paths |
| `invite` | Existing server OG/head injection followed by the client join view | `/join/{code}`; never added to the generic SPA path set or allowed to shadow `invite.rs` |
| `redirect` | Server compatibility redirect to an existing route; never registered as a generic SPA view | Phase 23.0 `/games → /play/bot`; rollback-only Phase 23.7 `/play/now → /play/bot` |
| `server-only` | Server-rendered route excluded from generic SPA registration | Localized landings, `/admin/status`, assetlinks; these enter the manifest only with their own later slice |

Rust router registration, `etags::compute` and table-preload classification consume the manifest. Table preload is explicit metadata, not the current `/bidding/`, `/game/` or `/table/` substring test. TypeScript builds `routeFor`/`isKnownRoute` from the same entries, and Rust/Vitest tests compare all consumers. Existing parameterized paths remain byte-identical.

Manifest tests enumerate client-only entries such as `/index.html` separately from Rust server paths; `/join/{code}` remains only the existing invite handler plus client view, never a duplicate generic SPA registration. Redirect-class paths are network-only in the service worker and are never precached, so an offline shell cannot bypass a compatibility redirect. The Phase 23.7 compatibility artifact carries `/play/now → /play/bot` as its rollback redirect; this is distinct from existing landing CTAs that remain Setup aliases until their Phase 23.7 migration.

This slice adds `/games` and preserves every current alias with its mode preset. `/tables`, `/daily` and `/play/now` are not dead reserved routes; their own slices add them.

### 2.2 HTML, API and asset 404s

- An unknown **HTML document navigation** outside `/api/` and static asset paths serves the SPA shell with HTTP 404 and renders the localized branded 404 (Play, Learn, Docs, Retry).
- `/api/{*rest}` and missing JS/CSS/image/font/assets keep their current 404 responses; they never receive the SPA shell.
- In-SPA unknown paths no longer fall through to Home. Manifest tests cover a fresh server request as well as client navigation, because the current server JSON 404 and client-side Home fallback are different behaviors.

### 2.3 Compatibility release and interim navigation

Phase 23.0 first ships `/games` as a server redirect to `/play/bot` in a compatibility artifact that contains the current legacy UI. Phase 23.1 later replaces that redirect with the new library. Rolling back restores the redirect, so a newly shared `/games` link never lands on a route-less JSON 404. With no migration in this slice, the Phase 23.0 artifact stays a valid rollback target for the UI release. Route retirement is a separate decision. Before any public CTA uses `/play/now`, Phase 23.7 likewise ships a compatibility artifact containing `/play/now → /play/bot`; its direct-deal release replaces that redirect, and rollback restores it.

Until their dedicated slices arrive, the five navigation items use these explicit interim hrefs:

| Item | Interim href | Later canonical destination |
| --- | --- | --- |
| Play | `/` | `/` |
| Tables | `/online/private` (existing Crew) | `/tables` |
| Daily | `/leaderboard` (existing page containing the Daily board) | `/daily` |
| Progress | `/stats` | `/stats` |
| Me | `/settings` | `/settings` |

### 2.4 Feature and design-system boundaries

```text
app shell                 classified routes · five-item navigation · 404 · error boundary
      ↓
features/play             Home · GameLibrary · TableSetup · deal controller · setup model
      ↓
design-system             tokens · Button · Field · Segmented · Card · Dialog · Toast · Skeleton
      ↓
platform adapters         existing api client · storage · i18n · motion
      ↓
pure models               setup validation · variant defaults · recent/favorites · language default · color scheme
```

The design system imports no Play feature. Pure models import no Svelte or DOM API. Existing `createRequest`, variant option validation and target rules remain the single source for creation payloads. The old Setup Sheet is replaced rather than maintained as a second permanent implementation.

Initial tokens cover semantic surface/ink/accent/felt colors, the action materials of §3.6, spacing, radii, focus, shadows and motion, each set per color scheme. During Phases 23.1–23.5, `comic` maps to **Club Honey** in Day and Night (§3.6) and the other six keys map to a frozen **Legacy Night** compatibility expression: the current dark Honey Night chrome plus each key’s existing felt/ring/card-back tokens, reproduced with the new semantic tokens. Legacy Night is not a fourth target family and the old stylesheet is not retained as a second permanent implementation; Phase 23.6 retires it when the three target families arrive. Phase 23.1 atomically changes `THEME_NAMES.comic` and every required dictionary to the reviewed Club Honey label; other player-visible renames land atomically with their Phase 23.6 mapping. No theme key, unlock, music association or player selection is reset.

## 3. Screen and state requirements

### 3.1 Play Home

The first screen contains, in order:

1. Compact brand and players-online status; no floating account button.
2. Conditional Resume cards for resumable solo/online tables, with variant, score bars toward the target, phase and the existing explicit Forget behavior. When one exists, its Resume is the screen’s single primary action and Deal now steps down to a secondary action (§3.6).
3. The waiting table as the hero (bots in their seats and the hand peeking from the felt; decorative, with no extra focus stop), the usual-setup summary with Change, and the **Deal now** action, primary when nothing can be resumed.
4. **Choose game** as a secondary peer action.
5. Daily, Pass & play and Tables shortcuts as the current coloured icon tiles; recent games; an optional dismissible Learn card.
6. The five-item navigation using the interim hrefs above.

State rules:

- **First visit:** no setup or resume record → the game of the interface language (§3.1.1) with `defaultSetupFor(variant)`: Relaxed bots, announcements on, all-trumps on and that variant’s own default target and options. The summary names the game and why it was picked (for example “Klaverjas · for Dutch”) with Change one tap away. The primary action is solo Deal now.
- **Returning:** the first Recent success `{variant, mode}` selects the cross-mode variant and mode; that mode’s per-variant memory supplies the options. Solo/pass labels say Deal now; crew says Create private table and opens a lobby, with the mode visible in the summary. If Recent is empty, a legacy install has no proven cross-mode success history, so Deal now uses the normalized solo fallback and does not invent a Pass/Crew success. Blocked storage uses the same safe solo default for that page view.
- **Legacy only:** a legacy value is a last **saved/attempted** setup, not a proven success—the current UI saves before `api.createTable`. It remains usable as a fallback, but the first new successful creation establishes `lastSuccessful` semantics.
- **Resume available:** Resume is visible above the new-game card and never replaces or deletes that action.
- **Loading:** the shell and primary action render immediately; remote resume/online-count placeholders do not shift the CTA.
- **Offline/error:** readable local records remain visible; remote failure has inline Retry and never clears local state.
- **Local storage blocked:** defaults work for this page view and the interface explains that choices cannot be remembered.

#### 3.1.1 First-visit game by interface language

The landing pages already promise each language its own game (`src/routes/landing.rs`); the first deal keeps that promise. The interface language comes from the existing i18n resolution (stored choice, `?lang=` or the browser language) and no other signal: no location, no new data.

| Language | First-visit game |
| --- | --- |
| `en`, `fr` | Classic Belote |
| `de`, `it` | Schieber |
| `nl` | Klaverjas (its default Amsterdam/Rotterdam rule) |
| `hr` | Bela |
| `bg` | Bulgarian Belot |
| `hy` | Bazar Blot |
| `el` | Pilotta |
| `ar` | Classic Belote with the Moroccan rules, as the Arabic landing promises |

Each uses `defaultSetupFor` for its variant, and Arabic additionally sets the existing Classic/Moroccan option. The mapping is a pure, tested function in the variant catalog. It applies only when there is no Recent entry and no legacy setup; a returning player’s history always wins, and changing the language later does not change a remembered game.

### 3.2 Deal now behavior and write sites

- Solo and pass create a local table and enter the existing auction/table route. Crew creates a private table and enters its existing lobby route.
- Variant-specific targets and options come from `targetsOf`, `defaultTarget`, `setupBlocks` and current validation. Coiffeur/Differenzler, Bazar Blot, Pilotta, Schieber and Classic/Moroccan options are not flattened into a generic 1,000-point form.
- Creation uses the existing header-less `api.createTable(createRequest(...))`, unchanged on the server.
- The button enters its busy state immediately and cannot submit twice: one request is in flight per tap. The busy state is the deal itself (§3.6): the pressed button becomes the deck and deals packets to the seats while the request runs, and the existing deal animation takes over when the snapshot arrives. Its accessible status says Dealing; focus remains predictable. Reduced motion uses a short cross-fade and Off a cut.
- Network/5xx, timeout (the existing 12s) and `429` failures show the error and an inline **Retry** on the felt, honoring `Retry-After`. Retry is an explicit new creation; nothing is retried automatically. Validation/CSRF/conflict failure preserves every choice, shows the error and offers Choose game.
- A lost response can leave an unused table or lobby on the server, which idles out as today; this is the accepted trade-off of deferring idempotent creation.
- A successful creation updates Recent and additive setup memory, then navigates. The existing API `access()` path remains the only creation-time writer of the **session table token**. The table controller remains the sole writer of `beelot.resume`/`beelot.resume-online` when it presents a snapshot. The deal controller does not add a second resume write that could resurrect a forgotten record.
- A refresh during creation simply returns to Home with every choice remembered; it never resubmits.

### 3.3 Existing quick-match seat protection

Before the current Public submit performs its existing leave/forget calls, it checks for an active private session. If one exists, it shows a confirmation with **Keep current table** and **Leave and find a game**. Keeping it performs no API call. Leaving requires explicit confirmation and only then runs the current actions. This minimal safeguard is in scope now; the full Tables redesign arrives later.

### 3.4 Game library — step 1

- Search by localized variant name and region/family keywords; a clear label and empty state are provided.
- Filters: All 11, Recent, Favorites and player count. Every existing variant remains reachable even when storage is blocked.
- Each variant is a tile with a face: its card-back pattern (from the existing card-back tokens), localized name, region, deck and player count as dots, plus a short rules summary for assistive technology. Selection is keyboard-operable and shown by a ring and a check badge, not color alone. Region names are text; a flag never stands alone for a language.
- Recent contains at most five successfully created variant/mode pairs, most recent first, with duplicates removed. It is not updated by merely opening a screen or by a failed creation.
- Favorites is an explicit local star toggle on each variant tile (a separate control with its own label), with at most eleven unique variant IDs. It is not inferred from play counts and is not synchronized to an account.
- Continue opens step 2 with the selected variant. Back preserves query, filter and selection.

### 3.5 Table setup — step 2

- Setup is a full-screen task: the five-item navigation is hidden and the submit action sits in a sticky footer within thumb reach.
- Selected variant (with its card back) and Change action remain visible.
- Mode choices are Solo, Pass & play and Private (crew), as a segmented control. Legacy URLs preselect their existing mode.
- Bot level is a pair of radio cards (Relaxed, Challenging) and the target a row of chips, both from the variant’s own values.
- Only `setupBlocks(mode, variant)` fields appear: seats/names, owner, bots, target, announcements, all-trumps and the Klaverjas/Pilotta/Schieber/Classic/Differenzler options that actually apply.
- Advanced rules are collapsed by default but keyboard accessible, and the collapsed row shows their current values. Rules/Help opens the relevant reference and returns to the same setup state.
- There is no “Remember for …” control: memory is automatic on success (§4).
- The summary names variant and mode so per-variant/mode memory is unambiguous.
- Submit uses the existing meanings: deal cards, start pass-and-play or create private table. Pending, validation, offline and server errors are inline.

### 3.6 Visual system: action materials, Day and Night

**One material per action role.** Importance reads from what a control is made of, not only from its color, so the hierarchy survives forced colors, color blindness and a dim room. Every material is static CSS on semantic tokens, with no inline style.

| Role | Material | Rule |
| --- | --- | --- |
| Primary | **Honey brass**: lit gradient, specular top line, brass edge underneath, optional suit icon chip; a slow sheen on large buttons with Full effects only | Exactly one per screen. Press closes the edge (3px). Busy state deals three cards where the label was. |
| Secondary | **Card stock**: warm paper (Day) or raised slate (Night) with a printed edge | Press closes the edge (2px). Never honey. |
| On the felt | **Cloth**: translucent, inset into the felt | Only on table surfaces (Hint, Declare, React). |
| Link | Underlined text, 44px target | Rules, Forget and similar. |
| Destructive | Clay | Leave and similar, always with confirmation. |

Focus is a 3px ring (ink in Day, white in Night) offset 3px and is never removed; forced colors use `Highlight`. Disabled controls desaturate and state their reason in text.

**Day and Night (US-255).** Light or dark is an independent setting from the theme key: **System** (default, following `prefers-color-scheme`), **Day** or **Night**, in Me → Settings beside the theme swatches.

- Phase 23.1 gives `comic` (Club Honey) both schemes. The six other keys keep their dark Legacy Night expression until Phase 23.6 gives every family both schemes; for them the setting is shown but explains that their Day version arrives later.
- The default theme therefore no longer turns every player’s app light: with System, a dark OS keeps Club Honey dark.
- Each scheme defines its own felt tokens: the Night felt is darker and less saturated, with a dimmer rail, and card faces keep their paper white so card contrast holds.
- No flash of the wrong scheme and no inline script: with System, CSS media queries alone decide. A forced Day or Night is applied before first paint by a small same-origin `/scheme.js` loaded synchronously in `<head>` before the stylesheet, which the CSP already allows.
- A live `matchMedia("(prefers-color-scheme: dark)")` listener follows OS changes while System is selected.

## 4. Storage contracts

No existing key is renamed, removed or reinterpreted. Every additive key is declared in `storage.ts`, follows the current `^beelot\.[a-z-]+$` literal-key rule, and is added to the expected-key and EN/FR/NL privacy-policy parity tests. No `beelot.*` literal appears outside `storage.ts`.

| Key | Status | Value and compatibility |
| --- | --- | --- |
| `beelot.setup.solo`, `beelot.setup.pass`, `beelot.setup.crew` | Existing | Legacy last-saved value; new UI writes a rollback-readable value only after success |
| `beelot.bot-game` | Existing legacy | Solo fallback read only when `beelot.setup.solo` is absent, exactly as today |
| `beelot.setup-memory-solo`, `beelot.setup-memory-pass`, `beelot.setup-memory-crew` | Additive local | `lastSuccessful` and per-variant map; old-UI writes cannot erase them |
| `beelot.recent-games` | Additive local | Ordered array of at most five `{variant, mode}` pairs; first entry is the cross-mode last-success index; no timestamp, account ID or table token |
| `beelot.favorite-games` | Additive local | Ordered array of unique variant IDs, maximum eleven; explicit toggles only |
| `beelot.color-scheme` | Additive local | `system`, `light` or `dark`; absent or invalid means `system`. Read by `/scheme.js` and the settings store; `beelot.theme` is unchanged |
| `beelot.resume`, `beelot.resume-online` | Existing | Unchanged; table controller remains sole writer |
| `beelot.table-tokens`, `beelot.private-table-session`, `beelot.greeted` | Existing session | Unchanged |

Recent, Favorites, setup memory and the color scheme never leave the device and are not added to account sync or product telemetry. Blocked/corrupt local storage falls back to defaults and affects only the relevant convenience feature.

### 4.1 Additive setup-memory schema

Each additive mode key stores this TypeScript shape, where `Setup` is the existing complete interface from `setup-form.ts`. The slice imports the existing standalone `Variant` export from `$lib/api/types` and changes `Setup.variant` to use it, removing the duplicated inline union rather than creating a third copy:

```ts
interface SetupMemory {
  version: 1;
  lastSuccessful: Setup;
  byVariant: Partial<Record<Variant, Setup>>;
}
```

Reading rules:

1. `loadLastSuccessful(storage)` reads the first Recent `{variant, mode}` pair and returns `loadSetupForVariant(storage, mode, variant)`. Recent is success-only, so this is the cross-mode source that per-mode keys cannot provide alone. With no Recent entry, return `loadSetup(storage, "solo")`; do not infer a legacy Pass/Crew success.
2. A valid additive mode value is authoritative for that mode’s `lastSuccessful` and `byVariant`. `loadSetup(storage, mode)` returns `lastSuccessful`; `loadSetupForVariant(storage, mode, variant)` returns a valid `byVariant[variant]`, then a normalized legacy value for that same variant, then that variant’s valid defaults. It never substitutes a different variant’s setup.
3. Without an additive value, read `setupKey(mode)`. For solo only, if that key is absent, read `beelot.bot-game` as the current fallback.
4. A legacy solo/pass value is a last **saved/attempted** setup. Use it as the fallback last setup and as the saved setup for its own `variant`; other variants use their defaults. Do not claim it was successful.
5. Legacy crew may contain only `{ "variant": "CONTREE" }`. Apply the current crew special case—merge that variant into `DEFAULT_SETUP`—rather than rejecting it with the full solo validator. The implementation exports or shares the existing normalization helper rather than duplicating its rules.
6. Invalid, partial or corrupt values follow the existing safe-default rules. Reading never requires a write.

Writing rules after a **successful** creation:

- Update `byVariant[setup.variant]` and `lastSuccessful` in the additive mode key.
- Write the complete setup to the legacy solo/pass key, or `{variant}` to the legacy crew key, so the old reader still works.
- Update Recent in the same success path, not on submit or failure; its first entry then becomes the cross-mode last-success index.

The current UI saves on submit before creation; characterization tests pin that existing behavior before the deliberate change to save-on-success. On rollback, the old UI may write its legacy value on submit but cannot touch the additive map or Recent. A later new UI still prefers Recent plus the additive per-mode memory for Deal now, and additive `lastSuccessful` for an explicit mode, while the old UI reads its legacy value. Per-variant memory therefore survives an old-UI write in both directions.

## 5. Table creation and its failure states

This slice adds no server protocol. Deal now, Choose game and every legacy alias create tables through the existing header-less `POST /api/tables`, with its current body, response, cache behavior, rate limits, CSRF and 12s client timeout.

| Case | Required result |
| --- | --- |
| Double click/tap | One request in flight; the second tap is ignored while busy |
| Network failure, 5xx or timeout | Inline error and Retry on the felt; every choice kept; no automatic resubmission |
| `429` | Inline error; Retry enabled after `Retry-After` |
| Validation error or CSRF 403 | Choices preserved; explicit guidance and Choose game |
| Refresh while creating | Home with choices remembered; no resubmission |
| Response lost after the server created the table | Retry creates a new table; the unused one idles out under the existing rules |
| Deliberate new game | A new table |

The [deferred specification](2026-12-20-idempotent-table-creation-design.md) keeps the complete idempotency contract (capability negotiation, exact-body fingerprints, leases, tombstones, revocation and the post-`0021` rollback) for US-269 (#710).

## 6. Interaction, accessibility and localization

- Minimum 44px targets, visible focus, semantic headings, labelled search/filter/group controls and keyboard operation for every selection and toggle.
- Pending and error messages use appropriate live regions; step changes move focus to the new heading without unexpectedly stealing focus during background refreshes.
- Selected/legal states include shape, check or text in addition to color. Focus order follows visual order in LTR and RTL.
- Layouts are verified at 320px, 375×667, landscape phones and desktop; five navigation items remain readable and operable at 320px and with large text.
- Every new string uses `t()` and the message catalogue where applicable, with French and Dutch entries and parity in every dictionary required by current tests. Native-reviewed copy is required before release.
- No inline script/style, `{@html}` or third-party asset is introduced. Custom properties use the existing CSP-compliant `style:` mechanism.
- Contrast meets WCAG AA for every control material, text and felt in both Club Day and Club Night and in each Legacy Night key; the material hierarchy remains readable in forced colors.
- Club respects Full/Reduced/Off, but an active OS Reduce Motion request deliberately forces Reduced instead of the current stored-choice-wins behavior. A live `matchMedia` listener applies OS changes mid-session; when the OS request ends, the stored choice applies again. No ambient animation blocks reading or interaction.

## 7. Measurement baseline

No new analytics ships in this slice, and no conversion counter is enabled by default.

- Existing operational OpenTelemetry can provide bounded route/method/status request counts, including successful `POST /api/tables` creations and later `/play/now` requests. `beelot.matches.started` counts matches **dealt**, not first cards. These sources must not be relabelled as eligible landing views or first-card starts.
- The eligible server-landing denominator and first-card numerator do not currently exist. They remain **unavailable** until their Phase 23.7 aggregate counters pass the separate privacy review; the north-star conversion baseline is therefore reported as unavailable rather than inferred from dealt matches or all landing requests.
- Record task-based usability baselines for first-visit, returning and custom-setup participants: completion, time to first card, setup abandonment, creation errors, retries and accessibility failures.
- Include a first visit in each of the ten languages, checking that the language-picked game (§3.1.1) is the one the participant expected.
- Compare Daily as the fifth navigation tab against a Daily card on Home, with the same tasks, and record which finds today’s deal faster; the interim tab ships until that evidence decides.
- Use existing operator-approved operational data only for its actual meaning: creation errors, reconnects, bundle size and guardrails. If a source is absent, mark that measure unavailable rather than adding tracking.

GitHub Pages has no privacy-approved static-view denominator; mark its conversion **not measured** rather than adding a vendor, pixel or fingerprint. Any later aggregate counter remains operator-controlled and disabled by default, and the current no-analytics promise changes only through the separate privacy review in program §10.

## 8. Acceptance tests

### Pure models and storage

- Every variant’s defaults, targets and option blocks, including Bazar Blot, Pilotta, Schieber, Coiffeur, Differenzler and Classic/Moroccan edges.
- Legacy solo/pass reads, crew `{variant}` reads, solo `beelot.bot-game` fallback, corrupt/blocked storage and save-on-submit characterization. `Setup.variant` uses the existing `$lib/api/types` `Variant` export with no duplicated union.
- Additive `lastSuccessful`/`byVariant` reads and writes; old-UI legacy writes do not erase the map; new UI still prefers additive memory after rollback. A legacy value never substitutes for a different variant.
- Cross-mode returning: the first Recent `{variant, mode}` pair selects the mode and variant; no Recent entry uses the normalized solo fallback without claiming a legacy Pass/Crew success; blocked storage uses safe defaults.
- Recent order/deduplication/five-item cap and success-only updates; Favorites uniqueness/toggle/eleven-item cap; no network payload contains these lists.
- Literal-key naming, unique-key lists, no key literals outside `storage.ts`, and EN/FR/NL privacy-policy parity for every additive key.
- The first-visit game for each of the ten languages, Arabic’s Moroccan option, and that Recent or a legacy setup always wins over the language default.
- `beelot.color-scheme` reads, writes and invalid values; System, Day and Night resolution with and without an OS dark request.
- All seven theme keys: Phases 23.1–23.5 `comic` → Club Honey and the other six → Legacy Night; default remains `comic`; `beelot.theme`, unlocks and music associations are unchanged; `THEME_NAMES`/dictionary changes are atomic and parity-tested; no player is reset. Live OS Reduce Motion changes force/release Reduced correctly. Club Honey Day and Night both pass contrast for every material.

### Rust/API contracts

- Header-less creation retains its current body/response/schema/cache behavior; this slice adds no server endpoint, header or migration. `/scheme.js` is served with the static assets and passes the CSP tests.

### Routes and compatibility

- Manifest parity among Rust router, ETags, preload metadata, TypeScript routes and tests for every current/new alias and parameterized path, with client-only `/index.html` and invite-handler `/join/{code}` classified without duplicate registration.
- Redirect-class routes are network-only in the service worker. `/join/{code}` still uses `invite.rs` OG injection; landing/admin/assetlinks remain outside the generic path set.
- Fresh unknown HTML navigation returns the localized shell with 404; API and missing assets keep their current 404s.
- The Phase 23.0 `/games → /play/bot` compatibility artifact is a valid rollback target for the UI release (and Phase 23.7’s `/play/now → /play/bot` artifact for its own); restoring it never strands a shared link.
- Interim Tables/Daily/Progress/Me hrefs are exactly those in §2.3.

### Browser and accessibility

- First visit: one Deal now action deals the interface language’s game and reaches the existing auction and then a legal first card without opening Setup, in each of the ten languages.
- Returning: the latest Recent mode/variant/options are reused across Solo, Pass and Crew; no-Recent legacy fallback is honest; crew opens a lobby; Resume remains independent.
- Custom: search/filter/select/back, every variant, advanced options, validation and successful creation.
- Double-submit sends one request; failure shows Retry on the felt with every choice kept; refresh during creation returns to Home without resubmitting.
- One primary (honey) action per screen on Home, library, setup and the failure state; Resume is primary when present.
- System/Day/Night: no flash of the wrong scheme on a cold load with each setting, live OS changes under System, and the layout checks for every key screen in both Club schemes.
- Creation writes only the session token; snapshot presentation remains the sole resume-record writer, and Forget is not resurrected by the deal controller.
- Existing quick match shows Keep current table / Leave and find a game before any leave/forget call.
- Keyboard, focus, live regions, axe, 320px/375×667/landscape/desktop, large text, ten languages and Arabic RTL; dynamic OS Reduce Motion, both Club schemes and all interim theme expressions are included.
- Existing Playwright device/engine matrix, layout/overflow/overlap checks, screenshot baselines for first visit/returning/library/setup/error, gzip budgets and Lighthouse.
- Storage/privacy-policy parity, no undocumented key/cookie, no third-party request and no new product counter enabled by default.

## 9. Release and rollback

1. **Phase 23.0 compatibility release:** ship the classified manifest work and `/games → /play/bot` with the current legacy UI.
2. **UI release:** ship the new static UI, Club Day/Night and the scheme setting only after every acceptance test and reviewed translation is ready. The server changes only by the route manifest and the 404 behavior of §2.2; no migration and no configuration flag are added.
3. **Rollback:** redeploy the Phase 23.0 server and static artifact together. Active tables and saves remain valid, the new additive storage keys are ignored by the legacy UI, and the legacy setup keys it reads were kept rollback-readable (§4.1).
4. **Phase 23.7:** expose `/play/now` only with its own compatibility artifact containing `/play/now → /play/bot`. If the deferred idempotent creation is adopted before then, its own story brings back the post-migration rollback rule of the [deferred specification](2026-12-20-idempotent-table-creation-design.md).
