// The coach of the tutorial (US-199): the texts of the server's reasons and the lessons' titles, and what the coach panel
// says on the player's turn. The server sends codes (why a card is the one to play, why each other legal card is not);
// `{0}` is the coached card and `{1}` the other card, both as their localized names.
import type { BidAction, Card, TutorialInfo } from "$lib/api/types";
import { suitName, t } from "$lib/i18n/i18n.svelte";

// Why the coached card is right (the server's `CardReason`).
export const WHY: Record<string, string> = {
  LEAD_TRUMPS: "You play first, so start with trumps. {0} is your strongest trump: it draws out the opponents' trumps and keeps control of the round.",
  CASH_MASTER: "{0} is the highest card of its suit still in play, so it is sure to win. Play it now, before it can be beaten.",
  LEAD_LOW: "Start with a low card of a suit: {0} costs you almost nothing and lets your partner or your strong cards win later.",
  GIVE_POINTS: "Your partner is sure to win this trick, so the points are yours: add {0}, that card is worth points.",
  KEEP_PARTNERS_TRICK: "Your partner is winning this trick: do not take it from them. Play {0}, a low card, and keep your strong cards.",
  WIN_CHEAPLY: "Take the trick with the cheapest card that wins it: {0} wins and keeps your higher cards for later.",
  THROW_CHEAPEST: "You cannot win this trick: throw away your cheapest card, {0}, and keep the others.",
  BEST_FOR_ROUND: "{0} is the best play for the rest of the round, all things considered.",
  ONLY_LEGAL_CARD: "You must follow suit, and {0} is the only card of that suit you hold: there is no choice, it is the rule."
};

// Why another legal card is not the one (the server's `WhyNot`).
export const WHY_NOT: Record<string, string> = {
  OVERTAKES_PARTNER: "Not {1}: that would take the trick from your partner, who is already winning.",
  LOSES_THE_TRICK: "Not {1}: that card cannot win the trick, while {0} can.",
  TOO_STRONG: "Not {1}: that card wins too, but it is worth more. {0} does the same job for less.",
  GIVES_POINTS_AWAY: "Not {1}: that card would hand points to the opponents' trick.",
  KEEPS_POINTS_FROM_PARTNER: "Not {1}: {0} puts more points in your partner's trick.",
  KEEP_FOR_LATER: "Not {1}: that card is worth more than {0} and this trick does not need it. Keep it for later.",
  STRONGER_TRUMP_FIRST: "Not {1}: play your strongest trump first, {0}.",
  KEEP_TRUMPS_BACK: "Not {1}: that is a trump, keep your trumps. Play {0} instead.",
  ALSO_A_MASTER: "{1} is also sure to win, but play {0} first: waiting costs nothing.",
  TRUMP_FIRST: "Not {1}: begin with a trump, {0}.",
  CASH_MASTER_FIRST: "Not {1}: that card may be beaten, while {0} is sure to win.",
  WEAKER_FOR_THE_ROUND: "Not {1}: {0} is the better play for this round."
};

// The lessons, in the order of the server's `lessons()`.
export const LESSONS: { id: string; title: string; goal: string }[] = [
  { id: "what-is-a-trick", title: "What a trick is", goal: "Each player puts down one card, and the highest card of the suit played first takes the trick." },
  { id: "trump-and-jack", title: "The trump suit and its jack", goal: "A trump beats every other suit, and the jack is the strongest trump." },
  { id: "card-points", title: "Card points", goal: "When your partner's trick is safe, put your points in it." },
  { id: "follow-suit", title: "Follow suit", goal: "You must play a card of the suit played first when you have one." },
  { id: "cut", title: "Cut with a trump", goal: "No card of the suit played first? Cut: win the trick with your smallest trump." },
  { id: "partners-trick", title: "Leave it to your partner", goal: "When your partner is winning, do not take the trick from them." }
];

export const cardKeyOf = (card: Pick<Card, "rank" | "suit">): string => `${card.rank}-${card.suit}`;

export interface CoachLines {
  /** Where the player stands: the lesson and its step, or the free game. */
  heading: { lesson: { number: number; lessons: number; title: string; step: number; steps: number } | null };
  instruction: { key: string; card: Card };
  why: { key: string; card: Card };
  /** Why the card the player tapped is not the one, once they tapped another legal card. */
  tapped: { key: string; best: Card; other: Card } | null;
}

// What the panel says on the player's turn; `tappedKey` is the legal card they tapped that is not the coached one.
export function coachLines(tutorial: TutorialInfo, tappedKey: string | null): CoachLines | null {
  const coach = tutorial.coach;
  if (!coach) return null;
  const lesson = coach.progress ? LESSONS[coach.progress.number - 1] : undefined;
  const other = tappedKey ? coach.others.find((entry) => cardKeyOf(entry.card) === tappedKey) : undefined;
  return {
    heading: {
      lesson:
        coach.progress && lesson
          ? { number: coach.progress.number, lessons: coach.progress.lessons, title: lesson.title, step: coach.progress.step + 1, steps: coach.progress.steps }
          : null
    },
    instruction: { key: "Play {0}.", card: coach.card },
    why: { key: WHY[coach.why] ?? WHY.BEST_FOR_ROUND, card: coach.card },
    tapped: other ? { key: WHY_NOT[other.whyNot] ?? WHY_NOT.WEAKER_FOR_THE_ROUND, best: coach.card, other: other.card } : null
  };
}

// The lesson after the one with this id, or none after the last.
export function nextLesson(id: string | undefined): string | null {
  const index = LESSONS.findIndex((lesson) => lesson.id === id);
  return index >= 0 && index < LESSONS.length - 1 ? LESSONS[index + 1].id : null;
}

