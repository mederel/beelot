<script lang="ts">
  // The round's result (US-066, US-271): the outcome and the next deal first; a made contract stamped like a seal; the points
  // counting up and the score bars moving toward the target; the breakdown in view; Review as the one secondary action. The
  // results of a finished match are in the table menu. Coiffeur's slate and Differenzler's table keep their own content.
  import { ArrowRight, Check, History } from "@lucide/svelte";
  import { navigate } from "$lib/stores/router.svelte";
  import { Tween } from "svelte/motion";
  import { untrack } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { fly, scale } from "$lib/ui/motion";
  import { formatNumber, t } from "$lib/i18n/i18n.svelte";
  import { settings } from "$lib/stores/settings.svelte";
  import { barFill } from "$lib/models/round-result";
  import Button from "$lib/ui/Button.svelte";
  import type { TableGame } from "./game.svelte";
  import CoiffeurSlate from "./CoiffeurSlate.svelte";
  import DifferenzlerResult from "./DifferenzlerResult.svelte";

  let { game }: { game: TableGame } = $props();
  const round = $derived(game.round!);
  const myTeam = $derived(game.viewer % 2);
  // Coiffeur (US-221): the cell just written is scrolled into view in the slate.
  let slateBox = $state<HTMLDivElement>();
  $effect(() => {
    const just = slateBox?.querySelector<HTMLElement>("[data-just]");
    if (slateBox && just) slateBox.scrollTop = Math.max(0, just.offsetTop - slateBox.clientHeight / 2);
  });

  // The count-up of the points and the move of the bars (US-271): from 0 and from the score before the round, at Full effects;
  // at the other levels the numbers are at their end at once.
  const duration = () => (settings.effects === "full" ? 900 : 0);
  const points = [new Tween(0, { duration: 0, easing: cubicOut }), new Tween(0, { duration: 0, easing: cubicOut })];
  const bars = untrack(() => [new Tween(round.score?.before[0] ?? 0, { duration: 0, easing: cubicOut }), new Tween(round.score?.before[1] ?? 0, { duration: 0, easing: cubicOut })]);
  $effect(() => {
    points[0].set(round.northSouth, { duration: duration() });
    points[1].set(round.eastWest, { duration: duration() });
    if (round.score) {
      bars[0].set(round.score.after[0], { duration: duration() });
      bars[1].set(round.score.after[1], { duration: duration() });
    }
  });
</script>

