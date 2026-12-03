// Client-side localisation. The English text is the key; a missing entry falls back to English. French is the default
// language and a language chosen in Settings takes precedence (stored as `beelot.language`). The language is reactive:
// every text read through `t()` in a component follows a change at once, without reloading the page. Only the dictionary
// of the language in use is downloaded: the page loads it before it starts (main.ts), and a change loads the new one first.
import { activeFaces, jassDeck } from "$lib/cards/faces.svelte";
import { KEYS, local } from "$lib/storage";
import { englishMessages } from "./messages";
import type { Coded, Dictionary, Language, MessageTable, Params } from "./types";

export type { Coded, Language } from "./types";

export const LANGUAGES: Language[] = ["en", "fr", "de", "it", "nl", "hr", "bg", "hy", "el", "ar"];

interface Locale {
  dictionary: Dictionary;
  // The texts of the server's codes, downloaded with the dictionary.
  messages: MessageTable;
  suits: Record<string, string>;
  rankLabels: Record<string, string>;
  cardName: (rank: string, suit: string) => string;
  /** The Swiss faces of the Jass games (US-220): the suits' words, the ranks' letters and the card's name. */
  swiss: SwissWords;
}

interface SwissWords {
  suits: Record<string, string>;
  rankLabels: Record<string, string>;
  cardName: (rank: string, suit: string) => string;
}

// The Swiss ranks: the Under and the Ober stand where the Jack and the Queen are, the Banner where the 10 is.
const SWISS_RANK_LABELS: Record<string, string> = { A: "A", K: "K", Q: "O", J: "U", "10": "B" };

const englishSwiss: SwissWords = {
  suits: { hearts: "bells", diamonds: "shields", spades: "acorns", clubs: "roses" },
  rankLabels: SWISS_RANK_LABELS,
  cardName: (rank, suit) => `${({ A: "Ace", K: "King", Q: "Ober", J: "Under", "10": "Banner" } as Record<string, string>)[rank] ?? rank} of ${suit}`
};

// "Under de grelots", "Banneret de roses"; the names of the Romand players who play with Swiss cards.
function swissWords(
  suits: Record<string, string>,
  rankLabels: Record<string, string>,
  rankNames: Record<string, string>,
  name: (rank: string, suit: string) => string
): SwissWords {
  return { suits, rankLabels, cardName: (rank, suit) => capitalise(name(rankNames[rank] ?? rank, suit)) };
}

// The contracts of the Jass games keep their Swiss German names in every language.
const JASS_CONTRACTS: Record<string, string> = { "no trumps": "Obenabe", "bottom up": "Undenufe" };

const capitalise = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

const frenchRankNames: Record<string, string> = { A: "as", K: "roi", Q: "dame", J: "valet" };
const croatianRankNames: Record<string, string> = { A: "as", K: "kralj", Q: "dama", J: "dečko" };
const dutchRankNames: Record<string, string> = { A: "aas", K: "heer", Q: "vrouw", J: "boer" };

const bulgarianRankNames: Record<string, string> = { A: "асо", K: "поп", Q: "дама", J: "вале" };
const armenianRankNames: Record<string, string> = { A: "տուզ", K: "թագավոր", Q: "թագուհի", J: "վալետ" };
const greekRankNames: Record<string, string> = { A: "άσος", K: "ρήγας", Q: "ντάμα", J: "βαλές" };
const germanRankNames: Record<string, string> = { A: "Ass", K: "König", Q: "Dame", J: "Bube" };
const italianRankNames: Record<string, string> = { A: "asso", K: "re", Q: "donna", J: "fante" };
// Arabic (US-224): the rank words of a card's name, «آس القلب» (ace of hearts).
const arabicRankNames: Record<string, string> = { A: "آس", K: "ملك", Q: "سيدة", J: "جاك" };

