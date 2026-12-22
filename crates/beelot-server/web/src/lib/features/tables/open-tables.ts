// The open tables of this tab (US-273): the snapshots of the tables its tokens name, and the Forget that
// gives one up.
import { api, forgetTableSession, getPrivateSession, setPrivateSession, tableTokens } from "$lib/api/client";
import { forgetOnlineResume } from "$lib/models/home-status";
import { openTables, type OpenTable } from "$lib/models/small";
import { local } from "$lib/storage";

// The tables this tab still holds a token for that are waiting or in play; a table that no longer answers
// is left out rather than shown as an error.
export async function loadOpenTables(): Promise<OpenTable[]> {
  const snapshots = await Promise.all(Object.keys(tableTokens()).map((id) => api.table(id).catch(() => null)));
  return openTables(snapshots);
}

// Forget gives the seat up when this tab holds one (a bot takes it over, as when leaving), then removes
// every record of the table from this browser: the tab's token, the device's resume record and the
// private-session pointer.
export async function forgetOpenTable(table: OpenTable): Promise<void> {
  await api.act(table.id, { type: "leave" }).catch(() => {});
  forgetTableSession(table.id);
  forgetOnlineResume(local, table.id);
  if (getPrivateSession()?.tableId === table.id) setPrivateSession(null);
}
