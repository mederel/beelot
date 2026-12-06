# Design: read the game in a large-text mode (US-236)

Issue: [#562](https://github.com/mederel/beelot/issues/562). Source: `docs/improvement-ideas.md`.

## Problem

An older player or one with low vision can only enlarge the page with the browser's zoom, which also shrinks the room the
table has, or with the system's font size, which not every browser passes on. Beelot has no text size of its own.

## Decision

Settings gets a **Text size** choice: *Normal*, *Large* (125%) and *Extra large* (150%). It scales the whole interface by
scaling the root font size, because every length of the page is in `rem` (US-204 relies on it). It multiplies the
browser's own font size instead of replacing it, so the default, *Normal*, is exactly the system's text size, and a person
who raised the system's size keeps it.

- `models/prefs.ts`: `TEXT_SIZES = { normal: 1, large: 1.25, "extra-large": 1.5 }`, `resolveTextSize(stored)` (an unknown or
  missing value is `normal`).
- `storage.ts`: key `beelot.text-size`.
- `settings.svelte.ts`: `settings.textSize`, `setTextSize()`, and `applySettings()` sets `data-text-size` on `<html>`.
- `app.css`: `html[data-text-size="large"] { font-size: 125% }` and `"extra-large"` 150%. A percentage of the root keeps the browser's
  setting as the base. No inline style (the content security policy forbids it).
- `Settings.svelte`: a `Segmented` control `Text size` beside the pace, with a hint. Three new texts (*Text size*, *Large*,
  *Extra large*) in every language; *Normal* exists.
- `index.html` is not touched: the attribute is set when the app starts, like `data-theme`.

## Table cap and larger-text fixes

At a table (`data-view="table"` on `<html>`, set by `App.svelte`) *Extra large* stops at 125%: the cards, the trick and the
reactions share a screen that does not scroll. Three layout fixes make 125% fit everywhere: the reaction tray takes two
columns above Normal; the table header keeps the room for the account button at every width above a phone's (media
queries count in the browser's rem, not the root size); and on a short landscape screen the cards divide their rem sizes by
`--text-scale`, because the screen is not higher.

## Not scaled

Lengths in `px` (hairlines, borders, the 44 px touch target minimum) stay. Cards and the table scale through their `rem`
sizes; a screen that cannot hold them is a layout bug of this story, fixed here, not hidden.

## Tests

- Unit (`tests/models/text-size.test.ts`): resolution of stored values, multipliers increase, default is normal.
- Store/page: choosing a size sets `data-text-size`, stores it, and a reload keeps it.
- Layout (`e2e/extremes.spec.ts`, "larger text"): the key screens at *Extra large* on a phone and a laptop have no scroll,
  clipping or overlap; the same screens at each size in `e2e/accessibility.spec.ts` (axe) so the "layout and accessibility
  checks run at each size".

## Out of scope

A high-contrast theme.
