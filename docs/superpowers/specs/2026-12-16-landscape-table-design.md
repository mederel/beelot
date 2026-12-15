# A table made for a phone on its side (US-263)

Issue #666 (it began as the bug "part of the table is hidden, so the played card is hard to see"). As a player
holding my phone sideways, I want a table drawn for that shape, so that I always see every card played, my own hand
and the scores, without anything covering anything.

## Why

There is no landscape design today: the portrait table is squeezed by a few `max-height: 640px` rules. At 667×375 the
felt is 93 px high, while the top seat alone is 103 px and the cross of played cards 141 px, so the top card rises above
the felt and the status line covers it. Measured at 667×375: header 60, status row 32, felt 93, my seat row 51, hand 97
(8 px margins), 375 in all.

## Goals

- When the phone is turned to landscape, a dedicated table layout switches on by itself; turned back, the portrait
  layout returns. Nothing is reloaded and nothing is lost: the game, the hand, an open sheet and the focus stay.
- At 667×375 and 844×390 the four played cards, the player's hand, both scores, the status and every seat are fully
  visible and none covers another.
- One condition decides it, `(orientation: landscape) and (max-height: 640px)`, written the same everywhere. The three
  existing landscape rules (`TableView`, `PredictionPanel`, `DifferenzlerResult`) are folded into it. A tablet (1024×768)
  and a desktop window taller than 640 px keep today's layout.
- The layout works with 2, 3 and 4 seats, with Large and Extra large text (`--text-scale`), and with the notch on the
  left or the right (safe-area insets).
- The portrait layout and its tests do not change.

## Non-goals

A new look for the auction, the lobby or the round result (they fit the new frame, nothing more); landscape on the home
and other pages; a JavaScript orientation switch; locking the orientation (US-207 requires that it never be locked).

## Approaches

1. **More `max-height` tweaks on the portrait layout.** Rejected: that is what failed; the felt has no room left to share.
2. **A second component tree chosen by `matchMedia` in script.** Rejected: duplicates the table, remounts on rotation
   (loses focus and animations), and needs script for what CSS does.
3. **One markup, a landscape layout in CSS (chosen).** The grid, sizes and positions change under the single media
   condition; the rotation is followed by the browser at once and the state is untouched.

## Design

Option A (the hand stays a fan along the bottom, over the felt's lower edge), laid out at 667×375:

```
┌ ☰ ── Us 120 ── to 2000 ── Them 80 ── status ── 💡 ┐  slim bar, 44 px: scores, status and menu in one row
│  Camille        [ Luc ]            Manon        │  seats compact: avatar and name, 36 px
│            ┌ the four played cards ┐             │  felt: from 52 px down to the bottom edge
│  [Ana·You]  │  not covered by      │             │  my seat chip sits at the bottom left,
│    ╲ ╲ ╲  hand fan tucked over the felt's edge ╱ ╱  beside the fan, not above it
└──────────────────────────────────────────────────┘
```

- **Bar:** the header and the status row become one 44 px row (the status text is shown in the bar's middle; the undo and
  watchers buttons beside it). The account button keeps its fixed corner (US-200).
- **Felt:** takes the rest of the height, 8 px margins. The hand does not take layout height: it is laid over the lower
  edge of the felt, and the felt's usable area ends where the fan's cards begin, so the hand cannot cover the trick.
- **Seats:** side seats centred vertically on their edges; the top seat shrinks to avatar and name on one line; "me"
  becomes a chip to the left of the fan. Card counts, calls and badges stay, in the smaller form.
- **Trick:** the cross is centred in the usable area (felt minus top seat and fan) and its card width is computed from the
  height left, so it never reaches the seats or the fan; the points badge and the "who" labels stay inside the felt.
- **Panels** (auction, coach, result, prediction, review, slate) use the free middle of the felt or the sheet they already
  are; their `--auction-reserve` becomes the landscape budget.
- The sizes of the cards in `--hand-cw` and `--trick-cw` are set in one place for landscape.
- No inline style; no new text (nothing is added that needs `t()`).

## Tests

- Layout: every landscape entry of `e2e/devices.ts` (667, 844, 915, WebKit 667 and 844) runs the four layout checks and
  `expectPlayedCardsVisible` (mid-trick, Klaberjass, the Differenzler of three) at each text size of `e2e/extremes.spec.ts`.
- The "KNOWN FAULT" skip of the played-card check on short landscape screens (left by the fix of #666) is removed.
- Rotation: `e2e/phone-browser.spec.ts` (portrait to landscape and back, in the middle of a trick) still passes, and
  also keeps the focus and an open sheet.
- A component test (vitest) reads the sources and fails if a landscape rule uses another condition than the one above.
- Accessibility (US-207) on phone-landscape-844; the screenshots of `screens-phone-landscape-844` are re-approved (only
  the pinned container can regenerate them).

## Left to the builder

The exact sizes inside each band (the bar's 44 px and the seats' 36 px are the target, to adjust against the checks), and
how each panel uses the free middle of the felt.
