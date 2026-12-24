<script lang="ts">
  // Differenzler's results (US-222): after a deal, each player's prediction, points, penalty and total; at the end of
  // the match, the players from first to last.
  import { formatNumber, playerName, t } from "$lib/i18n/i18n.svelte";
  import { rankedRows, type DifferenzlerRow } from "$lib/models/differenzler";

  let { rows, final = false }: { rows: DifferenzlerRow[]; final?: boolean } = $props();
  const shown = (value: number | null) => (value === null ? "—" : formatNumber(value));
</script>

<table class="results tabular">
  <thead>
    <tr>
      {#if final}
        <th scope="col">{t("Place")}</th>
        <th scope="col" class="name">{t("Player")}</th>
      {:else}
        <th scope="col" class="name">{t("Player")}</th>
        <th scope="col">{t("Predicted")}</th>
        <th scope="col">{t("Taken")}</th>
        <th scope="col">{t("Penalty")}</th>
      {/if}
      <th scope="col">{t("Total")}</th>
    </tr>
  </thead>
  <tbody>
    {#each final ? rankedRows(rows) : rows as row (row.seat)}
      <tr class={[{ mine: (row.mine) }]}>
        {#if final}
          <td>{shown(row.place)}</td>
          <th scope="row" class="name">{playerName(row.name)}</th>
        {:else}
          <th scope="row" class="name">{playerName(row.name)}</th>
          <td>{shown(row.prediction)}</td>
          <td>{shown(row.taken)}</td>
          <td>{shown(row.penalty)}</td>
        {/if}
        <td><strong>{formatNumber(row.total)}</strong></td>
      </tr>
    {/each}
  </tbody>
</table>

<style>
  .results {
    width: 100%;
    table-layout: auto;
    border-collapse: collapse;
    font-size: 0.82rem;
  }
  th,
  td {
    padding: 0.35rem 0.2rem;
    text-align: center;
    overflow-wrap: anywhere;
  }
  thead th {
    font-size: 0.62rem;
    font-weight: 700;
    text-transform: uppercase;
    color: var(--color-faint);
  }
  tbody tr {
    border-top: 1px solid rgb(255 255 255 / 0.08);
  }
  .name {
    text-align: start;
  }
  .mine {
    color: var(--color-honey-300);
    background: rgb(255 194 46 / 0.1);
  }
  /* A short landscape screen: four rows and the next deal's button fit under the title. */
  @media (max-height: 640px) and (orientation: landscape) {
    th,
    td {
      padding-block: 0.05rem;
    }
  }
</style>
