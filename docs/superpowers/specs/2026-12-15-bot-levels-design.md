# Home: explain the two bot levels (US-249)

Issue #577. As a player, I want to know what each bot level does, so that I choose the level that suits me.

## Goals

- The home hero says in one line what each level does, matching the bots: Relaxed is the rule-based bot ("Play by the
  rules of thumb"); Challenging samples the cards it cannot see and plays deals out ("Think ahead before every card").
- The setup sheet shows the same lines where the level is chosen (it already did, from a list of its own).
- Every UI language; a component test checks the setup shows a description per level.

## Non-goals

New levels, or changes to how the bots play. No new text: the four strings already exist in every dictionary.

## Approaches

1. **Duplicate the strings in Home.** Two lists to keep equal.
2. **One shared list `BOT_LEVELS` (chosen).** The sheet and the hero read the same titles and descriptions.

## Design

`lib/models/bot-levels.ts` holds the levels (value, title, text, faces). `SetupSheet.svelte` iterates it; `Home.svelte`
shows a two-row description list under the highlights. Layout: the home hero's long-word check (`key-screens.spec.ts`)
already runs in seven languages at 320 and 375 px; the new list is in that page.

## Tests

Component (`tests/components/bot-levels.test.ts`): the home lines, the setup's description per level, French and Dutch
texts. Layout: the existing home hero checks cover the list.
