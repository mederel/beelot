<script lang="ts">
  // THE suit symbol: an inline SVG we draw (suit-shapes.ts), never a font character. `suit` is CLUBS, DIAMONDS, HEARTS or
  // SPADES in any case. It is hidden from screen readers: the suit's name is always written next to it (or in the label of
  // the card or button that holds it), so nothing is read twice. A Jass game with the Swiss faces draws the Swiss suit
  // (US-220), unless `faces` names the set. The Belgian suits (US-235) are the French shapes, told apart by their ink; the Spanish ones are
  // drawn shapes of their own.
  import { activeFaces, type FaceSet } from "./faces.svelte";
  import { SPANISH_SHAPES, SUIT_SHAPES, SWISS_SHAPES, spanishKey, suitKey, swissKey } from "./suit-shapes";

  let { suit, faces, class: extra = "" }: { suit: string; faces?: FaceSet; class?: string } = $props();
  const set = $derived(faces ?? activeFaces());
  const key = $derived(set === "swiss" ? swissKey(suit) : set === "spanish" ? spanishKey(suit) : suitKey(suit));
  const shape = $derived(set === "swiss" ? SWISS_SHAPES[swissKey(suit)] : set === "spanish" ? SPANISH_SHAPES[spanishKey(suit)] : SUIT_SHAPES[suitKey(suit)]);
</script>

<svg class="suit {extra}" viewBox="0 0 100 100" aria-hidden="true" focusable="false" data-suit={key}>
  {#each shape.lobes as [cx, cy, r], index (index)}
    <circle data-lobe cx={cx} cy={cy} r={r} />
  {/each}
  <path data-body d={shape.path} />
</svg>

<style>
  .suit {
    display: inline-block;
    width: 1em;
    height: 1em;
    fill: currentColor;
    flex: none;
  }
</style>
