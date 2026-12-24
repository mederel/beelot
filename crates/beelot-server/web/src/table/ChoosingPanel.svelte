<script lang="ts">
  // Schieber's choice (US-220): the four suits, Obenabe and Undenufe, each with what it multiplies the scores by when the
  // table plays the multipliers, and Schieben, which pushes the choice to the partner, for forehand only.
  import { suitName, t } from "$lib/i18n/i18n.svelte";
  import type { AuctionSheetModel } from "$lib/models/auction-sheet";
  import Suit from "$lib/cards/Suit.svelte";

  let { model, disabled, hinted = null, onchoose, onschieben }: { model: AuctionSheetModel; disabled: boolean; hinted?: string | null; onchoose: (trump: string) => void; onschieben: () => void } = $props();

  const word = (mode: string) => (mode === "NO_TRUMPS" ? "Obenabe" : mode === "BOTTOM_UP" ? "Undenufe" : suitName(mode));
  const isWord = (mode: string) => mode === "NO_TRUMPS" || mode === "BOTTOM_UP";
</script>

<div class="modes" role="group" aria-label={t("Trump suit")}>
  {#each model.suits as item (item.suit)}
    <button type="button" class={["mode", { wide: (isWord(item.suit)), hinted: (hinted === item.suit) }]}   data-choice={item.suit} disabled={item.disabled || disabled} onclick={() => onchoose(item.suit)}>
      {#if !isWord(item.suit)}<Suit suit={item.suit} />{/if}
      <span>{word(item.suit)}</span>
      {#if item.multiplier}<small data-multiplier>×{item.multiplier}</small>{/if}
    </button>
  {/each}
</div>
{#if model.schieben.shown}
  <button type="button" class="schieben" data-choice="schieben" disabled={model.schieben.disabled || disabled} onclick={onschieben}>{t("Push to your partner")}</button>
{/if}

<style>
  .modes {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 0.4rem;
  }
  .mode,
  .schieben {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.15rem;
    min-height: 2.9rem;
    padding: 0.35rem 0.25rem;
    border-radius: 0.9rem;
    border: 1px solid rgb(255 255 255 / 0.16);
    background: rgb(255 255 255 / 0.08);
    color: var(--color-ink-on-dark, #fff);
    font-weight: 800;
    font-size: 0.85rem;
    cursor: pointer;
  }
  .mode.wide {
    grid-column: span 2;
  }
  .mode :global(.suit) {
    width: 1.4rem;
    height: 1.4rem;
  }
  .mode span {
    overflow-wrap: anywhere;
  }
  .mode small {
    font-size: 0.72rem;
    font-weight: 700;
    opacity: 0.85;
  }
  .mode.hinted {
    box-shadow: 0 0 0 2px var(--color-honey-500);
  }
  .schieben {
    width: 100%;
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
