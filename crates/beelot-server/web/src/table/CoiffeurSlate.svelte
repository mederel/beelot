<script lang="ts">
  // Coiffeur's slate (US-221): a row a cell with its multiplier, each team's score in it or a dash while it is open,
  // the cell the last deal filled marked, and the totals. It fits a 375-pixel-wide phone with scores up to 2,570.
  import type { CoiffeurCell, CoiffeurSlate } from "$lib/api/types";
  import Suit from "$lib/cards/Suit.svelte";
  import { formatNumber, suitName, t } from "$lib/i18n/i18n.svelte";
  import { coiffeurCellLabel, isSuitCell } from "$lib/models/coiffeur";
  import { slateRows } from "$lib/models/coiffeur-slate";

  let { slate, last = null, teams }: { slate: CoiffeurSlate; last?: { team: 0 | 1; cell: CoiffeurCell } | null; teams: [string, string] } = $props();

  const rows = $derived(slateRows(slate, last));
  const score = (value: number | null) => (value === null ? "–" : formatNumber(value));
</script>

<table class="slate">
  <thead>
    <tr>
      <th scope="col">{t("Contract")}</th>
      <th scope="col" class="team">{teams[0]}</th>
      <th scope="col" class="team">{teams[1]}</th>
    </tr>
  </thead>
  <tbody>
    {#each rows as row (row.cell)}
      <tr>
        <th scope="row">
          <span class="name">
            {#if isSuitCell(row.cell)}<Suit suit={row.cell} />{/if}
            {isSuitCell(row.cell) ? suitName(row.cell) : t(coiffeurCellLabel(row.cell))}
          </span>
          <small>×{row.multiplier}</small>
        </th>
        {#each row.scores as value, team (team)}
          <td class={[{ open: (value === null) }]} data-just={row.just === team ? "" : undefined}>{score(value)}</td>
        {/each}
      </tr>
    {/each}
  </tbody>
  <tfoot>
    <tr>
      <th scope="row">{t("Total")}</th>
      <td>{formatNumber(slate.totals[0])}</td>
      <td>{formatNumber(slate.totals[1])}</td>
    </tr>
  </tfoot>
</table>

<style>
  .slate {
    width: 100%;
    border-collapse: collapse;
    font-variant-numeric: tabular-nums;
    font-size: 0.9rem;
    table-layout: fixed;
  }
  th,
  td {
    padding: 0.3rem 0.4rem;
    border-bottom: 1px solid rgb(127 127 127 / 0.25);
  }
  th {
    text-align: start;
  }
  /* In the round result the slate scrolls: the teams' names stay above their columns. */
  thead th {
    position: sticky;
    top: 0;
    z-index: 1;
    background: rgb(28 25 58);
  }
  th.team,
  td {
    text-align: end;
    width: 30%;
    overflow-wrap: anywhere;
  }
  th[scope="row"] {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.3rem;
  }
  .name {
    display: inline-flex;
    align-items: center;
    gap: 0.25rem;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .name :global(.suit) {
    width: 1rem;
    height: 1rem;
    flex: none;
  }
  small {
    opacity: 0.75;
    font-weight: 700;
  }
  td.open {
    opacity: 0.55;
  }
  td[data-just] {
    font-weight: 800;
    background: rgb(255 196 0 / 0.22);
  }
  tfoot th,
  tfoot td {
    font-weight: 800;
    border-bottom: none;
  }
</style>
