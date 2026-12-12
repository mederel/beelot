# Design: every tutorial lesson can be won (US-256)

Issue: [#614](https://github.com/mederel/beelot/issues/614).

## Intent

A beginner who follows the coach must finish each lesson on the winning side. The first lessons put the player as the
taker on hands that could not win (`win-cheaply`, `partners-trick`, `give-points` gave the player only the 7 and 8 of
trump against opponents holding the top trumps). That teaches the opposite of what the lessons mean to.

## Goals

- Every lesson's deal gives the player's team a round it wins, whatever the bots do after the script.
- The player holds a trump they can defend (the jack or the nine of the trump suit).
- The scripted plays stay legal and each lesson still teaches the reason pinned by `teaches`.

## Non-goals

New lessons and course (US-257), the free game (US-258).

## Audit (the bots play the script, then the rest of the round)

| Lesson | Before | After |
| --- | --- | --- |
| `lead-trump` | contract falls against Relaxed | won |
| `win-cheaply` | contract falls (player: 7C 8C against JC 9C) | won |
| `follow-suit` | contract falls against Challenging | won |
| `cut` | thin win, falls at times against Challenging | won |
| `partners-trick` | won, but the player held only 7S 8S | won, player holds JS 9S |
| `give-points` | won, but the player held only 7S 8S | won, player holds JS 9S |

## Changes

Only card swaps between hands, never touching a card of the script, so the scripted plays and reasons are unchanged:

- `lead-trump`: the player's 9S and seat 3's AC change places.
- `win-cheaply`: the player takes JC 9C, seat 1 takes 7C 8C.
- `follow-suit`: the player's KD and seat 1's AH change places.
- `partners-trick`, `give-points`: the player takes JS 9S, the partner 7S 8S.

## Tests

In `crates/beelot-table/src/tutorial_tests.rs`: every lesson is played to its end (script, then the Relaxed bot, then
the Challenging bot in five rounds, in all seats) and the player's team must make its contract and score more than the
opponents; and the player holds the jack or the nine of trump in every lesson.