// ---------------------------------------------------------------------------------------------------- bidding lessons (US-244)
// Why the coached call is right (the server's `AuctionReason`): `{0}` and `{1}` are the call's parts, see `whyArgs`.
export const BID_WHY: Record<string, string> = {
  TAKE: "Take {0} as the trump suit: your hand is strong in it, so it is a good trump for your side.",
  SUPPORT_PARTNER: "Your partner already bid {0}: back them up with a higher bid in the same suit instead of starting another suit.",
  BID_HAND_VALUE: "Bid {0} with {1} as trump: your hand is worth about that many points. Bid what you can make, no more.",
  COINCHE: "Coinche: the opponents bid more than their cards can win. If they fail, the points double for you.",
  PASS_WEAK: "Pass: your hand is too weak to name the trump suit or to bid. Let the others call."
};

// Why another legal call is not the one (the server's `WhyNotCall`).
export const BID_WHY_NOT: Record<string, string> = {
  TOO_WEAK: "Not that: your hand is too weak for it. Pass instead.",
  HAND_IS_STRONG_ENOUGH: "Not pass: your hand is strong enough to call, and passing gives the contract away.",
  NOT_YOUR_BEST_SUIT: "Not that suit: another suit suits your hand better.",
  OVERBIDS_PARTNER: "Not that: your partner already holds the contract, so do not take it from them.",
  TOO_HIGH: "Not that bid: it is more than your hand is worth, and if you fail the points go to your opponents.",
  TOO_LOW: "Not that bid: your hand is worth more than that, so a higher bid is safe.",
  NO_NEED_TO_COINCHE: "Not coinche: your hand does not beat their bid, and a coinche that fails costs you double.",
  COINCHE_INSTEAD: "Not that: their bid is more than their cards can win, so coinche instead.",
  BACK_YOUR_PARTNER: "Not pass: your partner holds the contract and your hand backs it, so raise their bid."
};

// The bidding lessons, in the order of the server's `bidding_lessons()`: three in Classic Belote, then three in Contrée.
export const BID_LESSONS: { id: string; title: string; goal: string; variant: "CLASSIC" | "CONTREE" }[] = [
  { id: "take-the-card", title: "Take the upturned card", goal: "With a strong hand in the suit of the upturned card, take it: you name the trump suit.", variant: "CLASSIC" },
  { id: "pass-weak-hand", title: "Pass a weak hand", goal: "With no strength in the upturned suit, pass: a weak contract costs your side points.", variant: "CLASSIC" },
  { id: "second-round", title: "Choose another suit", goal: "When everyone passes the first time, a hand strong in another suit can name it as trump.", variant: "CLASSIC" },
  { id: "how-high", title: "How high to bid", goal: "In Contrée you bid the points you expect to make: bid what your hand is worth, no more.", variant: "CONTREE" },
  {
    id: "support-partner",
    title: "Back your partner",
    goal: "When your partner has bid a suit you also hold well, raise their bid instead of starting another suit.",
    variant: "CONTREE"
  },
  { id: "coinche", title: "When to coinche", goal: "If the opponents bid more than their cards can win, coinche: the points double when they fail.", variant: "CONTREE" }
];

/** The key a call is tapped and compared by. */
export const callKeyOf = (call: BidAction): string => [call.type, call.value ?? "", call.suit ?? ""].join("-");

/** A call in words: "Pass", "Take Hearts", "Bid 100 Spades", "Coinche". */
export function callText(call: BidAction): string {
  if (call.type === "trump") return t("Take {0}", suitName(call.suit));
  if (call.type === "contract") return t("Bid {0}", `${call.value} ${suitName(call.suit)}`);
  return t(call.type === "pass" ? "Pass" : "Coinche");
}

// The words each reason's text takes.
function whyArgs(code: string, call: BidAction): string[] {
  if (code === "BID_HAND_VALUE") return [String(call.value), suitName(call.suit)];
  if (code === "TAKE" || code === "SUPPORT_PARTNER") return [suitName(call.suit)];
  return [];
}

export interface CallCoachLines {
  heading: { number: number; lessons: number; title: string; call: number; calls: number };
  instruction: string;
  why: string;
  /** Why the call the player tapped is not the one, once they tapped another. */
  tapped: string | null;
}

// What the panel says on the player's turn to call; `tappedKey` is the call they tapped that was not the coached one.
export function callCoachLines(tutorial: TutorialInfo, tappedKey: string | null): CallCoachLines | null {
  const coach = tutorial.callCoach;
  if (!coach) return null;
  const lesson = BID_LESSONS[coach.progress.number - 1];
  const other = tappedKey ? coach.others.find((entry) => callKeyOf(entry.call) === tappedKey) : undefined;
  const whyKey = BID_WHY[coach.why] ?? BID_WHY.BID_HAND_VALUE;
  return {
    heading: { number: coach.progress.number, lessons: coach.progress.lessons, title: lesson?.title ?? "", call: coach.progress.step + 1, calls: coach.progress.steps },
    instruction: t("Your call: {0}.", callText(coach.call)),
    why: t(whyKey, ...whyArgs(coach.why, coach.call)),
    tapped: other ? t(BID_WHY_NOT[other.whyNot] ?? BID_WHY_NOT.TOO_WEAK) : null
  };
}

// The bidding lesson after the one with this id, or none after the last.
export function nextBiddingLesson(id: string | undefined): string | null {
  const index = BID_LESSONS.findIndex((lesson) => lesson.id === id);
  return index >= 0 && index < BID_LESSONS.length - 1 ? BID_LESSONS[index + 1].id : null;
}

export const isBiddingLesson = (id: string | undefined): boolean => BID_LESSONS.some((lesson) => lesson.id === id);