const dictionaries: Record<Exclude<Language, "en">, () => Promise<{ dictionary: Dictionary; messages: MessageTable }>> = {
  fr: () => import("./fr").then((module) => ({ dictionary: module.fr, messages: module.frMessages })),
  nl: () => import("./nl").then((module) => ({ dictionary: module.nl, messages: module.nlMessages })),
  hr: () => import("./hr").then((module) => ({ dictionary: module.hr, messages: module.hrMessages })),
  bg: () => import("./bg").then((module) => ({ dictionary: module.bg, messages: module.bgMessages })),
  hy: () => import("./hy").then((module) => ({ dictionary: module.hy, messages: module.hyMessages })),
  el: () => import("./el").then((module) => ({ dictionary: module.el, messages: module.elMessages })),
  de: () => import("./de").then((module) => ({ dictionary: module.de, messages: module.deMessages })),
  it: () => import("./it").then((module) => ({ dictionary: module.it, messages: module.itMessages })),
  ar: () => import("./ar").then((module) => ({ dictionary: module.ar, messages: module.arMessages }))
};

const locales: Record<Language, Locale | null> = {
  en: null,
  fr: {
    dictionary: {},
    messages: {},
    suits: { clubs: "trèfle", diamonds: "carreau", hearts: "cœur", spades: "pique", "all trumps": "tout atout", "no trumps": "sans atout" },
    rankLabels: { A: "A", K: "R", Q: "D", J: "V" },
    cardName: (rank, suit) => capitalise(`${frenchRankNames[rank] ?? rank} de ${suit}`),
    swiss: swissWords(
      { hearts: "grelots", diamonds: "écus", spades: "glands", clubs: "roses" },
      { ...SWISS_RANK_LABELS, K: "R" },
      { A: "as", K: "roi", Q: "ober", J: "under", "10": "banneret" },
      (rank, suit) => `${rank} de ${suit}`
    )
  },
  nl: {
    dictionary: {},
    messages: {},
    suits: { clubs: "klaveren", diamonds: "ruiten", hearts: "harten", spades: "schoppen", "all trumps": "alles troef", "no trumps": "geen troef" },
    rankLabels: { A: "A", K: "H", Q: "V", J: "B" },
    // Faces read as one word ("Hartenboer"), pip cards as "Harten 10".
    cardName: (rank, suit) => capitalise(dutchRankNames[rank] ? `${suit}${dutchRankNames[rank]}` : `${suit} ${rank}`),
    swiss: swissWords(
      { hearts: "bellen", diamonds: "schilden", spades: "eikels", clubs: "rozen" },
      { ...SWISS_RANK_LABELS, K: "H" },
      { A: "aas", K: "heer", Q: "ober", J: "under", "10": "banier" },
      (rank, suit) => (/^\d+$/.test(rank) ? `${suit} ${rank}` : `${suit}${rank}`)
    )
  },
  hr: {
    dictionary: {},
    messages: {},
    suits: { clubs: "tref", diamonds: "karo", hearts: "herc", spades: "pik", "all trumps": "svi aduti", "no trumps": "bez aduta" },
    rankLabels: { A: "A", K: "K", Q: "D", J: "J" },
    // "Kralj herc", "Dečko pik", "10 karo".
    cardName: (rank, suit) => capitalise(`${croatianRankNames[rank] ?? rank} ${suit}`),
    swiss: swissWords(
      { hearts: "zvona", diamonds: "štitovi", spades: "žirovi", clubs: "ruže" },
      SWISS_RANK_LABELS,
      { A: "as", K: "kralj", Q: "gornjak", J: "dolnjak", "10": "barjak" },
      (rank, suit) => `${rank} ${suit}`
    )
  },
  // Bulgarian (US-215): the suits are the Bulgarian card names; the ranks use the Cyrillic initials.
  bg: {
    dictionary: {},
    messages: {},
    suits: { clubs: "спатия", diamonds: "каро", hearts: "купа", spades: "пика", "all trumps": "всичко коз", "no trumps": "без коз" },
    rankLabels: { A: "А", K: "П", Q: "Д", J: "В" },
    cardName: (rank, suit) => capitalise(`${bulgarianRankNames[rank] ?? rank} ${suit}`),
    swiss: swissWords(
      { hearts: "звънци", diamonds: "щитове", spades: "жълъди", clubs: "рози" },
      SWISS_RANK_LABELS,
      { A: "асо", K: "поп", Q: "обер", J: "унтер", "10": "знаме" },
      (rank, suit) => `${rank} ${suit}`
    )
  },
  // Armenian (US-216): the suits as Armenian blot players name them (խաչ, ղառ, սիրտ, պիկ); the cards keep the Latin
  // initials printed on the usual decks. "Խաչի տուզ", "Սրտի 10" would need the genitive: the name reads "Տուզ խաչ".
  hy: {
    dictionary: {},
    messages: {},
    suits: { clubs: "խաչ", diamonds: "ղառ", hearts: "սիրտ", spades: "պիկ", "all trumps": "ամբողջ կոզր", "no trumps": "անկոզր" },
    rankLabels: { A: "A", K: "K", Q: "Q", J: "J" },
    cardName: (rank, suit) => capitalise(`${armenianRankNames[rank] ?? rank} ${suit}`),
    swiss: swissWords(
      { hearts: "զանգեր", diamonds: "վահաններ", spades: "կաղիններ", clubs: "վարդեր" },
      SWISS_RANK_LABELS,
      { A: "տուզ", K: "թագավոր", Q: "օբեր", J: "ունտեր", "10": "դրոշ" },
      (rank, suit) => `${rank} ${suit}`
    )
  },
  // Greek (US-217): the suits as Greek and Cypriot players name them (σπαθί, καρό, κούπα, μπαστούνι), the card after its
  // suit word as they say it ("Ρήγας κούπα"); the cards keep the Latin initials printed on the usual decks.
  el: {
    dictionary: {},
    messages: {},
    suits: { clubs: "σπαθί", diamonds: "καρό", hearts: "κούπα", spades: "μπαστούνι", "all trumps": "όλα ατού", "no trumps": "χωρίς ατού" },
    rankLabels: { A: "A", K: "K", Q: "Q", J: "J" },
    cardName: (rank, suit) => capitalise(`${greekRankNames[rank] ?? rank} ${suit}`),
    swiss: swissWords(
      { hearts: "κουδούνια", diamonds: "ασπίδες", spades: "βελανίδια", clubs: "τριαντάφυλλα" },
      SWISS_RANK_LABELS,
      { A: "άσος", K: "ρήγας", Q: "όμπερ", J: "ούντερ", "10": "σημαία" },
      (rank, suit) => `${rank} ${suit}`
    )
  },
  // German (US-220), as in Switzerland: the nouns keep their capital, the card reads "Herz-Bube", "Herz-10"; the Swiss
  // cards are those of the German Jass tables, "Schellen-Under", "Rosen-Banner".
  de: {
    dictionary: {},
    messages: {},
    suits: { clubs: "Kreuz", diamonds: "Karo", hearts: "Herz", spades: "Pik", "all trumps": "Alles Trumpf", "no trumps": "Kein Trumpf" },
    rankLabels: { A: "A", K: "K", Q: "D", J: "B" },
    cardName: (rank, suit) => `${suit}-${germanRankNames[rank] ?? rank}`,
    swiss: swissWords(
      { hearts: "Schellen", diamonds: "Schilten", spades: "Eicheln", clubs: "Rosen" },
      SWISS_RANK_LABELS,
      { A: "Ass", K: "König", Q: "Ober", J: "Under", "10": "Banner" },
      (rank, suit) => `${suit}-${rank}`
    )
  },
  // Italian (US-220): "Re di cuori", "10 di fiori"; the Swiss cards as Ticino players say them, "Under di campanelli".
  it: {
    dictionary: {},
    messages: {},
    suits: { clubs: "fiori", diamonds: "quadri", hearts: "cuori", spades: "picche", "all trumps": "tutte briscole", "no trumps": "senza briscola" },
    rankLabels: { A: "A", K: "R", Q: "D", J: "F" },
    cardName: (rank, suit) => capitalise(`${italianRankNames[rank] ?? rank} di ${suit}`),
    swiss: swissWords(
      { hearts: "campanelli", diamonds: "scudi", spades: "ghiande", clubs: "rose" },
      { ...SWISS_RANK_LABELS, K: "R" },
      { A: "asso", K: "re", Q: "ober", J: "under", "10": "banner" },
      (rank, suit) => `${rank} di ${suit}`
    )
  },
  // Arabic (US-224): right to left; the suits and contracts as Arabic players name them, the card's name with the suit
  // in the definite form («آس القلب»); the faces keep the Latin initials printed on the decks of the region.
  ar: {
    dictionary: {},
    messages: {},
    suits: { clubs: "برسيم", diamonds: "ماسة", hearts: "قلب", spades: "بستوني", "all trumps": "الكل أتو", "no trumps": "بدون أتو" },
    rankLabels: { A: "A", K: "K", Q: "Q", J: "J" },
    cardName: (rank, suit) => `${arabicRankNames[rank] ?? rank} ال${suit}`,
    swiss: swissWords(
      { hearts: "أجراس", diamonds: "دروع", spades: "بلوط", clubs: "ورود" },
      SWISS_RANK_LABELS,
      { A: "آس", K: "ملك", Q: "أوبر", J: "أوندر", "10": "راية" },
      (rank, suit) => `${rank} ال${suit}`
    )
  }
};

