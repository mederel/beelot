# Mute and volume on the table (US-298)

Issue: #796 (US-298). Part of phase 25 (#793).

## What it does

A mute item sits in the table's menu, next to Help. It turns the table's music off and on. It is in the menu rather than the header, because a header button pushed the score over the Hint button at 320 px wide (a layout check failed). It writes the same stored
value as the Settings switch (`beelot.music-enabled`), so the switch follows it. The volume levels in Settings still apply,
and this story does not change them.

## Rules

- The item has a name for screen readers ("Mute music") and `aria-pressed`, which is on while the music is muted. It works
  from the keyboard like the other menu items.
- The icon shows the state: a speaker when the music plays, a crossed speaker when muted.

## Tests

- The stored value changes with the button and the Settings switch reads the same store (settings store test).

## Out of scope

Changing the volume levels, and the rest of the music (US-297, US-299).
