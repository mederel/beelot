// The requests of the page. A request that gets no answer in 12 s is given up, so a bad connection never leaves the game
// waiting; reading is retried after 0.5, 1.5 and 3.5 s before the failure is shown (US-141). A signed-in player's requests
// that change state echo the CSRF token the server sets in a cookie. Errors carry the server's message code (US-170).
import { localized, t } from "$lib/i18n/i18n.svelte";
import { readOnlineResumes, readResume } from "$lib/models/home-status";
import { showConnectionTrouble } from "$lib/stores/connection.svelte";
import { local, readJson, SESSION_KEYS, session, writeJson } from "$lib/storage";
import { fileNameOf } from "$lib/models/download";
import { csrfToken } from "./csrf";
import type { Access, Action, Hint, Snapshot } from "./types";

export class ApiError extends Error {
  status?: number;
  network = false;
  body: any;
  /** The seconds a `429` asks to wait. */
  retryAfter?: number;
  constructor(message: string, { status, network = false, body = {}, retryAfter }: { status?: number; network?: boolean; body?: any; retryAfter?: number } = {}) {
    super(message);
    this.status = status;
    this.network = network;
    this.body = body;
    this.retryAfter = retryAfter;
  }
}

export function withCsrfToken(options: RequestInit = {}): RequestInit {
  const method = (options.method ?? "GET").toUpperCase();
  if (["GET", "HEAD", "OPTIONS"].includes(method)) return options;
  const token = csrfToken(document.cookie);
  if (!token) return options;
  return { ...options, headers: { ...(options.headers as Record<string, string>), "X-XSRF-TOKEN": token } };
}

const REQUEST_TIMEOUT_MS = 12000;
const READ_RETRY_DELAYS = [500, 1500, 3500];

// Set by the table stream: an answer does not clear the note while the live link is still down (US-142).
let streamDropped = () => false;
export function watchStreamDrop(isDropped: () => boolean): void {
  streamDropped = isDropped;
}

// One try of a request: the CSRF echo, the timeout, and the error of a connection that fails. `read` takes what the caller
// needs from the answer, inside the timeout.
async function send<T>(url: string, options: RequestInit, read: (response: Response) => Promise<T>): Promise<{ response: Response; body: T }> {
  const control = new AbortController();
  const timer = window.setTimeout(() => control.abort(), REQUEST_TIMEOUT_MS);
  try {
    const response = await fetch(url, { ...withCsrfToken(options), signal: control.signal });
    return { response, body: await read(response) };
  } catch {
    throw new ApiError(t("The connection is slow or lost."), { network: true });
  } finally {
    window.clearTimeout(timer);
  }
}

async function once<T>(url: string, options: RequestInit): Promise<T> {
  const { response, body } = await send<any>(url, options, (answer) => answer.json().catch(() => ({})));
  if (!response.ok) {
    // A server fault carries its support code (US-292): the operator finds the request in the logs from it.
    const support = typeof body.support === "string" ? ` ${t("Support code")}: ${body.support}` : "";
    const message = (body.code ? localized(body, body.message) : t("Something went wrong. Please try again.")) + support;
    // A gateway or a restarting server answering for the game is a connection problem too.
    const retryAfter = Number(response.headers.get("Retry-After")) || undefined;
    throw new ApiError(message, { status: response.status, network: [502, 503, 504].includes(response.status), body, retryAfter });
  }
  return body as T;
}

// A JSON answer; a status that is not a success is an ApiError with the server's message.
export function apiJson<T = any>(url: string, options: RequestInit = {}): Promise<T> {
  // Only the desktop build (__APP_BUILD__) has a device to answer: the web build leaves that code out.
  const device = __APP_BUILD__ ? deviceCall() : null;
  if (device) return device<T>(url, options);
  return withRetries(options, () => once<T>(url, options));
}

// In the desktop app (apps/shell), the device answers a solo table's calls itself (US-303): the shell's command carries
// the request to beelot-device and returns the JSON the server would send. Any other call needs the server, so it fails
// as a connection problem the screens already show as offline.
type DeviceCall = <T>(url: string, options: RequestInit) => Promise<T>;
type Invoke = (command: string, args: object) => Promise<unknown>;

/// The desktop shell's command bridge, or null in the web build and on a page outside the app.
export function appInvoke(): Invoke | null {
  return (globalThis as { __TAURI__?: { core?: { invoke?: Invoke } } }).__TAURI__?.core?.invoke ?? null;
}

