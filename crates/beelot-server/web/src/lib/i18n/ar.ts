// Arabic (US-224): the English text is the key (see i18n.svelte.ts), in Modern Standard Arabic with the game words
// Arabic players already use (بلوت belote, ريبلوت rebelote, كابو capot, الأتو trump, see
// docs/superpowers/specs/2026-11-29-arabic-ui-design.md). New texts are added at the end, under the section of the page
// they belong to, as in fr.ts.
import type { Dictionary, Helpers, MessageTable, Params } from "./types";

// A Jass mode (US-220): the suit in the language, Obenabe or Undenufe.
const jassMode = (trump: string, h: Helpers, capitalise = false) => (trump === "NO_TRUMPS" ? "بلا أتو" : trump === "BOTTOM_UP" ? "مقلوب" : h.suit(trump, capitalise));
// Coiffeur (US-221): a play as named in the language: the suit, Obenabe, Undenufe, Slalom or Gustav with its start.
const COIFFEUR_PLAYS: Record<string, string> = {
  OBENABE: "بلا أتو",
  UNDENUFE: "مقلوب",
  SLALOM_TOP_DOWN: "سلالوم (بلا أتو أولًا)",
  SLALOM_BOTTOM_UP: "سلالوم (مقلوب أولًا)",
  GUSTAV_TOP_DOWN: "غوستاف (بلا أتو أولًا)",
  GUSTAV_BOTTOM_UP: "غوستاف (مقلوب أولًا)"
};
const coiffeurPlay = (play: string, h: Helpers, capitalise = false) => COIFFEUR_PLAYS[play] ?? h.suit(play, capitalise);

export const ar: Dictionary = {
  "Settings": "الإعدادات"
};

export const arMessages: MessageTable = {
  "table-closed": "هذه الطاولة غير موجودة."
};
