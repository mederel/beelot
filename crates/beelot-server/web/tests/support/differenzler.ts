// A Differenzler snapshot of three seats for the tests (US-222).
import type { Snapshot } from "$lib/api/types";

export function memoryStore(values: Record<string, string>) {
  const items = new Map(Object.entries(values));
  return {
    getItem: (key: string) => items.get(key) ?? null,
    setItem: (key: string, value: string) => void items.set(key, value),
    removeItem: (key: string) => void items.delete(key)
  };
}

export function snapshot({ taken = [0, 0, 0], over = false, complete = false, places = [] as number[] }): Snapshot {
  const names = ["You", "Camille", "Luc"];
  const predictions = [40, 60, 50];
  const totals = [5, 9, 2];
  return {
    version: 1,
    tableId: "table",
    kind: "LOCAL",
    you: 0,
    table: {
      id: "table",
      kind: "LOCAL",
      variant: "DIFFERENZLER",
      variantLabel: "Differenzler",
      differenzlerPlayers: 3,
      passAndPlay: false,
      status: "IN_PROGRESS",
      ownerPosition: 0,
      publicTable: false,
      invitationCode: "",
      turnTimerSeconds: 0,
      announcements: false,
      spectatorsAllowed: false,
      allTrumps: false,
      target: 0,
      seats: names.map((name, position) => ({ name, position, ready: true, type: position ? "BOT" : "HUMAN", you: position === 0, connectionState: "CONNECTED" }))
    },
    board: { currentPlayerIndex: 0, roundResult: over ? {} : null },
    match: { northSouth: 0, eastWest: 0, complete, winner: null, target: 0 },
    differenzler: {
      deal: 3,
      deals: 12,
      seats: names.map((_, seat) => ({ prediction: predictions[seat], taken: taken[seat], total: totals[seat], place: places[seat] ?? null }))
    }
  } as unknown as Snapshot;
}
