// The model of the online lobby (US-121): what the lobby sheet shows, from a table snapshot. Texts are English keys.
import type { ClassicRules, TableInfo } from "$lib/api/types";
import { CLASSIC_RULES } from "./setup-form";
import { seatCountOf } from "./seat-count";

const TEAMS = ["North–South", "East–West"] as const;

export interface LobbySeat {
  position: number;
  /** Null in Differenzler (US-222), where everyone plays for themselves. */
  team: (typeof TEAMS)[number] | null;
  empty: boolean;
  you: boolean;
  name: string;
  type: "HUMAN" | "BOT" | null;
  ready: boolean;
  connection: "bot" | "disconnected" | "connected" | null;
  canSit: boolean;
  /** Whether sitting goes through the invitation code, as a spectator's does, rather than a seat action. */
  viaCode: boolean;
  /** The avatar the player chose (US-235), or null for the initial. */
  avatar: string | null;
}

function connectionOf(seat: { connectionState: string }): LobbySeat["connection"] {
  if (seat.connectionState === "BOT_TAKEOVER") return "bot";
  if (seat.connectionState === "DISCONNECTED") return "disconnected";
  return "connected";
}

export function lobbyModel(
  table: Pick<
    TableInfo,
    | "status"
    | "seats"
    | "ownerPosition"
    | "publicTable"
    | "invitationCode"
    | "turnTimerSeconds"
    | "announcements"
    | "spectatorsAllowed"
    | "variant"
    | "allTrumps"
    | "target"
    | "klaverjasRules"
    | "pilottaRules"
    | "schieberRules"
    | "differenzlerPlayers"
    | "classicRules"
  >
) {
  const waiting = table.status === "WAITING_FOR_PLAYERS";
  const taken = new Map((table.seats || []).map((seat) => [seat.position, seat]));
  const you = (table.seats || []).find((seat) => seat.you) || null;
  const owner = Boolean(you) && table.ownerPosition === you!.position;
  const isPublic = Boolean(table.publicTable);
  const individual = table.variant === "DIFFERENZLER";
  const seatCount = seatCountOf(table.variant, table.differenzlerPlayers);
  const seats: LobbySeat[] = [0, 1, 2, 3].slice(0, seatCount).map((position) => {
    const seat = taken.get(position);
    return {
      position,
      team: individual ? null : TEAMS[position % 2],
      empty: !seat,
      you: Boolean(seat?.you),
      name: seat ? seat.name : "",
      type: seat ? seat.type : null,
      ready: Boolean(seat?.ready),
      connection: seat ? connectionOf(seat) : null,
      // A player sits by a seat action. A spectator (no seat of their own) joins with the invitation code of a private table.
      canSit: !seat && waiting && !isPublic && (Boolean(you) || Boolean(table.invitationCode)),
      viaCode: !seat && !you,
      avatar: seat?.avatar ?? null
    };
  });
  const seated = seats.filter((seat) => !seat.empty);
  const humans = seated.filter((seat) => seat.type !== "BOT");
  const rules = {
    timer: table.turnTimerSeconds || 0,
    announcements: Boolean(table.announcements),
    announcementsShown: table.variant !== "KLABERJASS" && table.variant !== "KLAVERJAS" && table.variant !== "COIFFEUR" && !individual,
    spectators: Boolean(table.spectatorsAllowed),
    allTrumps: table.variant === "CONTREE" ? Boolean(table.allTrumps) : null,
    // The Klaverjas rule set (US-214); null at any other table.
    klaverjasRules: table.variant === "KLAVERJAS" ? (table.klaverjasRules ?? "AMSTERDAMS") : null, // The Pilotta rule set (US-217); null at any other table.
    pilottaRules: table.variant === "PILOTTA" ? (table.pilottaRules ?? "PILOTTA") : null,
    // Whether a Schieber table plays the multipliers (US-220); null at any other table.
    multipliers: table.variant === "SCHIEBER" ? (table.schieberRules?.multipliers ?? true) : null,
    // The rule options of a Classic table (US-225); null at any other table.
    classicRules: (table.variant === "CLASSIC" ? (table.classicRules ?? CLASSIC_RULES) : null) as ClassicRules | null,
    // Coiffeur (US-221) has no target: a match is twenty deals; nor has Differenzler (US-222).
    target: table.variant === "COIFFEUR" || individual ? null : table.target,
    // How many play a Differenzler table (US-222); null at any other table.
    players: individual ? seatCount : null
  };
  return {
    waiting,
    showCode: !isPublic,
    code: table.invitationCode || "",
    title: isPublic ? "Looking for players…" : "Gather your team.",
    seats,
    ready: { shown: Boolean(you) && waiting, on: Boolean(you?.ready) },
    start: {
      shown: owner && waiting && !isPublic,
      disabled: !(seated.length === seatCount && seated.every((seat) => seat.ready || seat.type === "BOT"))
    },
    startWithBots: {
      shown: owner && waiting && !isPublic && seated.length < seatCount,
      disabled: !humans.every((seat) => seat.ready)
    },
    rules: { shown: owner && waiting && !isPublic, ...rules },
    summary: { ...rules, variant: table.variant },
    publicWaiting: isPublic && waiting && Boolean(you)
  };
}

export type LobbyModel = ReturnType<typeof lobbyModel>;
