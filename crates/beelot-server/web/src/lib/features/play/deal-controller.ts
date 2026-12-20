// Deals a game (US-268): one creation in flight per tap, through the request the server already knows. Nothing is stored
// about the request and nothing is sent again unless the player asks.
import type { ApiError, api } from "$lib/api/client";
import type { Access } from "$lib/api/types";
import type { SetupMode } from "$lib/models/routes";
import { createRequest, type Setup } from "$lib/models/setup-form";
import { recordSuccess } from "$lib/models/setup-memory";
import type { Store } from "$lib/storage";

export interface DealState {
  status: "idle" | "dealing" | "done" | "failed" | "invalid";
  /** The server's or the connection's words. Empty for a seat the browser could not keep, which the screen explains. */
  message: string;
  canRetry: boolean;
  /** The game was dealt, but the browser could not remember the choice. */
  notRemembered: boolean;
}

export interface Names {
  seats?: string[];
  playerName?: string;
}

interface Deps {
  createTable: (body: Record<string, unknown>) => ReturnType<typeof api.createTable>;
  storage: Store;
  navigate: (path: string) => unknown;
  setPrivateSession: (access: Access) => boolean;
  onchange: (state: DealState) => void;
}

const IDLE: DealState = { status: "idle", message: "", canRetry: false, notRemembered: false };

export function createDealController({ createTable, storage, navigate, setPrivateSession, onchange }: Deps) {
  let state = IDLE;
  let last: [Setup, SetupMode, Names] | null = null;
  let wait: ReturnType<typeof setTimeout> | undefined;

  function set(next: Partial<DealState>) {
    state = { ...IDLE, ...next };
    onchange(state);
  }

  function failed(error: unknown) {
    const { status, retryAfter, message } = error as ApiError;
    // The server read the request and refused it: the same choices would be refused again.
    if (status && status >= 400 && status < 500 && status !== 429) return set({ status: "invalid", message });
    const held = status === 429 && retryAfter;
    set({ status: "failed", message, canRetry: !held });
    if (held) wait = setTimeout(() => set({ status: "failed", message, canRetry: true }), retryAfter * 1000);
  }

  async function deal(setup: Setup, mode: SetupMode, names: Names = {}): Promise<void> {
    if (state.status === "dealing") return;
    clearTimeout(wait);
    last = [setup, mode, names];
    set({ status: "dealing" });
    try {
      const access = await createTable(createRequest(mode, { ...setup, seats: names.seats ?? ["", "", "", ""], playerName: names.playerName ?? "" }));
      if (!access.stored || (mode === "crew" && !setPrivateSession(access))) return set({ status: "failed", canRetry: true });
      set({ status: "done", notRemembered: !recordSuccess(storage, mode, setup) });
      navigate(mode === "crew" ? `/online/private/table/${access.tableId}` : `/play/bot/bidding/${access.tableId}`);
    } catch (error) {
      failed(error);
    }
  }

  return {
    deal,
    retry: () => (state.canRetry && last ? deal(...last) : Promise.resolve()),
    dispose: () => clearTimeout(wait)
  };
}
