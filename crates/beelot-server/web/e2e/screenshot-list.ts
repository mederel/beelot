// What the screenshots photograph (US-205): the screens, and the images a size holds. Plain data, so that a unit test can read it.

/** The screens, in the order of the story. Each name is an image file. */
export const SCREENS = ["home", "setup", "auction", "mid-trick", "round-result", "match-end", "lobby", "settings"] as const;
/** A screen photographed in one language only: a Schieber trick with the Swiss cards, in German (US-220). */
export const EXTRA_SCREENS = ["schieber-trick", "coiffeur-slate", "differenzler-prediction"] as const;
/** The extra screens photographed in English: Coiffeur's full slate (US-221) and Differenzler's prediction (US-222). */
export const ENGLISH_EXTRAS = ["coiffeur-slate", "differenzler-prediction"] as const;
/** The screens that are also photographed in French, in Dutch, in Armenian, in Greek, in German and in Italian, one per
 *  language. Armenian (US-216) and Greek (US-217) prove the site's own fonts draw their letters, in both the display and the
 *  body face; German shows the Swiss-faced hand of a Schieber trick (US-220). */
export const TRANSLATED = { fr: "auction", nl: "round-result", hy: "home", el: "home", de: "schieber-trick", it: "home" } as const;
/** Every image a size holds. */
export const IMAGES = [...SCREENS, ...ENGLISH_EXTRAS, ...Object.entries(TRANSLATED).map(([language, screen]) => `${screen}-${language}`)];
