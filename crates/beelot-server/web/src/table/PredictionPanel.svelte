<script lang="ts">
  // Differenzler's prediction (US-222): the card points the player expects to take, from 0 to 157, typed or stepped by
  // one and by ten, then confirmed. It sits inside the auction panel, whose head shows the trump card.
  import { t } from "$lib/i18n/i18n.svelte";
  import { MAX_PREDICTION, stepPrediction, validPrediction } from "$lib/models/differenzler";
  import Button from "$lib/ui/Button.svelte";

  let { disabled, onpredict }: { disabled: boolean; onpredict: (points: number) => void } = $props();
  let typed = $state("");
  const points = $derived(validPrediction(typed));

  function confirm(event: Event) {
    event.preventDefault();
    if (points !== null && !disabled) onpredict(points);
  }
</script>

{#snippet step(by: number)}
  <button type="button" class="step tabular" dir="ltr" data-step={by} {disabled} aria-label={by > 0 ? t("Add {0}", by) : t("Subtract {0}", -by)} onclick={() => (typed = String(stepPrediction(typed, by)))}>
    {by > 0 ? `+${by}` : `−${-by}`}
  </button>
{/snippet}

<form class="prediction" onsubmit={confirm} novalidate>
  <div class="row">
    {@render step(-10)}
    {@render step(-1)}
    <input class="points tabular" dir="ltr" type="text" inputmode="numeric" autocomplete="off" maxlength="3" placeholder="0–{MAX_PREDICTION}" aria-label={t("Your prediction, from 0 to 157")} aria-invalid={typed !== "" && points === null} bind:value={typed} {disabled} />
    {@render step(1)}
    {@render step(10)}
  </div>
  <Button type="submit" block data-predict disabled={disabled || points === null}>{points === null ? t("Predict") : t("Predict {0}", points)}</Button>
</form>

<style>
  .prediction {
    display: grid;
    gap: 0.45rem;
  }
  .row {
    display: grid;
    grid-template-columns: repeat(2, minmax(2.75rem, 1fr)) minmax(0, 1.6fr) repeat(2, minmax(2.75rem, 1fr));
    gap: 0.35rem;
  }
  .step,
  .points {
    padding: 0;
    min-width: 0;
    min-height: clamp(2.75rem, 7dvh, 3.1rem);
    border-radius: 0.8rem;
    font-family: var(--font-display);
    font-weight: 800;
    text-align: center;
    border: 1.5px solid rgb(255 255 255 / 0.12);
  }
  .step {
    font-size: 1rem;
    background: rgb(255 255 255 / 0.08);
    cursor: pointer;
  }
  .step:active:not(:disabled) {
    transform: scale(0.94);
  }
  .points {
    padding: 0;
    width: 100%;
    font-size: 1.4rem;
    color: var(--color-ink);
    background: rgb(0 0 0 / 0.35);
  }
  .points::placeholder {
    font-size: 0.85rem;
  }
  .points[aria-invalid="true"] {
    border-color: var(--color-coral-400);
  }
  .step:focus-visible,
  .points:focus-visible {
    outline: 3px solid var(--color-honey-400);
    outline-offset: 2px;
  }
  :disabled {
    opacity: 0.45;
  }
  /* A short landscape screen: the button sits beside the field, so that it stays in view above the hand. */
  @media (max-height: 640px) and (orientation: landscape) {
    .prediction {
      grid-template-columns: minmax(0, 1fr) auto;
      align-items: center;
    }
    .step,
    .points {
      min-height: 2.75rem;
    }
  }
</style>
