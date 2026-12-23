// The helpers of Me (US-277) with no DOM: the three theme families, where Day and Night exist, the file name of the
// data export, the word that confirms an account deletion, and the languages whose privacy text is reviewed.
import { ALL_THEMES } from "$lib/models/prefs";

export type ThemeFamily = "club" | "hive" | "cafe";

export const THEME_FAMILIES: { family: ThemeFamily; themes: string[] }[] = [
  { family: "club", themes: ["comic", "classic-green"] },
  { family: "hive", themes: ["midnight", "ruby", "gilded"] },
  { family: "cafe", themes: ["sunset", "forest"] }
];

// The themes that have a Day version as well as a Night one. Until US-278 to US-280 add the others, only Club Honey.
export const DAY_NIGHT_THEMES: readonly string[] = ["comic"];

export function hasDayNight(theme: string): boolean {
  return DAY_NIGHT_THEMES.includes(theme);
}

// Every theme of the game, once, under its family.
export function themesByFamily(): { family: ThemeFamily; themes: string[] }[] {
  return THEME_FAMILIES.map(({ family, themes }) => ({ family, themes: themes.filter((theme) => ALL_THEMES.includes(theme)) }));
}

// The export names its file in Content-Disposition; without one, a fixed name.
export function attachmentName(contentDisposition: string | null | undefined): string {
  const match = /filename="([^"]+)"/.exec(contentDisposition ?? "");
  return match ? match[1] : "beelot-data.json";
}

// The deletion needs the word typed in capitals, with spaces at the ends ignored.
export function canConfirmDelete(typed: string, word: string): boolean {
  return typed.trim().toLocaleUpperCase() === word;
}

// The privacy policy is reviewed in these languages; any other language reads the English text.
export const REVIEWED_POLICY_LANGUAGES: readonly string[] = ["en", "fr", "nl"];

export function isReviewedLanguage(language: string): boolean {
  return REVIEWED_POLICY_LANGUAGES.includes(language);
}