/** The Swiss words of the language: English has no locale of its own. */
function swissOf(lang: Language): SwissWords {
  return locales[lang]?.swiss ?? englishSwiss;
}

/** The suit words of the language for the faces on screen: Swiss in a Jass game that shows them (US-220). */
function suitWordsOf(lang: Language): Record<string, string> | undefined {
  const french = locales[lang]?.suits;
  return activeFaces() === "swiss" ? { ...french, ...swissOf(lang).suits } : french;
}

// A landing page's "Play now" (US-227) names its language: `?lang=nl`. A known one is kept as the player's choice (they
// just picked that page); the parameter leaves the address either way, so a shared or bookmarked link carries no choice.
function languageOfLink(): Language | null {
  if (typeof location === "undefined" || typeof history === "undefined") return null;
  const url = new URL(location.href);
  const asked = url.searchParams.get("lang");
  if (asked === null) return null;
  url.searchParams.delete("lang");
  history.replaceState(history.state, "", url.pathname + url.search + url.hash);
  if (!LANGUAGES.includes(asked as Language)) return null;
  local.setItem(KEYS.language, asked);
  return asked as Language;
}

function detectLanguage(): Language {
  const linked = languageOfLink();
  if (linked) return linked;
  const stored = local.getItem(KEYS.language);
  return LANGUAGES.includes(stored as Language) ? (stored as Language) : "fr";
}

