// The two bot levels and what each does (US-249), shared by the home page and the setup sheet so that both say the same
// thing. Relaxed plays by rules of thumb (the rule-based bot); Challenging samples the cards it cannot see and plays the
// deals out before it bids and plays (the sampling bot). The texts are keys of the dictionaries.
export const BOT_LEVELS = [
  {
    value: "RELAXED",
    title: "Relaxed",
    text: "Play by the rules of thumb",
    faces: ["Camille", "Hugo"]
  },
  {
    value: "CHALLENGING",
    title: "Challenging",
    text: "Think ahead before every card",
    faces: ["Manon", "Luc"]
  }
] as const;

export type BotLevel = (typeof BOT_LEVELS)[number]["value"];
