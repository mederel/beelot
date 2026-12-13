<script lang="ts">
  // The table drawn in the home hero (US-246): a felt, the current trick as a loose cross in the middle, the player's hand
  // fanned along the bottom and the trump card in a corner. Made of the game's own cards, so it follows the faces setting
  // and the theme and costs no request. At full effects the south card is played into the trick again and again; at any
  // other level, and under prefers-reduced-motion, the trick is drawn complete and still.
  import PlayingCard from "$lib/cards/PlayingCard.svelte";
  import { t } from "$lib/i18n/i18n.svelte";
  import { HERO_HAND, HERO_TRICK, HERO_TRUMP } from "$lib/models/hero-table";
  import { settings } from "$lib/stores/settings.svelte";

  const full = $derived(settings.effects === "full");
</script>

<div class="table" data-hero-table role="img" aria-label={t("A Belote table: four cards in the trick and your hand of five.")}>
  <div class="scene" aria-hidden="true">
    <div class="felt"></div>
    <div class="trump"><PlayingCard card={HERO_TRUMP} label={false} /></div>
    <div class="trick">
      {#each HERO_TRICK as play (play.seat)}
        <div class="played {play.seat}" class:loop={full && play.seat === "south"}>
          <PlayingCard card={play.card} label={false} />
        </div>
      {/each}
    </div>
    <div class="hand">
      {#each HERO_HAND as card, index (index)}
        <div class="held" style:--i={index - 2}>
          <PlayingCard {card} label={false} />
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .table,
  .scene {
    position: relative;
    width: 100%;
    height: 100%;
    --cw: clamp(3rem, 13vw, 4.2rem);
  }
  /* From 900 px the art is 24rem tall and sits beside the copy: the cards may grow. */
  @media (min-width: 900px) {
    .table,
    .scene {
      --cw: clamp(3rem, 13vw, 5.2rem);
    }
  }
  .scene {
    overflow: clip;
  }
  .felt {
    position: absolute;
    inset: 2% 2% 8%;
    border-radius: 50%;
    background: radial-gradient(ellipse at 50% 40%, rgb(34 120 84 / 0.95), rgb(14 66 48 / 0.95) 70%);
    border: 2px solid rgb(255 194 46 / 0.35);
    box-shadow: 0 24px 50px rgb(0 0 0 / 0.4), inset 0 0 40px rgb(0 0 0 / 0.35);
  }
  .trick {
    position: absolute;
    left: 50%;
    top: 44%;
    width: 1px;
    height: 1px;
  }
  .played {
    position: absolute;
    left: 0;
    top: 0;
    filter: drop-shadow(0 6px 8px rgb(0 0 0 / 0.4));
  }
  .played.north {
    translate: -50% -88%;
    rotate: -4deg;
  }
  .played.west {
    translate: -118% -62%;
    rotate: -12deg;
  }
  .played.east {
    translate: 18% -62%;
    rotate: 11deg;
  }
  .played.south {
    translate: -50% -22%;
    rotate: 3deg;
  }
  .hand {
    position: absolute;
    left: 50%;
    bottom: 0;
    width: 1px;
    height: 1px;
    --cw: clamp(2.6rem, 11vw, 3.7rem);
  }
  @media (min-width: 900px) {
    .hand {
      --cw: clamp(2.6rem, 11vw, 4.4rem);
    }
  }
  .held {
    position: absolute;
    left: 0;
    bottom: 0;
    translate: -50% 6%;
    transform-origin: 50% 150%;
    rotate: calc(var(--i) * 9deg);
    filter: drop-shadow(0 8px 10px rgb(0 0 0 / 0.45));
  }
  .trump {
    position: absolute;
    inset-inline-start: 4%;
    top: 6%;
    --cw: clamp(1.9rem, 8vw, 3rem);
    rotate: -8deg;
    opacity: 0.95;
    filter: drop-shadow(0 6px 8px rgb(0 0 0 / 0.4));
  }
  .played.loop {
    animation: play-south 8s ease-in-out infinite;
  }
  /* The card leaves the hand, lands in the trick, stays, then the trick is cleared: transforms and opacity only. */
  @keyframes play-south {
    0%, 8% { translate: -50% 120%; opacity: 0; }
    22%, 80% { translate: -50% -22%; opacity: 1; }
    92%, 100% { translate: -50% -22%; opacity: 0; }
  }
  @media (prefers-reduced-motion: reduce) {
    .played.loop {
      animation: none;
    }
  }
</style>
