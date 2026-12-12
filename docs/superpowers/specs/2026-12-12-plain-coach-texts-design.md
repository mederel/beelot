# Plain-language coach texts (US-261)

Issue #619. A beginner reads the coach without knowing the vocabulary of belote.

## What changes

The coach's texts are the reasons (`CardReason`) and the "why not" texts (`WhyNot`) in
`web/src/lib/models/coach.ts`, and the lessons' goals. Each is keyed by its English wording, translated in
`fr nl de it bg hy el ar` (Croatian has no coach texts and shows English, as for every text it lacks).

| Jargon | Where | Now |
|---|---|---|
| "master" | `ALSO_A_MASTER`, `CASH_MASTER_FIRST` | "is sure to win" / "may be beaten" |
| "suit led" | two lesson goals, `follow-suit` | "the suit played first" |
| "You lead", "lead" | `LEAD_TRUMPS`, `LEAD_LOW`, `STRONGER_TRUMP_FIRST`, `KEEP_TRUMPS_BACK` | "You play first", "Start with", "play" |
| "cut" | lesson `cut` goal | the goal says it: "Cut: win the trick with your smallest trump" |

The other texts already name the card ({0}, {1}) and say what to do in one or two short sentences; they are unchanged,
and so are the reason codes (new codes come with their lessons).

The translations keep their native trade words ("kleur bekennen", "couper", "stechen"): those are what a player of
that language hears at a table. FR and NL, like the other languages, await a native read.

## Test

`tests/i18n/coach-texts.test.ts` reads the variants of the two enums in `hints.rs` and checks that:

- every code has a text, and no text is left for a code the server no longer sends;
- every text (reasons, why-not, lesson titles and goals) is translated in the eight languages;
- no text, in any language, is over 170 characters (two or three lines of the coach panel on a 375 px phone);
- the English texts contain none of: master, declarer, overtrump, void, "suit led".

The layout checks of the coach panel (`e2e/key-screens.spec.ts`) are unchanged and run in CI.
