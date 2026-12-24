<script lang="ts">
  // The leaderboard (US-069): the top 50 of a variant with the viewer's own place, and the daily deal's board (US-150).
  import { Crown, CalendarDays } from "@lucide/svelte";
  import { onMount } from "svelte";
  import { apiJson, type ApiError } from "$lib/api/client";
  import type { Variant } from "$lib/api/types";
  import { VARIANT_CATALOG } from "$lib/models/variant-catalog";
  import Button from "$lib/ui/Button.svelte";
  import { formatNumber, t } from "$lib/i18n/i18n.svelte";
  import { isMineListed, mineNote } from "$lib/models/small";
  import Segmented from "$lib/ui/Segmented.svelte";
  import ProgressTabs from "./ProgressTabs.svelte";

  // Differenzler is played by everyone for themselves and no match of it is rated: it has no ranking.
  const variants = VARIANT_CATALOG.filter((entry) => entry.variant !== "DIFFERENZLER");
  let variant = $state<Variant>("CLASSIC");
  // "all" is the all-time ranking; a season's name (`2026-Q4`) is that season's (US-230).
  let ranking = $state("all");
  let board = $state<any>(null);
  let failed = $state(false);
  let offline = $state(false);
  let loading = $state(true);
  // Only the answer to the latest choice is shown: a slower, older one is dropped.
  let asked = 0;

  async function loadBoard() {
    const request = ++asked;
    failed = false;
    offline = false;
    loading = true;
    try {
      const answer = await apiJson(`/api/leaderboard?variant=${variant}${ranking === "all" ? "" : `&season=${ranking}`}`);
      if (request !== asked) return;
      board = answer;
      failed = !answer;
    } catch (error) {
      if (request !== asked) return;
      board = null;
      failed = true;
      offline = (error as ApiError).network === true;
    }
    loading = false;
  }

  onMount(() => {
    loadBoard();
  });

  const rankingOptions = $derived([
    { value: "all", label: t("All time") },
    ...(board?.seasons ?? []).map((season: { id: string; current: boolean }) => ({ value: season.id, label: season.current ? t("{0} (current season)", season.id) : season.id })),
  ]);
  const note = $derived(board ? mineNote(board.mine, board.minMatches) : null);
</script>

<div class="page board">
  <header class="head">
    <ProgressTabs current="leaderboard" />
    <p class="eyebrow">{t("Compare yourself")}</p>
    <h1 class="page-title">{t("Rankings")}</h1>
  </header>

  <Segmented name="board-variant" label={t("Variant")} bind:value={variant} onchange={loadBoard} options={variants.map((entry) => ({ value: entry.variant, label: t(entry.name) }))} />

  {#if board?.seasons}
    <Segmented name="board-ranking" label={t("Ranking")} size="sm" bind:value={ranking} onchange={loadBoard} options={rankingOptions} />
  {/if}

  {#if note}<p class="mine" role="status">{t(note.text, ...note.values.map((value) => formatNumber(value)))}</p>{/if}
  {#if failed}
    <p class="muted" role="alert">{offline ? t("You are offline. The rankings need a connection.") : t("Something went wrong. Please try again.")}</p>
    <Button variant="secondary" size="sm" onclick={loadBoard}>{t("Retry")}</Button>
  {:else if loading && !board}
    <p class="muted" role="status">{t("Loading the rankings.")}</p>
  {:else if board && board.rows.length === 0}
    <p class="muted">{t("Nobody is listed yet. Players appear after ten rated matches in public games.")}</p>
  {:else if board}
    <ol class="ranks glass">
      {#each board.rows as row (row.rank)}
        {const mine = $derived(isMineListed(board.rows, board.mine) && row.rank === board.mine.rank)}
        <li class={[{ mine, podium: (row.rank <= 3) }]}  data-rank={row.rank}>
          <span class="rank tabular">{#if row.rank === 1}<Crown size={18} aria-hidden="true" />{:else}{formatNumber(row.rank)}{/if}</span>
          <span class="name">{row.name}</span>
          <span class="rating tabular">{formatNumber(row.rating)}</span>
          <small class="tabular">{t("{0} matches", formatNumber(row.matches))}</small>
        </li>
      {/each}
    </ol>
  {/if}
  <p class="note">{t("Differenzler is never rated: it has no ranking.")}</p>
  <p class="note">{t("The top 50 players of the variant, rated with Glicko-2 from public matches with every seat held by a human (four players, or two in Klaberjass). Players need at least ten rated matches to be listed.")}</p>
  {#if board?.season}<p class="note">{t("A season is a calendar quarter (UTC): ratings start afresh on 1 January, 1 April, 1 July and 1 October, from the matches that ended in it.")}</p>{/if}

  <a class="daily-link glass" href="/daily">
    <CalendarDays size={20} aria-hidden="true" />
    <span>{t("Daily deal: see today's board")}</span>
  </a>
</div>

<style>
  .board {
    display: grid;
    gap: 1rem;
  }
  .head {
    display: grid;
    gap: 0.6rem;
    justify-items: start;
  }
  .muted {
    color: var(--color-muted);
  }
  .mine {
    padding: 0.7rem 1rem;
    border-radius: 1rem;
    color: var(--text-honey-pale);
    background: rgb(var(--amber-rgb) / 0.1);
    border: 1px solid rgb(var(--amber-rgb) / 0.25);
    font-weight: 600;
  }
  .ranks {
    list-style: none;
    padding: 0.4rem;
    border-radius: 1.5rem;
  }
  .ranks li {
    display: grid;
    grid-template-columns: 2.5rem 1fr auto;
    grid-template-rows: auto auto;
    align-items: center;
    column-gap: 0.75rem;
    padding: 0.7rem 0.75rem;
    border-radius: 1rem;
  }
  .ranks li + li {
    border-top: 1px solid rgb(var(--tint) / 0.05);
  }
  .ranks li.mine {
    background: rgb(var(--honey-rgb) / 0.12);
    box-shadow: inset 0 0 0 1px rgb(var(--honey-rgb) / 0.4);
  }
  .rank {
    grid-row: span 2;
    display: grid;
    place-items: center;
    width: 2.25rem;
    height: 2.25rem;
    border-radius: 0.75rem;
    font-weight: 750;
    background: rgb(var(--tint) / 0.06);
  }
  .podium .rank {
    color: #1b1203;
    background: linear-gradient(140deg, var(--color-honey-300), var(--color-honey-600));
  }
  [data-rank="2"] .rank {
    background: linear-gradient(140deg, #f0f0f6, #a9a9bd);
  }
  [data-rank="3"] .rank {
    background: linear-gradient(140deg, #f5c9a1, #b8743d);
  }
  .name {
    font-weight: 650;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .rating {
    grid-row: span 2;
    font-family: var(--font-display);
    font-weight: 750;
    font-size: 1.15rem;
  }
  .ranks small {
    color: var(--color-faint);
  }
  .note {
    color: var(--color-faint);
    font-size: 0.82rem;
  }
  .daily-link {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    padding: 1rem 1.25rem;
    border-radius: 1.5rem;
    font-weight: 650;
  }
</style>