function deviceCall(): DeviceCall | null {
  const invoke = appInvoke();
  if (!invoke) return null;
  return async <T>(url: string, options: RequestInit): Promise<T> => {
    try {
      return (await invoke("table_request", { method: options.method ?? "GET", path: url, body: options.body ?? null })) as T;
    } catch (failure) {
      // A call the device cannot answer goes to the server with this device's session, when there is one (US-314).
      const { status, code } = failure as { status?: number; code?: string };
      if (code === "offline-only" && (await invoke("has_session", {}))) return serverCall<T>(invoke, url, options);
      // The device's message is English: the screens show a connection problem, which they already translate.
      throw new ApiError("", { status, network: code === "offline-only" });
    }
  };
}

// A call to the server made by the desktop shell with the session it holds: the token never reaches the screens. Only a
// JSON body can be sent this way; any other body fails as a connection problem.
async function serverCall<T>(invoke: Invoke, url: string, options: RequestInit): Promise<T> {
  const body = options.body ?? null;
  if (body !== null && typeof body !== "string") throw new ApiError("", { network: true });
  let answer: { status: number; body: string };
  try {
    answer = (await invoke("server_request", { method: options.method ?? "GET", path: url, body })) as { status: number; body: string };
  } catch {
    throw new ApiError(t("The connection is slow or lost."), { network: true });
  }
  let parsed: any = {};
  try {
    parsed = answer.body ? JSON.parse(answer.body) : {};
  } catch {
    parsed = {};
  }
  if (answer.status >= 400) {
    const message = parsed.code ? localized(parsed, parsed.message) : t("Something went wrong. Please try again.");
    throw new ApiError(message, { status: answer.status, network: [502, 503, 504].includes(answer.status), body: parsed });
  }
  return parsed as T;
}

// The answer itself, whatever its status, for a download or a call whose status the caller reads (export, delete, sign-out,
// the passkey ceremony). Only a connection that fails is an ApiError.
export function apiResponse(url: string, options: RequestInit = {}): Promise<Response> {
  return withRetries(options, async () => (await send(url, options, async () => undefined)).response);
}

// A read is retried when the connection fails; the connection note follows the result.
async function withRetries<T>(options: RequestInit, attemptRequest: () => Promise<T>): Promise<T> {
  const readOnly = (options.method ?? "GET").toUpperCase() === "GET";
  for (let attempt = 0; ; attempt += 1) {
    try {
      const body = await attemptRequest();
      if (!streamDropped()) showConnectionTrouble(false);
      return body;
    } catch (error) {
      const failure = error as ApiError;
      if (failure.network) showConnectionTrouble(true);
      if (!failure.network || !readOnly || attempt >= READ_RETRY_DELAYS.length) throw failure;
      await new Promise((resolve) => window.setTimeout(resolve, READ_RETRY_DELAYS[attempt]));
    }
  }
}

export const jsonBody = (value: unknown): RequestInit => ({ headers: { "Content-Type": "application/json" }, body: JSON.stringify(value) });

// ---------------------------------------------------------------- tables
// The player token of each table this tab created or joined is kept for the tab only; a solo match (US-122) and an
// online seat (US-145) are also remembered on the device to be resumed.
const TABLE_TOKENS_KEY = SESSION_KEYS.tableTokens;
export const PRIVATE_SESSION_KEY = SESSION_KEYS.privateTableSession;

const isRecord = (value: unknown): value is Record<string, any> => typeof value === "object" && value !== null && !Array.isArray(value);

export function tableTokens(): Record<string, string> {
  return readJson(session, TABLE_TOKENS_KEY, {}, isRecord);
}

export function tableToken(tableId: string): string | null {
  const resume = readResume(local);
  return (
    tableTokens()[tableId] ??
    (resume?.tableId === tableId ? resume.playerToken : null) ??
    readOnlineResumes(local).find((record) => record.tableId === tableId)?.playerToken ??
    null
  );
}

function saveTableSession({ tableId, playerToken }: Access): boolean {
  const tokens = tableTokens();
  tokens[tableId] = playerToken;
  return writeJson(session, TABLE_TOKENS_KEY, tokens);
}

export function forgetTableSession(tableId: string): void {
  const tokens = tableTokens();
  delete tokens[tableId];
  writeJson(session, TABLE_TOKENS_KEY, tokens);
}

export function getPrivateSession(): Access | null {
  return readJson(session, PRIVATE_SESSION_KEY, null, isRecord) as Access | null;
}

export function setPrivateSession(access: Access | null): boolean {
  if (access) return writeJson(session, PRIVATE_SESSION_KEY, { tableId: access.tableId, playerToken: access.playerToken });
  return session.removeItem(PRIVATE_SESSION_KEY) === true;
}

export function tableRequest(method: string, value?: unknown, tableId?: string): RequestInit {
  const token = tableId ? tableToken(tableId) : null;
  return {
    method,
    headers: {
      ...(value === undefined ? {} : { "Content-Type": "application/json" }),
      ...(token ? { Authorization: `Bearer ${token}` } : {})
    },
    body: value === undefined ? undefined : JSON.stringify(value)
  };
}

