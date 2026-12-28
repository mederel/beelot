<script lang="ts">
  // A seat of the online lobby (US-121, US-270): on the felt, where it will be during the game. A free seat offers "Sit here"; a taken
  // one shows who sits, whether they are ready and whether they are connected.
  import { Bot, Wifi, WifiOff } from "@lucide/svelte";
  import { playerName, t } from "$lib/i18n/i18n.svelte";
  import { settings } from "$lib/stores/settings.svelte";
  import Avatar from "$lib/avatars/Avatar.svelte";
  import type { LobbySeat } from "$lib/models/lobby-model";
  import type { TableGame } from "./game.svelte";

  let { game, seat }: { game: TableGame; seat: LobbySeat } = $props();
  // Teams are told apart by colour as everywhere on the table; Differenzler has none: the viewer against the others.
  const side = $derived(seat.team === null ? (seat.you ? 0 : 1) : seat.position % 2);
</script>

<div class={["seat", { empty: (seat.empty), you: (seat.you) }]}   data-team={side} data-position={seat.position}>
  <small class="team">{seat.team === null ? t("Player {0}", seat.position + 1) : t(seat.team)}</small>
  {#if seat.empty}
    {#if !seat.canSit}<span class="placeholder" aria-hidden="true">?</span>{/if}
    <strong>{t("Empty seat")}</strong>
    {#if seat.canSit}
      <button class="sit" type="button" aria-label={seat.team === null ? t("Sit here, seat {0}", seat.position + 1) : t("Sit here, {0} seat", t(seat.team))} onclick={() => (seat.viaCode ? game.joinAsPlayer() : game.onlineAction({ type: "seat", position: seat.position }))}>{t("Sit here")}</button>
    {/if}
  {:else}
    <Avatar name={seat.name} avatar={seat.avatar ?? (seat.you ? settings.avatar : null)} team={side} size="2.4rem" expression={seat.ready ? "pleased" : "neutral"} />
    <strong>{seat.you ? t("{0} (you)", playerName(seat.name)) : playerName(seat.name)}</strong>
    <span class={["state", { ready: (seat.ready || seat.type === "BOT") }]} >
      {#if seat.type === "BOT"}<Bot size={12} aria-hidden="true" />{t("Ready")}{:else}
        {#if seat.connection === "connected"}<Wifi size={12} aria-hidden="true" />{:else}<WifiOff size={12} aria-hidden="true" />{/if}
        {t(seat.ready ? "Ready" : "Waiting")}<span class="visually-hidden"> · {t(seat.connection === "bot" ? "Bot takeover" : seat.connection === "disconnected" ? "Disconnected" : "Connected")}</span>
      {/if}
    </span>
  {/if}
</div>

<style>
  .seat {
    display: grid;
    justify-items: center;
    gap: 0.15rem;
    width: clamp(6rem, 30vw, 9rem);
    padding: 0.4rem;
    border-radius: 1.1rem;
    text-align: center;
    background: rgb(0 0 0 / 0.3);
    border: 1px solid rgb(255 255 255 / 0.1);
    --team: var(--color-violet-400);
  }
  .seat[data-team="0"] {
    --team: var(--color-honey-400);
  }
  .seat.you {
    border-color: var(--team);
    background: color-mix(in srgb, var(--team) 14%, rgb(0 0 0 / 0.3));
  }
  .seat.empty {
    border-style: dashed;
  }
  .team {
    font-size: 0.65rem;
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--team);
  }
  strong {
    font-size: 0.88rem;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .placeholder {
    display: grid;
    place-items: center;
    width: 2.4rem;
    height: 2.4rem;
    border-radius: 50%;
    color: var(--color-faint);
    border: 1.5px dashed rgb(255 255 255 / 0.2);
  }
  .state {
    display: inline-flex;
    justify-content: center;
    align-items: center;
    gap: 0.25rem;
    font-size: 0.7rem;
    color: var(--color-faint);
  }
  .state.ready {
    color: var(--color-mint-400);
  }
  .sit {
    margin-top: 0.15rem;
    min-height: 2.75rem;
    padding: 0.3rem 0.8rem;
    border-radius: 99px;
    font-size: 0.8rem;
    font-weight: 700;
    color: #1b1203;
    background: var(--color-honey-400);
  }
</style>
