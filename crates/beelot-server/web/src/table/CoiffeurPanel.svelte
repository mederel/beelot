<script lang="ts">
  // Coiffeur's choice (US-221): the ten cells of the chooser's slate with their multipliers, those played already
  // disabled, then Schieben for forehand. Slalom and Gustav ask which order they start with, a joker the contract it
  // plays, in a second step that replaces the cells.
  import type { CoiffeurCell, CoiffeurChoice, CoiffeurPlay } from "$lib/api/types";
  import Suit from "$lib/cards/Suit.svelte";
  import { suitName, t } from "$lib/i18n/i18n.svelte";
  import type { AuctionSheetModel } from "$lib/models/auction-sheet";
  import { coiffeurCellLabel, coiffeurPlayCode, coiffeurPlayLabel, coiffeurPlays, isSuitCell } from "$lib/models/coiffeur";

  let { model, disabled, onchoose, onschieben }: { model: AuctionSheetModel; disabled: boolean; onchoose: (choice: CoiffeurChoice) => void; onschieben: () => void } = $props();

  let asking = $state<CoiffeurCell | null>(null);
  const plays = $derived(asking ? coiffeurPlays(asking) : []);
  const cellName = (cell: CoiffeurCell) => (isSuitCell(cell) ? suitName(cell) : t(coiffeurCellLabel(cell)));
  const playName = (play: CoiffeurPlay) => (play.kind === "SUIT" ? suitName(play.suit) : t(coiffeurPlayLabel(coiffeurPlayCode(play))));

  function pick(cell: CoiffeurCell) {
    const options = coiffeurPlays(cell);
    if (options.length === 1) onchoose({ cell, play: options[0] });
    else asking = cell;
  }
</script>

{#if asking}
  <p class="step">{t("{0}: what do you play?", cellName(asking))}</p>
  <div class="cells" role="group" aria-label={cellName(asking)}>
    {#each plays as play (coiffeurPlayCode(play))}
      <button type="button" class="cell play" data-choice={coiffeurPlayCode(play)} data-play {disabled} onclick={() => onchoose({ cell: asking!, play })}>
        {#if play.kind === "SUIT"}<Suit suit={play.suit} />{/if}
        <span>{playName(play)}</span>
      </button>
    {/each}
  </div>
  <button type="button" class="back" data-choice="back" onclick={() => (asking = null)}>{t("Back")}</button>
{:else}
  <div class="cells" role="group" aria-label={t("Your slate")}>
    {#each model.coiffeur ?? [] as item (item.cell)}
      <button type="button" class={["cell", { filled: (item.filled) }]}  data-choice={item.cell} disabled={item.disabled || disabled} onclick={() => pick(item.cell)}>
        {#if isSuitCell(item.cell)}<Suit suit={item.cell} />{/if}
        <span>{cellName(item.cell)}</span>
        <small data-multiplier>×{item.multiplier}</small>
      </button>
    {/each}
  </div>
  {#if model.schieben.shown}
    <button type="button" class="schieben" data-choice="schieben" disabled={model.schieben.disabled || disabled} onclick={onschieben}>{t("Push to your partner")}</button>
  {/if}
{/if}

<style>
  .cells {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 0.4rem;
  }
  .step {
    margin: 0 0 0.4rem;
    font-weight: 700;
    text-align: center;
    overflow-wrap: anywhere;
  }
  .cell,
  .schieben,
  .back {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.15rem;
    min-height: 2.9rem;
    min-width: 0;
    padding: 0.35rem 0.25rem;
    border-radius: 0.9rem;
    border: 1px solid rgb(255 255 255 / 0.16);
    background: rgb(255 255 255 / 0.08);
    color: var(--color-ink-on-dark, #fff);
    font-weight: 800;
    font-size: 0.85rem;
    cursor: pointer;
  }
  /* The second step's plays: up to ten (a joker's), in rows of four, as low as a touch target allows. */
  .cell.play {
    min-height: 2.75rem;
    padding: 0.25rem;
    font-size: 0.78rem;
    line-height: 1.15;
  }
  .cell :global(.suit) {
    width: 1.3rem;
    height: 1.3rem;
  }
  .cell span {
    overflow-wrap: anywhere;
    text-align: center;
  }
  .cell small {
    font-size: 0.72rem;
    font-weight: 700;
    opacity: 0.85;
  }
  .cell.filled {
    text-decoration: line-through;
  }
  .schieben,
  .back {
    width: 100%;
    margin-top: 0.4rem;
    background: rgb(255 255 255 / 0.14);
  }
  button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  button:focus-visible {
    outline: 2px solid var(--color-honey-500);
    outline-offset: 2px;
  }
</style>