// The newest snapshot of each table, from the API's answers and the table's event stream.
export const latestSnapshots = new Map<string, Snapshot>();

export function rememberSnapshot(snapshot: Snapshot): Snapshot {
  const known = latestSnapshots.get(snapshot.tableId);
  if (!known || known.version <= snapshot.version) latestSnapshots.set(snapshot.tableId, snapshot);
  return snapshot;
}

// `stored` says whether the seat's token was kept: without it the table cannot be reached again.
async function access(url: string, body?: unknown): Promise<Access & { stored: boolean }> {
  const granted = await apiJson<Access>(url, tableRequest("POST", body));
  return { ...granted, stored: saveTableSession(granted) };
}

export const api = {
  createTable: (body: Record<string, unknown>) => access("/api/tables", body),
  join: (code: string, playerName: string) => access("/api/tables/join", { code, playerName }),
  watch: (code: string) => access("/api/tables/watch", { code }),
  quickMatch: (variant: string, playerName: string) => access("/api/matchmaking/quick-match", { variant, playerName }),
  startDaily: () => access("/api/daily"),
  // A coached tutorial table (US-199): a lesson, or the free game without an id.
  createTutorial: (lesson?: string) => access("/api/tutorial/tables", lesson ? { lesson } : {}),
  async table(tableId: string): Promise<Snapshot> {
    return rememberSnapshot(await apiJson<Snapshot>(`/api/tables/${tableId}`, tableRequest("GET", undefined, tableId)));
  },
  hint: (tableId: string) => apiJson<Hint>(`/api/tables/${tableId}/hint`, tableRequest("GET", undefined, tableId)),
  explanations: (tableId: string) => apiJson<any[]>(`/api/tables/${tableId}/explanations`, tableRequest("GET", undefined, tableId)),
  // The mistakes the Relaxed bots made in the finished round (US-240).
  mistakes: (tableId: string) => apiJson<any[]>(`/api/tables/${tableId}/mistakes`, tableRequest("GET", undefined, tableId)),
  // A finished round shared by a link (US-234): the link's token, the hand it opens and the "what if" of one of its cards.
  shareHand: (tableId: string) => apiJson<{ token: string; path: string }>(`/api/tables/${tableId}/share-hand`, tableRequest("POST", {}, tableId)),
  sharedHand: (token: string) => apiJson<any>(`/api/hands/${token}`),
  whatIf: (token: string, body: { trick: number; position: number; card: string }) => apiJson<any>(`/api/hands/${token}/what-if`, tableRequest("POST", body)),
  // The cards of a round of one's own finished match (US-276), and another card tried in it.
  matchRound: (matchId: string, round: number) => apiJson<any>(`/api/matches/${matchId}/rounds/${round}`),
  matchWhatIf: (matchId: string, round: number, body: { trick: number; position: number; card: string }) =>
    apiJson<any>(`/api/matches/${matchId}/rounds/${round}/what-if`, tableRequest("POST", body)),
  // Everything about a table as one file, for debugging it offline (US-262): the file and the name the server gives it.
  async debugFile(tableId: string): Promise<{ blob: Blob; name: string }> {
    const response = await apiResponse(`/api/tables/${tableId}/debug-file`, tableRequest("GET", undefined, tableId));
    if (!response.ok) throw new ApiError(t("The game file could not be downloaded. Please try again."), { status: response.status });
    return { blob: await response.blob(), name: fileNameOf(response.headers.get("Content-Disposition")) };
  },
  analysis: (tableId: string) => apiJson<any>(`/api/tables/${tableId}/analysis`, tableRequest("GET", undefined, tableId)),
  streamTicket: (tableId: string) => apiJson<{ ticket: string }>(`/api/tables/${tableId}/stream-ticket`, tableRequest("POST", undefined, tableId)),
  async act(tableId: string, action: Action): Promise<Snapshot> {
    const known = latestSnapshots.get(tableId)?.version ?? -1;
    try {
      return rememberSnapshot(await apiJson<Snapshot>(`/api/tables/${tableId}/actions`, tableRequest("POST", action, tableId)));
    } catch (error) {
      if (!(error as ApiError).network) throw error;
      // No answer: the move may still have arrived. A newer table than the one known means it did (US-141).
      const fresh = await api.table(tableId).catch(() => null);
      if (fresh && fresh.version > known) return fresh;
      throw error;
    }
  }
};

export async function currentSnapshot(tableId: string): Promise<Snapshot> {
  return latestSnapshots.get(tableId) ?? api.table(tableId);
}