const state = $state({ language: detectLanguage() });

export function language(): Language {
  return state.language;
}

// Loads the dictionary of a language once (English has none: its texts are the keys).
export async function loadLanguage(lang: Language): Promise<void> {
  const locale = locales[lang];
  if (lang === "en" || !locale || Object.keys(locale.dictionary).length) return;
  const loaded = await dictionaries[lang]();
  locale.messages = loaded.messages;
  locale.dictionary = loaded.dictionary;
}

// The languages laid out right to left (US-224): the page's direction follows the language.
export function isRTL(lang: Language = state.language): boolean {
  return lang === "ar";
}

function applyDirection(lang: Language): void {
  if (typeof document === "undefined") return;
  document.documentElement.lang = lang;
  document.documentElement.dir = isRTL(lang) ? "rtl" : "ltr";
}

export async function setLanguage(next: Language): Promise<void> {
  if (!LANGUAGES.includes(next) || next === state.language) return;
  await loadLanguage(next).catch(() => {});
  local.setItem(KEYS.language, next);
  state.language = next;
  applyDirection(next);
}

function locale(lang: Language = state.language): Locale | null {
  return locales[lang];
}

// The locale the numbers of a language are written in. Arabic (US-224) follows the player's region: a Maghreb browser
// (ar-MA, ar-DZ, ar-TN) gets Western digits, a Mashreq one (ar-LB, ar-EG, ar-SA, …) Arabic-Indic; no Arabic region falls
// back to the CLDR default of "ar" (Western digits in current CLDR).
function numberLocale(lang: Language = state.language): string {
  if (lang !== "ar") return lang;
  const region = /^ar-([A-Za-z]{2})/i.exec(typeof navigator === "undefined" ? "" : (navigator.language ?? ""))?.[1];
  return region ? `ar-${region.toUpperCase()}` : "ar";
}

// A number in the language, in the region's digits for Arabic (US-224).
export function formatNumberIn(lang: Language, value: number | string): string {
  return Number(value).toLocaleString(numberLocale(lang));
}

