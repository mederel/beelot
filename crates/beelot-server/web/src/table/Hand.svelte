<script lang="ts">
  // The player's hand: an arc that always fits its cards. On the player's turn the legal cards rise; a tap, Enter or Space,
  // or a swipe up plays one. A card that cannot be played shakes and the status line says why (US-108). A hinted card
  // glows (US-065). During a deal the cards turn face up as their packets land, then slide into order (US-140).
  import { t, cardName } from "$lib/i18n/i18n.svelte";
  import { settings } from "$lib/stores/settings.svelte";
  import { cardState } from "$lib/models/card-affordance";
  import PlayingCard from "$lib/cards/PlayingCard.svelte";
  import CardBack from "$lib/cards/CardBack.svelte";
  import type { HandCard, TableGame } from "./game.svelte";

  let { game }: { game: TableGame } = $props();
  let width = $state(360);
  let shaking = $state<string | null>(null);
  const buttons: HTMLElement[] = [];

  const count = $derived(game.hand.length);
  // The card's width in pixels follows the CSS variable; the spread fits the width, up to 80 % of a card apart.
  let cardWidth = $state(70);
  const step = $derived(count > 1 ? Math.min(4, 20 / (count - 1)) : 0);
  // A rotated card swings its top corner outwards (it turns around a point below it): keep that inside the hand.
  const swing = $derived(cardWidth * 1.4 * 1.2 * Math.sin((((count - 1) / 2) * step * Math.PI) / 180));
  const spacing = $derived(count > 1 ? Math.min(cardWidth * 0.8, (width - cardWidth - 2 * swing - 6) / (count - 1)) : 0);

  // The outer cards hang lower than the middle ones; a hand of more than nine (Differenzler's
  // twelve, US-222) hangs them no lower than a hand of eight does, to stay on the screen.
  const sag = $derived(count > 9 ? (3.5 / ((count - 1) / 2)) ** 1.6 : 1);

  function pose(index: number) {
    const from = index - (count - 1) / 2;
    return { x: from * spacing, rotate: from * step, drop: Math.abs(from) ** 1.6 * (cardWidth * 0.03) * sag };
  }

  let probe: HTMLElement;
  $effect(() => {
    void width;
    if (probe) cardWidth = probe.getBoundingClientRect().width || cardWidth;
  });

  function refuse(item: HandCard) {
    shaking = null;
    requestAnimationFrame(() => (shaking = item.key));
    window.setTimeout(() => shaking === item.key && (shaking = null), 450);
    game.refuse(item.key);
  }

  // "Confirm before playing" (US-270): the first tap lifts a card, a second tap on the same card plays it. Enter, Space and a swipe up
  // play at once.
  let lifted = $state<string | null>(null);
  $effect(() => {
    if (!game.handLive) lifted = null;
  });

  function activate(item: HandCard, node: Element, { confirm = false } = {}) {
    console.log('TAPDBG activate', item.key, 'live', game.handLive, 'legal', game.legal.includes(item.key), 'playing', game.playing, 'confirm', confirm, 'confirmPlay', settings.confirmPlay);
    if (!game.handLive) { console.log('TAPDBG exit not-live'); return; }
    if (!game.legal.includes(item.key)) {
      lifted = null;
      refuse(item);
    }
    else if (game.coachBlocks(item.key)) {
      // A tutorial's coach explains why this card is not the one to play (US-199).
      shaking = null;
      requestAnimationFrame(() => (shaking = item.key));
      window.setTimeout(() => shaking === item.key && (shaking = null), 450);
      game.coachTap(item.key);
    } else if (confirm && settings.confirmPlay && lifted !== item.key) {
      lifted = item.key;
      game.flash(t("Tap again to play"), 2500);
    } else {
      lifted = null;
      game.play(item, node);
    }
  }

  // A swipe up from a legal card plays it; the card follows the finger until then.
  let drag: { key: string; startY: number; startX: number; dy: number; node: HTMLElement } | null = null;
  let swallowClick = false;
  function down(event: PointerEvent, item: HandCard) {
    console.log('TAPDBG down', item.key, event.pointerType, 'live', game.handLive, 'legal', game.legal.includes(item.key));
    if (!game.handLive || !game.legal.includes(item.key) || event.pointerType === "mouse") return;
    drag = { key: item.key, startY: event.clientY, startX: event.clientX, dy: 0, node: event.currentTarget as HTMLElement };
  }
  function move(event: PointerEvent) {
    if (!drag) return;
    drag.dy = Math.min(0, event.clientY - drag.startY);
    if (Math.abs(drag.dy) > 6) drag.node.style.setProperty("--drag", `${drag.dy}px`);
  }
  function up(item: HandCard) {
    console.log('TAPDBG up', item.key, 'drag', drag ? drag.key : null, 'swallow', swallowClick);
    if (!drag || drag.key !== item.key) return;
    const { dy, node } = drag;
    drag = null;
    node.style.removeProperty("--drag");
    if (dy < -50) {
      swallowClick = true;
      activate(item, node);
    }
  }
  function click(item: HandCard, event: MouseEvent) {
    console.log('TAPDBG click', item.key, 'swallow', swallowClick, 'detail', event.detail);
    if (swallowClick) {
      console.log('TAPDBG exit swallowed');
      swallowClick = false;
      return;
    }
    // A key press makes a click without a pointer: its detail is 0.
    activate(item, event.currentTarget as Element, { confirm: event.detail > 0 });
  }

  function keydown(event: KeyboardEvent, index: number) {
    if (event.key === "ArrowRight" || event.key === "ArrowLeft") {
      event.preventDefault();
      const next = (index + (event.key === "ArrowRight" ? 1 : -1) + count) % count;
      buttons[next]?.focus();
    }
  }
