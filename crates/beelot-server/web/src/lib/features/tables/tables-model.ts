// The choices of the Tables page (US-273), with no DOM and no translation: the address of a panel, the
// minutes of a leaver wait and the shape of an invitation code.
import { normalizeCode } from "$lib/models/small";
import type { TablesPanel } from "$lib/models/routes";

// The address that opens a panel: Find game is the default of /tables, the others name themselves in the query.
export function panelPath(panel: TablesPanel): string {
  return panel === "find" ? "/tables" : `/tables?panel=${panel}`;
}

// The minutes a public leaver wait asks for, from a failed request's body; null when the failure is not a
// leaver wait or carries no usable minutes.
export function leaverWaitMinutes(body: unknown): number | null {
  const coded = body as { code?: unknown; params?: { minutes?: unknown } } | null;
  if (coded?.code !== "leaver-wait") return null;
  const minutes = Number(coded.params?.minutes);
  return Number.isSafeInteger(minutes) && minutes > 0 ? minutes : null;
}

// Whether an invitation code has the six letters and digits a table's code has.
export function validJoinCode(code: string): boolean {
  return normalizeCode(code).length === 6;
}
