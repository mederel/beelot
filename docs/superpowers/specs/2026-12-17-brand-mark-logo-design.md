# The brand mark next to the name (US-267, #680)

## Intent
The wordmark shows the same bee as the favicon and the README: the honey hexagon. The owner reported it missing from the
top-left corner.

## Cause
Since the redesign (US-198, #215) `Logo.svelte` has drawn the animated `Bee` next to "beelot", not the brand mark.

## Design
- `Logo.svelte` shows `<img src="/favicon.svg" alt="">` at the size the bee had. The word already names it.
- The favicon variant, without the README's night tile: the rail and the header are already dark.
- An `<img>` rather than inline SVG: the file's fixed gradient ids cannot collide, and hidden copies cannot blank visible
  ones (#251).
- `Logo` serves the desktop rail and the phone home header, so both change.

## Out of scope
The animated bee of the home hero, the lobby and the match end; a new logo.

## Approaches
1. The favicon file in an `<img>` (chosen): one source of truth.
2. Inline the mark in a component: a second copy to keep in step, and id handling.
