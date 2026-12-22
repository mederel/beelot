<script lang="ts">
  // One round of a finished match, replayed for a player of the match (US-276).
  import { onMount } from "svelte";
  import { api, type ApiError } from "$lib/api/client";
  import { playerName, t } from "$lib/i18n/i18n.svelte";
  import type { SharedHand } from "$lib/models/hand-replay";
  import Button from "$lib/ui/Button.svelte";
  import HandStepper from "./HandStepper.svelte";

  let { matchId, round }: { matchId: string; round: number } = $props();

  let cards = $state<any>(null);
  let failure = $state<"offline" | "gone" | "error" | null>(null);

  async function load() {
    failure = null;
    try {
      cards = await api.matchRound(matchId, round);
    } catch (error) {
      const failed = error as ApiError;
      failure = failed.status === 404 ? "gone" : failed.network ? "offline" : "error";
    }
  }
  onMount(load);

  const hand = $derived<SharedHand | null>(cards ? { trump: cards.trump, declarer: cards.declarer, tricks: cards.tricks, players: cards.players.length } : null);
</script>

{#if failure === "gone"}
  <p role="alert">{t("The cards of this round are no longer kept.")}</p>
{:else if failure}
  <p role="alert">{failure === "offline" ? t("You are offline. Your matches and statistics need a connection.") : t("Something went wrong. Please try again.")}</p>
  <Button variant="secondary" size="sm" onclick={load}>{t("Retry")}</Button>
{:else if hand}
  <HandStepper {hand} seatNames={cards.players.map(playerName)} whatIf={cards.whatIf ? (body) => api.matchWhatIf(matchId, round, body) : undefined} />
{:else}
  <p role="status">{t("Loading the round.")}</p>
{/if}
