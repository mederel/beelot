# Design: Arabic UI with right-to-left layout (US-224)

Issue: [#517](https://github.com/mederel/beelot/issues/517). The terms at the table come from
`2026-11-26-moroccan-belote-design.md` ("Terms at the table"), sourced from Moroccan players there (S1).

## Intent

An Arabic-speaking player (Lebanon, Morocco and the Middle East, where Coinche/Belote is widely played) gets the whole app
in Arabic, laid out right to left, so that they can play Contrée in their own language.

**Goals.** A new `ar` language with a complete `ar.ts` (dictionary and server messages, plurals included); `dir="rtl"`
follows the language; the menus, sheets, score bar and banners mirror while the card table keeps its seat positions; fonts
cover Arabic and are served by Beelot itself; the layout checks run the key screens and the extremes in `ar` at the devices
of the matrix.

**Non-goals.** Other RTL languages (Hebrew, Persian) — the direction logic is per language, so adding one later is one
entry. The Moroccan rules (US-225). Translating the static `index.html` meta description or the manifest (they stay as they
are today for every language; the page sets `lang` and the title from its script, as it already does).

**Anti-goals.** No change to how any variant plays, scores or looks in the other languages: their dictionaries, goldens,
fixtures and screenshots stay as they are. The card table is not mirrored: seats, the trick, the hand and the dealt-card
flights keep their physical positions in every language.

## Decisions

### 1. One language, `ar`, in Modern Standard Arabic

The audience spans Lebanon and Morocco, so the UI language is Modern Standard Arabic, understood everywhere; the game
words that players already use in Arabic stay as they are, from the sourced table: belote **بلوت**, rebelote **ريبلوت**,
capot **كابو**, trump **الأتو** (atou), a trick **أكلة** (plural **أكلات**), take **يأخذ**, pass **تجوز**, the taker **الآخذ**.
The issue's task 3 (review by a native speaker) can still adjust any word; the dictionary is one file, so a correction is
one line. The alternative — Moroccan Darija only — was rejected: a Lebanese player would not read it.

### 2. Numbers follow the player's region (product owner's choice)

The digit set is chosen per region, from the player's browser locale (`navigator.language`): an `ar-MA`, `ar-DZ` or
`ar-TN` browser (the Maghreb) gets Western digits 0–9; a Mashreq browser (`ar-LB`, `ar-EG`, `ar-SA`, …) gets Arabic-Indic
digits ٠–٩; a browser with no Arabic region gets the CLDR default of `ar` (Western digits in current CLDR). One
`numberLocale()` in `i18n.svelte.ts` decides the tag; `formatNumber`, the numeric arguments of `t()` and the `h.num`
message helper all go through it, so scores, ratings, timers and counts are consistent. Card faces keep their printed
ranks ("10" is drawn on the card, not a formatted number).

### 3. Direction: `dir` on `<html>` follows the language

`i18n.svelte.ts` sets `document.documentElement.dir` to `"rtl"` for `ar` and `"ltr"` for every other language, at startup
(next to the existing `lang`) and in `setLanguage`, so the page never reloads. A `isRTL(lang)` helper is the single place
that knows which languages are RTL (today: only `ar`).

### 4. Logical CSS properties; the table keeps its seats

The sweep converts every physical `left`/`right`/`margin-left`/… in the shell, pages, sheets, banners, score bar and
table chrome to logical properties (`inset-inline-start`, `margin-inline-end`, `padding-inline`, `text-align: start`,
`border-inline-start`, …), so those parts mirror automatically under `dir="rtl"`. The felt itself — `TableView`, `Seat`,
`Trick`, `Hand`, the deal flights (`fx/flight.ts`, `.deal-packet`) — keeps its physical `left`/`top` positioning: the card
table is not mirrored, as the issue requires.

Directional icons flip under RTL with one rule in `app.css`:
`[dir="rtl"] .lucide-arrow-right, [dir="rtl"] .lucide-arrow-left, [dir="rtl"] .lucide-chevron-left, [dir="rtl"] .lucide-chevron-right, … { scale: -1 1; }`
("next" points left in Arabic). No component change is needed; `Hand.svelte`'s arrow-key navigation keeps ArrowRight =
next card, which is the visual order in RTL too.

### 5. Fonts: Noto Sans Arabic, served by the site

`@fontsource-variable/noto-sans-arabic` (SIL OFL, same pattern as the Armenian and Greek fonts of US-216/217): one variable
`woff2` with an Arabic `unicode-range` (U+0600–06FF, U+0750–077F, U+08A0–08FF, U+FB50–FDFF, U+FE70–FEFF, the
Arabic-Indic digits U+0660–0669, U+061C, U+06D4), so no other page downloads it. The family is added to `--font-sans` and
`--font-display` after Geist and Bricolage, which have no Arabic glyphs. The files are bundled by Vite into `static/`,
so the CSP (`font-src 'self'`, no external origin) is satisfied. `tests/i18n/arabic.test.ts` asserts, like the Greek test,
that every character of `ar.ts` is inside a declared `@font-face` range.

### 6. The words at the table

| English/French | Arabic | Note |
| --- | --- | --- |
| hearts, diamonds, spades, clubs | قلب، ماسة، بستوني، برسيم | the usual Arabic card suits |
| ace, king, queen, jack | آس، ملك، سيدة، جاك | جاك is the loan word Arabic decks use for the J; the Moroccan *الولد* of the sourced table is the alternative to confirm with players |
| trump / all trumps / no trumps | الأتو / الكل أتو / بدون أتو | الأتو from the sourced table |
| belote, rebelote, capot | بلوت، ريبلوت، كابو | sourced |
| a trick | أكلة (pl. أكلات) | sourced |

The card faces keep the Latin initials printed on the decks used in the region (A, K, Q, J), as the Armenian and Greek
UIs already do: `rankLabels` are `A/K/Q/J`. In card names the rank comes first with the suit in the definite form:
«آس القلب», «ملك الماسة» — the same shape as the Greek «Ρήγας κούπα». Rank words in names:
`{ A: "آس", K: "ملك", Q: "سيدة", J: "جاك" }`.

### 7. Plurals through `t()` and the message functions

Count texts select their Arabic form with `Intl.PluralRules("ar")` (six categories: zero, one, two, few, many, other).
Example, the `cards-count` message: one → «بطاقة», two → «بطاقتان», few (3–10) → «بطاقات», many (11–99) → «بطاقة»,
zero/other → «بطاقات». The number itself is formatted by `h.num` (decision 2).

### 8. Tests

- `tests/i18n/arabic.test.ts` (model: `greek.test.ts`): `ar` is offered; key texts, suit and card names, the codes of the
  catalogue; its keys are a subset of the French keys (a typo cannot hide); every character is covered by a declared
  `@font-face` range; `dir` is `rtl` for `ar` and `ltr` otherwise; numbers format per region.
- `tests/i18n/coverage.test.ts` and `tests/i18n/message-codes.test.ts` include `ar`, so the suite fails when a text is
  missing.
- e2e: `e2e/extremes.spec.ts` adds `"ar"` to its language list, so every worst case runs in Arabic at every device of
  `e2e/devices.ts`. `e2e/key-screens.spec.ts` gets an "in Arabic" describe that opens the key screens (home, setup sheet,
  the Classic and Contrée auctions, mid-trick, the round result and its review, the match end, the lobby, the crew, the
  statistics, the leaderboard, the Me tab, the privacy policy, the tutorial, the rules sheet) and runs the four layout
  invariants on each, with language-neutral selectors (`.auction`, `.hand`, `section.result`, `section.lobby`, …), plus
  an assertion that `<html dir="rtl" lang="ar">`.

## Out of scope

Other RTL languages; the Moroccan rules (US-225); translating the server's error pages beyond the message catalogue; the
static meta description of `index.html`.

## Open questions

1. Each game term should be confirmed with a native-speaking player before release (issue task 3); the sourced Darija
   words of the Moroccan spec are the starting point, MSA everywhere else.
2. Whether the Mashreq should default to Arabic-Indic digits when the browser gives no region (current CLDR default for
   `ar` is Western) — revisit if players ask.