// `t("Win {0} of {1}", a, b)`: the text in the language, with its placeholders filled. A numeric placeholder is
// formatted in the language's digits only for Arabic (US-224: the region's digits); the other languages stringify,
// as they always have.
export function t(text: string, ...args: unknown[]): string {
  const out = locale()?.dictionary[text] ?? text;
  return args.length
    ? out.replace(/\{(\d+)\}/g, (_, index) => {
        const arg = args[Number(index)];
        return typeof arg === "number" && state.language === "ar" ? formatNumber(arg) : String(arg);
      })
    : out;
}

// Whether the language has its own text for this key (the translation tests use it).
export function translated(text: string, lang: Language): boolean {
  return lang === "en" || Object.hasOwn(locales[lang]!.dictionary, text);
}

// Suit names arrive as enum values (HEARTS, NO_TRUMPS) or display names (Hearts, No trumps).
function suitNameIn(lang: Language, suit: string | null | undefined, capitalised = true): string {
  if (!suit) return "";
  const key = String(suit).toLowerCase().replace("_", " ");
  if (jassDeck() && Object.hasOwn(JASS_CONTRACTS, key)) return JASS_CONTRACTS[key];
  const name = suitWordsOf(lang)?.[key] ?? key;
  return capitalised ? capitalise(name) : name;
}

export function suitName(suit: string | null | undefined, capitalised = true): string {
  return suitNameIn(state.language, suit, capitalised);
}

// A text the server sent as a code, in `lang`; null when the language has no text for the code (or has not been loaded yet). The built-in "You"
// seat gets the verb forms of its own ("Vous annoncez").
export function renderMessage(code: string, params: Params = {}, lang: Language = state.language): string | null {
  const text = (lang === "en" ? englishMessages : locales[lang]?.messages)?.[code];
  if (text === undefined) return null;
  const helpers = {
    you: (name: string) => name === "You",
    suit: (word: string, cap?: boolean) => suitNameIn(lang, word, cap),
    num: (value: unknown) => formatNumberIn(lang, Number(value))
  };
  return typeof text === "function" ? text(params, helpers) : text;
}

// A text the server sent as `{ code, params }`, in the language of the page. A code this page does not know, from a newer
// server, shows the English sentence that came with it.
export function localized(coded: Coded | null | undefined, english = ""): string {
  return (coded?.code && renderMessage(coded.code, coded.params ?? {})) || t(english);
}

// The English lower-case key of a suit name in any form (HEARTS, Hearts, Cœur): the same for a suit in every language.
export function suitKey(text: string | null | undefined): string {
  const word = String(text ?? "")
    .toLowerCase()
    .replace("_", " ");
  return Object.entries(suitWordsOf(state.language) ?? {}).find(([, name]) => name.toLowerCase() === word)?.[0] ?? word;
}

// Every suit word the page may show (the language's and English), lower case, mapped to its suit key.
export function suitWordMap(): Record<string, string> {
  const words: Record<string, string> = {};
  const english = activeFaces() === "swiss" ? englishSwiss.suits : { clubs: "clubs", diamonds: "diamonds", hearts: "hearts", spades: "spades" };
  for (const names of [suitWordsOf(state.language), english]) {
    for (const suit of ["clubs", "diamonds", "hearts", "spades"]) {
      const name = names?.[suit];
      if (name) words[name.toLowerCase()] = suit;
    }
  }
  return words;
}

export function rankLabel(rank: string): string {
  if (activeFaces() === "swiss") return swissOf(state.language).rankLabels[rank] ?? rank;
  return locale()?.rankLabels[rank] ?? rank;
}

export function cardName(card: { rank: string; suit: string }): string {
  const suit = suitName(card.suit, false);
  if (activeFaces() === "swiss") return swissOf(state.language).cardName(card.rank, suit);
  const current = locale();
  return current ? current.cardName(card.rank, suit) : `${card.rank} of ${suit}`;
}

// A player's own name is shown as typed; the built-in "You" seat and a deleted player's seat are localised.
export function playerName(name: string | null | undefined): string {
  if (!name) return "";
  return name === "You" || name === "Deleted player" ? t(name) : name;
}

export function formatNumber(value: number | string): string {
  return formatNumberIn(state.language, value);
}

applyDirection(state.language);
