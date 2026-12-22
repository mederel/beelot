<script lang="ts">
  // One variant's rules (US-123, US-275): the order of its cards, then its sections. The table's help puts the section on
  // which card may be played first.
  import type { Variant } from "$lib/api/types";
  import PlayingCard from "$lib/cards/PlayingCard.svelte";
  import { rankLabel, t } from "$lib/i18n/i18n.svelte";
  import { catalogOf } from "$lib/models/variant-catalog";
  import { rulesOf } from "./rules-content";

  let { variant, playFirst = false }: { variant: Variant; playFirst?: boolean } = $props();

  const rules = $derived(rulesOf(variant));
  const sections = $derived(playFirst ? [...rules.sections].sort((a, b) => Number(b.play ?? false) - Number(a.play ?? false)) : rules.sections);
  // Trumps are shown in hearts, the other suits in spades, so that the two rows differ at a glance.
  const suitOf = (label: string) => (label === "Trump" || label === "All trumps" ? "HEARTS" : "SPADES");
</script>

<article class="rules" data-variant={catalogOf(variant).slug}>
  <h2>{t(catalogOf(variant).name)}</h2>
  <section class="order">
    <h3>{t("Card order")}</h3>
    {#each rules.orders as order (order.label)}
      <h4>{t(order.label)}</h4>
      <p class="visually-hidden">{order.ranks.map(rankLabel).join(", ")}</p>
      <div class="strip" aria-hidden="true">
        {#each order.ranks as rank (rank)}<PlayingCard card={{ rank, suit: suitOf(order.label) }} label={false} />{/each}
      </div>
    {/each}
  </section>
  {#each sections as section (section.title)}
    <section>
      <h3>{t(section.title)}</h3>
      {#each section.texts as text (text)}<p>{t(text)}</p>{/each}
    </section>
  {/each}
</article>

<style>
  .rules {
    display: grid;
    gap: 1.1rem;
    min-width: 0;
    overflow-wrap: break-word;
  }
  .rules > * {
    min-width: 0;
  }
  h2 {
    font-size: 1.4rem;
    font-weight: 750;
  }
  h3 {
    margin-bottom: 0.35rem;
    font-size: 1.05rem;
    font-weight: 700;
    color: var(--text-honey-soft);
  }
  h4 {
    margin-top: 0.6rem;
    font-size: 0.85rem;
    font-weight: 650;
    color: var(--color-muted);
  }
  p {
    color: rgb(var(--tint) / 0.85);
    line-height: 1.55;
    font-size: 0.95rem;
  }
  p + p {
    margin-top: 0.5rem;
  }
  .order {
    padding: 1rem;
    border-radius: 1.2rem;
    background: rgb(var(--honey-rgb) / 0.08);
    border: 1px solid rgb(var(--honey-rgb) / 0.2);
  }
  .strip {
    --cw: 2.6rem;
    display: flex;
    gap: 0.2rem;
    margin-top: 0.3rem;
    overflow-x: auto;
    padding-bottom: 0.2rem;
  }
  .strip :global(.face) {
    flex: none;
  }
</style>