</script>

<div class={["hand", { live: (game.handLive), dealing: (game.dealing) }]}   bind:clientWidth={width} bind:this={game.anchors.hand} aria-label={t(game.differenzler ? "Your cards" : count === 5 ? "Your five cards" : "Your eight cards")} role="group">
  <span class="probe" bind:this={probe} aria-hidden="true"></span>
  {#each game.hand as item, index (item.key)}
    {const p = $derived(pose(index))}
    {const affordance = $derived(cardState(item.key, { live: game.handLive, legal: game.legal, illegal: game.illegal }))}
    <button
      bind:this={buttons[index]}
      type="button"
      class={["hand-card", { legal: (affordance === "legal"), illegal: (affordance === "illegal"), lifted: (lifted === item.key), hinted: (game.hintCard === item.key), undealt: (!item.dealt), playing: (game.playing === item.key), shake: (shaking === item.key) }]}
      
      
      
      
      
      
      
      style:--x="{p.x}px"
      style:--r="{p.rotate}deg"
      style:--y="{p.drop}px"
      style:--z={index}
      aria-label={affordance === "legal" ? t("Play {0}", cardName(item.card)) : cardName(item.card)}
      aria-disabled={affordance === "legal" ? undefined : "true"}
      tabindex={affordance === "idle" ? -1 : 0}
      onclick={(event) => click(item, event)}
      onpointerdown={(event) => down(event, item)}
      onpointermove={move}
      onpointerup={() => up(item)}
      onpointercancel={() => up(item)}
      onkeydown={(event) => keydown(event, index)}
    >
      <span class="lift">
        <span class="flip">
          <span class="side face"><PlayingCard card={item.card} label={false} /></span>
          <span class="side back"><CardBack /></span>
        </span>
        {#if affordance === "legal"}<span class="tag" aria-hidden="true">{t("Play")}</span>{/if}
      </span>
    </button>
  {/each}
</div>

<style>
  .hand {
    position: relative;
    height: calc(var(--hand-cw) * 1.4 + 1.6rem);
    --cw: var(--hand-cw);
    margin: 0 auto;
    width: 100%;
    max-width: 46rem;
    touch-action: pan-y;
  }
  .probe {
    position: absolute;
    width: var(--cw);
    height: 0;
    visibility: hidden;
  }
  .hand-card {
    --lift: 0px;
    --drag: 0px;
    position: absolute;
    left: 50%;
    bottom: calc(var(--cw) * 0.3);
    width: var(--cw);
    padding: 0;
    border-radius: calc(var(--cw) * 0.1);
    transform-origin: 50% 120%;
    transform: translateX(calc(-50% + var(--x))) translateY(calc(var(--y) - var(--lift) + var(--drag))) rotate(var(--r));
    transition:
      transform 0.5s var(--ease-spring),
      filter 0.25s,
      opacity 0.3s;
    z-index: var(--z);
    cursor: default;
    perspective: 800px;
    -webkit-tap-highlight-color: transparent;
  }
  /* The drawing of a card lifts inside its button, so the button keeps its place: a pointer that rests on a raised card stays on
     the card, and a click lands on it (a lifted button moved out from under the pointer). */
  .lift {
    position: relative;
    display: block;
    perspective: 800px;
    translate: 0 calc(var(--hover-lift, 0px) * -1);
    transition: translate 0.5s var(--ease-spring);
  }
  .flip {
    position: relative;
    display: block;
    transform-style: preserve-3d;
    transition: transform 0.45s cubic-bezier(.3,.7,.3,1);
  }
  .side {
    display: block;
    backface-visibility: hidden;
    -webkit-backface-visibility: hidden;
  }
  .back {
    position: absolute;
    inset: 0;
    transform: rotateY(180deg);
  }
  .undealt {
    opacity: 0;
    --lift: -40px;
  }
  .dealing .hand-card:not(.undealt) .flip {
    animation: turn-up 0.45s ease-out;
  }
  @keyframes turn-up {
    from { transform: rotateY(180deg); }
  }
  .live .hand-card {
    filter: brightness(0.62) saturate(0.7);
  }
  .live .hand-card.legal {
    --lift: 14px;
    filter: none;
    cursor: pointer;
  }
  .live .hand-card.legal :global(.face) {
    box-shadow:
      inset 0 0 0 1px rgb(23 20 46 / 0.08),
      0 0 0 2px color-mix(in srgb, var(--table-accent, #ffc22e) 70%, transparent),
      0 14px 26px -8px rgb(0 0 0 / 0.6);
  }
  /* The hover lift is the drawing's alone (see .lift): the button stays where the pointer rests. */
  @media (hover: hover) and (pointer: fine) {
    .live .hand-card.legal:hover {
      --hover-lift: 16px;
      z-index: 20;
    }
  }
  /* The card of "Confirm before playing" that a tap lifted: it waits for the second tap. */
  .live .hand-card.lifted {
    --lift: 30px;
    z-index: 20;
  }
  /* On a phone's width the raised card keeps its place in the stack: raised above its neighbours it hides the neighbour's
     visible strip, and a legal card with no strip left cannot be played. It still rises. */
  @media (max-width: 480px) {
    .live .hand-card.lifted {
      z-index: var(--z);
    }
    @media (hover: hover) and (pointer: fine) {
      .live .hand-card.legal:hover {
        z-index: var(--z);
      }
    }
  }
  /* The word that says which cards can be played: not the colour alone. */
  .tag {
    position: absolute;
    top: -0.75rem;
    left: 50%;
    translate: -50% 0;
    padding: 0.05rem 0.45rem;
    border-radius: 99px;
    font-size: 0.62rem;
    font-weight: 800;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    white-space: nowrap;
    color: #1b1203;
    background: var(--color-honey-400);
    pointer-events: none;
  }
  .hand-card.legal:focus-visible {
    --lift: 30px;
    z-index: 20;
    outline: 3px solid var(--color-honey-300);
    outline-offset: 3px;
  }
  .hand-card.illegal {
    cursor: not-allowed;
  }
  .hinted {
    --lift: 26px !important;
    filter: none !important;
    z-index: 15;
  }
  .hinted :global(.face) {
    box-shadow: 0 0 0 3px var(--color-honey-400), 0 0 34px rgb(255 194 46 / 0.75) !important;
  }
  :global([data-effects="full"]) .hinted {
    animation: hint-bob 1.2s ease-in-out infinite;
  }
  @keyframes hint-bob {
    50% { translate: 0 -5px; }
  }
  .playing {
    --lift: 60px;
    opacity: 0;
    transition-duration: 0.25s;
  }
  .playing .lift {
    transition-duration: 0.25s;
  }
  .shake {
    animation: shake 0.42s;
  }
  @keyframes shake {
    20% { translate: -7px 0; }
    40% { translate: 6px 0; }
    60% { translate: -4px 0; }
    80% { translate: 2px 0; }
  }
  /* A phone on its side (US-263): the hand lies over the felt's edge, so the room above its cards, where a chosen card rises, is as small
     as it can be. TableView's --fan-room is the same height. */
  @media (max-height: 640px) and (orientation: landscape) {
    .hand {
      height: calc(var(--hand-cw) * 1.4 + 0.9rem);
      /* The fan leaves the seat chip at its left and the reactions button at its right alone. */
      width: auto;
      margin-inline: 11rem 4rem;
    }
  }
</style>
