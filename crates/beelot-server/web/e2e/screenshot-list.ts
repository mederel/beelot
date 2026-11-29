// What the screenshots photograph (US-205): the screens, and the images a size holds. Plain data, so that a unit test can read it.

/** The screens, in the order of the story. Each name is an image file. */
export const SCREENS = ["home", "setup", "auction", "mid-trick", "round-result", "match-end", "lobby", "settings"] as const;
/** The screens that are also photographed in French, in Dutch, in Armenian and in Greek, one per language. Armenian (US-216)
 *  and Greek (US-217) prove the site's own fonts draw their letters, in both the display and the body face. */
export const TRANSLATED = { fr: "auction", nl: "round-result", hy: "home", el: "home" } as const;
/** Every image a size holds. */
export const IMAGES = [...SCREENS, ...Object.entries(TRANSLATED).map(([language, screen]) => `${screen}-${language}`)];
