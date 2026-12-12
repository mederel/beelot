# Design: a new tutorial course, from zero to a first win (US-257)

Issue: [#615](https://github.com/mederel/beelot/issues/615). Builds on US-256 (#614): every lesson can be won.

## Intent

Someone who has never played belote opens the tutorial and, within about two minutes, wins a small round by following a
coach. Each lesson teaches one idea, with every hand face up, and never uses contract jargon: bidding belongs to US-258
and US-244.

## The course

Six lessons, in this order. Each lesson is a whole round played from its first trick, with a fixed deal and a script of
every card; the coach explains the player's first plays (two per lesson, the first one in the first trick) and the
player's side wins the round when the coach is followed.

| # | id | Idea | Reason of the first coached play |
|---|----|------|----------------------------------|
| 1 | `what-is-a-trick` | Each player puts down a card; the highest card of the suit led takes the trick | `CashMaster` (the ace) |
| 2 | `trump-and-jack` | A trump beats the other suits, and the jack is the strongest trump | `LeadTrumps` (the jack) |
| 3 | `card-points` | Cards are worth points: put them in your partner's safe trick | `GivePoints` |
| 4 | `follow-suit` | You must play the suit led when you hold it | `OnlyLegalCard` |
| 5 | `cut` | No card of the suit led: win with your smallest trump | `WinCheaply` |
| 6 | `partners-trick` | Your partner is winning: do not take the trick from them | `KeepPartnersTrick` |

The first win comes with lesson 1: one trick, two coached plays.

## Server

- `beelot-table/src/tutorial.rs`: the six old fragments are replaced by the six deals above. The deals were searched
  with the Relaxed bot playing the four seats on seeded random deals, keeping those where the coached plays have the
  wanted reason and the player's side wins every trick (a capot) and so the round. A script now runs to the end of the
  round; `coached` lists the player's plays to coach.
- `Lesson::coached` keeps its meaning; the lesson is done when the trick of its last coached card is complete.
- Tests: the coached cards give the lesson's reason at the first coached play; the script is legal to its end; and
  following the script wins the round for the player's side, with coaching starting in the first trick (US-256's test,
  kept for every future lesson).

## Frontend

- `coach.ts`: `LESSONS` lists the new ids with their titles and goals, in the server's order.
- `Tutorial.svelte`: the four-question quiz is removed; the page is the course (progress, six lessons, the free game).
- Progress is kept on the device by `markLessonDone` (storage module); finishing the last lesson marks the tutorial as
  seen (US-104), in `CoachPanel.svelte`. Lessons done under the old ids are ignored.
- Texts: the quiz and old lesson texts are removed from every language file; the new texts are in the eight UI
  languages (fr, nl, de, it, el, bg, hy, ar), all through `t()`.
- Layout checks (`e2e/key-screens.spec.ts`): the tutorial page, empty and with two lessons done, at the device matrix
  sizes including 375×667.

## Out of scope

Bidding lessons (US-244), Contrée and all-trumps lessons, the free game (US-258).
