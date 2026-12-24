<script lang="ts">
  // Differenzler's scores in the table's header (US-222): the deal of the twelve, and for each player the points taken
  // against the prediction and the penalty points so far. The deal's line names the trump: nobody takes a contract here, so
  // no badge at a seat shows it.
  import { formatNumber, playerName, suitName, t } from "$lib/i18n/i18n.svelte";
  import type { DifferenzlerRow } from "$lib/models/differenzler";
  import SuitText from "$lib/ui/SuitText.svelte";

  let { rows, deal, deals, trump = null }: { rows: DifferenzlerRow[]; deal: number; deals: number; trump?: string | null } = $props();
  const shown = (value: number | null) => (value === null ? "—" : formatNumber(value));
  const suit = $derived(trump?.toUpperCase() ?? "");
</script>

<div class="scores" role="group" aria-label={t("Score")}>
  <p class="deal tabular">{t("Deal {0} of {1}", deal, deals)}{#if suit}&nbsp;· <span class="trump"><SuitText text={suitName(suit)} /></span>{/if}</p>
  <ul>
    {#each rows as row (row.seat)}
      <li data-player class={[{ mine: (row.mine) }]} aria-label={t("{0}: {1} taken, {2} predicted, {3} penalty points", playerName(row.name), row.taken, row.prediction ?? "—", row.total)}>
        <span class="name" data-name>{playerName(row.name)}</span>
        <span class="taken tabular" data-taken>{shown(row.taken)} / {shown(row.prediction)}</span>
        <strong class="tabular" data-total>{formatNumber(row.total)}</strong>
      </li>
    {/each}
  </ul>
</div>

<style>
  .scores {
    display: grid;
    gap: 0.2rem;
    min-width: 0;
  }
  .deal {
    font-size: 0.68rem;
    font-weight: 700;
    text-align: center;
    color: var(--color-faint);
  }
  .trump {
    color: var(--color-ink);
  }
  ul {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(0, 1fr);
    gap: 0.25rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    justify-items: center;
    min-width: 0;
    padding: 0.2rem 0.15rem;
    border-radius: 0.7rem;
    background: rgb(255 255 255 / 0.06);
    border: 1px solid rgb(255 255 255 / 0.08);
    --team: var(--color-violet-400);
  }
  li.mine {
    --team: var(--color-honey-400);
    background: rgb(255 194 46 / 0.1);
    border-color: rgb(255 194 46 / 0.35);
  }
  .name {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 0.65rem;
    font-weight: 700;
    color: var(--team);
  }
  .taken {
    font-size: 0.68rem;
    font-weight: 600;
    color: var(--color-muted);
    white-space: nowrap;
  }
  strong {
    font-family: var(--font-display);
    font-size: 1rem;
    font-weight: 800;
    line-height: 1.1;
  }
  /* Wide enough for the points and the total side by side: the header stays as low as the teams' scores, which the table's
     height is shared out for. */
  @media (min-width: 37.5rem) {
    li {
      grid-template-columns: minmax(0, auto) auto;
      justify-content: center;
      align-items: baseline;
      column-gap: 0.45rem;
    }
    .name {
      grid-column: 1 / -1;
    }
  }
  /* A phone on its side (US-263): the deal's line stands beside the players' cards, so that the header stays one bar of 44 px. */
  @media (max-height: 640px) and (orientation: landscape) {
    .scores {
      grid-auto-flow: column;
      align-items: center;
      gap: 0.5rem;
    }
    .deal {
      max-width: 5.5rem;
      text-align: start;
    }
  }
</style>