<section class={["result glass", { plain: (!game.coiffeurSlate), made: (round.made), coiffeur: (Boolean(game.coiffeurSlate)) }]}    aria-labelledby="round-title" in:fly={{ y: settings.effects === "full" ? 60 : 0, duration: 420 }}>
  <h2 id="round-title">{round.title}</h2>
  {#if round.sealed}
    <!-- A made contract is stamped like a seal (US-271): the mark is for the eye, the title says it to a screen reader. -->
    <span class="seal" aria-hidden="true" in:scale={{ start: 1.7, duration: 320 }}><Check size={22} strokeWidth={2.8} /></span>
  {/if}
  {#if game.coiffeurSlate}
    <!-- Coiffeur (US-221): the slate with the cell just written, in place of the round's points. -->
    <div class="slate" bind:this={slateBox}><CoiffeurSlate slate={game.coiffeurSlate} last={game.slateLast} teams={game.slateTeams} /></div>
  {:else if round.rows}
    <DifferenzlerResult rows={round.rows} />
  {:else}
  <div class="teams">
    <div class={["team", { mine: (myTeam === 0) }]} ><small>{t(myTeam === 0 ? "Us" : "Them")}</small><strong class="tabular">+{formatNumber(Math.round(points[0].current))}</strong></div>
    <div class={["team", { mine: (myTeam === 1) }]} ><small>{t(myTeam === 1 ? "Us" : "Them")}</small><strong class="tabular">+{formatNumber(Math.round(points[1].current))}</strong></div>
  </div>
  {#if round.score}
    <div class="bars" aria-hidden="true">
      <span class={["bar-row", { mine: (myTeam === 0) }]} ><span class="track"><i style:--progress={barFill(bars[0].current, round.score.target)}></i></span></span>
      <span class={["bar-row", { mine: (myTeam === 1) }]} ><span class="track"><i style:--progress={barFill(bars[1].current, round.score.target)}></i></span></span>
    </div>
  {/if}
  {/if}
  <p class="breakdown">{round.breakdown}</p>
  <div class="actions">
    {#if round.next}<Button size="lg" onclick={() => game.nextRound()}>{t("Deal next round")} <ArrowRight size={18} aria-hidden="true" /></Button>{/if}
    <!-- A daily deal is one round (US-150): its end leads to the day's board, not to another deal. -->
    {#if game.info?.daily}<Button size="lg" onclick={() => navigate("/daily")}>{t("Daily deal")} <ArrowRight size={18} aria-hidden="true" /></Button>{/if}
    {#if round.review}<Button variant="secondary" onclick={() => game.openReview()}><History size={18} aria-hidden="true" />{t("Review round")}</Button>{/if}
  </div>
</section>

<style>
  .result {
    position: absolute;
    z-index: 15;
    left: 50%;
    top: 50%;
    translate: -50% -55%;
    width: min(24rem, calc(100% - 1.5rem));
    display: grid;
    gap: 0.8rem;
    padding: 1.25rem;
    border-radius: 1.6rem;
    text-align: center;
    /* Opaque: the last trick is still on the felt behind the panel and must not show through the text. */
    background: linear-gradient(180deg, rgb(32 28 66), rgb(17 15 36));
  }
  /* A round that is not the Coiffeur's: the breakdown or the Differenzler scores are in view, so the panel can be taller than the
     screen's middle. It starts under the status line and scrolls inside itself when the screen is too short for it (US-271). */
  .result.plain {
    top: 6.75rem;
    translate: -50% 0;
    max-height: calc(100% - 7.75rem);
    overflow-y: auto;
    overscroll-behavior: contain;
  }
  /* A short portrait screen (a phone): the panel starts higher, with less padding, so that its buttons fit
     above the home indicator without scrolling (US-271). */
  @media (max-height: 640px) and (orientation: portrait) {
    .result.plain {
      top: 6rem;
      max-height: calc(100% - 9.5rem);
      gap: 0.4rem;
      padding: 0.85rem;
    }
    .result.plain h2 {
      font-size: 1.35rem;
    }
    .result.plain .team strong {
      font-size: 1.5rem;
    }
    .result.plain .breakdown {
      font-size: 0.74rem;
      line-height: 1.3;
    }
  }
  .slate {
    position: relative;
    max-height: 30dvh;
    overflow-y: auto;
    text-align: start;
  }
  /* The slate makes the panel taller: centred, it stays clear of the status line above it. */
  .result.coiffeur {
    translate: -50% -50%;
  }
  @media (max-height: 640px) {
    .result.coiffeur .slate {
      max-height: 22dvh;
    }
  }
  h2 {
    font-size: 1.6rem;
    font-weight: 800;
    color: var(--color-coral-400);
  }
  .made h2 {
    color: var(--color-mint-400);
  }
  .teams {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.5rem;
  }
  .team {
    display: grid;
    padding: 0.6rem;
    border-radius: 1rem;
    background: rgb(255 255 255 / 0.05);
    --team: var(--color-violet-400);
  }
  .team.mine {
    --team: var(--color-honey-400);
    background: rgb(255 194 46 / 0.1);
  }
  .team small {
    font-size: 0.7rem;
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--team);
  }
  .team strong {
    font-family: var(--font-display);
    font-size: 1.8rem;
    font-weight: 800;
  }
  .seal {
    position: absolute;
    top: 0.6rem;
    right: 0.6rem;
    display: grid;
    place-items: center;
    width: 2.6rem;
    height: 2.6rem;
    border-radius: 50%;
    color: var(--color-mint-400);
    border: 2px solid currentColor;
    rotate: 12deg;
    box-shadow: inset 0 0 0 3px rgb(0 0 0 / 0.15);
  }
  .bars {
    display: grid;
    gap: 0.3rem;
  }
  .bar-row .track {
    display: block;
    height: 0.4rem;
    border-radius: 99px;
    background: rgb(255 255 255 / 0.1);
    overflow: hidden;
  }
  .bar-row i {
    display: block;
    height: 100%;
    width: calc(var(--progress) * 100%);
    border-radius: inherit;
    background: var(--color-violet-400);
  }
  .bar-row.mine i {
    background: var(--color-honey-400);
  }
  .breakdown {
    font-size: 0.82rem;
    line-height: 1.5;
    color: var(--color-muted);
    text-align: start;
  }
  .actions {
    display: grid;
    gap: 0.45rem;
  }
</style>
