// The number of players online on the home page (US-247): the server's count of the humans connected to a table, or
// null when there is nothing trustworthy to show, so that the page shows nothing rather than a wrong number.

/** How often the home page asks again, in milliseconds. The server keeps its own answer for a few seconds. */
export const ONLINE_REFRESH_MS = 30_000;

export function playersOnline(body: unknown): number | null {
  const online = (body as { online?: unknown } | null)?.online;
  return typeof online === "number" && Number.isSafeInteger(online) && online >= 0 ? online : null;
}
