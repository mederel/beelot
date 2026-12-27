<script lang="ts">
  // The table's header (US-106): the menu (hint, help, leave), the one status line, Undo (US-146), the spectators (US-071)
  // and the score of each team with the target and their progress (US-091, US-109). A rising score counts up.
  import { Download, Eye, HelpCircle, Lightbulb, LogOut, Menu, Table2, Trophy, Undo2, Volume2, VolumeX } from "@lucide/svelte";
  import { fly, scale } from "$lib/ui/motion";
  import { Tween } from "svelte/motion";
  import { cubicOut } from "svelte/easing";
  import { formatNumber, t } from "$lib/i18n/i18n.svelte";
  import { setMusic, settings } from "$lib/stores/settings.svelte";
  import SuitText from "$lib/ui/SuitText.svelte";
  import DifferenzlerScores from "./DifferenzlerScores.svelte";
  import type { TableGame } from "./game.svelte";

  let { game, onRules }: { game: TableGame; onRules: () => void } = $props();
  let menu = $state(false);
  let menuButton: HTMLButtonElement;

  const duration = () => (settings.effects === "full" ? 700 : 0);
  const ns = new Tween(0, { duration: 0, easing: cubicOut });
  const ew = new Tween(0, { duration: 0, easing: cubicOut });
  let first = true;
  $effect(() => {
    const model = game.score;
    if (!model) return;
    const [north, east] = model.teams;
    const options = { duration: first ? 0 : duration() };
    ns.set(north.matchScore, north.matchScore >= ns.current ? options : { duration: 0 });
    ew.set(east.matchScore, east.matchScore >= ew.current ? options : { duration: 0 });
    first = false;
  });

  function closeMenu(focus = false) {
    menu = false;
    if (focus) menuButton?.focus();
  }

  function outside(event: MouseEvent) {
    if (menu && !(event.target as Element).closest(".menu-wrap")) closeMenu();
  }
</script>

<svelte:window onclick={outside} onkeydown={(event) => event.key === "Escape" && menu && closeMenu(true)} />

<div class="top">
<header class={["header", { individual: (game.differenzler && game.stage !== "lobby") }]} >
  <div class="start">
  <div class="menu-wrap">
    <button bind:this={menuButton} class="icon-button" type="button" aria-controls="table-menu" aria-expanded={menu} aria-label={t("Menu")} onclick={() => (menu = !menu)}>
      <Menu size={20} strokeWidth={2.4} aria-hidden="true" />
    </button>
    {#if menu}
      <div class="menu glass" id="table-menu" data-layout-overlay transition:scale={{ start: 0.92, duration: 180 }}>
        <p class="menu-title">{game.menuGame}</p>
        {#if game.hintAvailable}
          <button type="button" onclick={() => { closeMenu(true); game.askHint(); }}><Lightbulb size={18} aria-hidden="true" />{t("Hint")}</button>
        {/if}
        {#if game.coiffeurSlate}
          <button type="button" data-menu-slate onclick={() => { closeMenu(); game.slateOpen = true; }}><Table2 size={18} aria-hidden="true" />{t("The slate")}</button>
        {/if}
        <button type="button" data-menu-debug-file title={t("Download the game as a file, to send to the developers")} disabled={game.debugFileBusy} onclick={() => { closeMenu(true); game.downloadDebugFile(); }}><Download size={18} aria-hidden="true" />{game.debugFileBusy ? t("Preparing the file…") : t("Download game file")}</button>
        {#if game.canReopenMatchEnd}
          <!-- The results of a finished match (US-271): the match end moves here from the round result. -->
          <button type="button" data-menu-results onclick={() => { closeMenu(); game.reopenMatchEnd(); }}><Trophy size={18} aria-hidden="true" />{t("Results")}</button>
        {/if}
        <button type="button" onclick={() => { closeMenu(); onRules(); }}><HelpCircle size={18} aria-hidden="true" />{t("Help")}</button>
        <a href={game.exitPath} data-confirm-leave onclick={() => closeMenu()}><LogOut size={18} aria-hidden="true" />{t("Leave table")}</a>
      </div>
    {/if}
  </div>
  <!-- The table's mute (US-298): the same stored value as the Settings switch, so the switch follows it. -->
  <button class="icon-button mute" type="button" data-music-mute aria-pressed={!settings.music} aria-label={t("Mute music")} title={t("Mute music")} onclick={() => setMusic(!settings.music)}>
    {#if settings.music}<Volume2 size={20} strokeWidth={2.4} aria-hidden="true" />{:else}<VolumeX size={20} strokeWidth={2.4} aria-hidden="true" />{/if}
  </button>
  </div>

  {#if game.differenzler && game.stage !== "lobby"}
    <div class="individual-scores"><DifferenzlerScores {...game.differenzler} /></div>
  {:else if game.score}
    {const [north, east] = $derived(game.score.teams)}
    <div class="scores" role="group" aria-label={t("Score")}>
      <div class={["team", { mine: (north.mine) }]}  data-team="0">
        <span class="team-name">{t(north.mine ? "Us" : east.mine ? "Them" : "North–South")}</span>
        <strong class="tabular" aria-hidden={ns.current !== north.matchScore || undefined}>{formatNumber(Math.round(ns.current))}</strong>
        {#if north.roundPoints != null}<small class="tabular">+{formatNumber(north.roundPoints)}</small>{/if}
        <span class="bar" aria-hidden="true"><i style:--progress={north.progress}></i></span>
      </div>
      {#if game.coiffeurDeal}
        <!-- Coiffeur (US-221) has no target: the deal of the twenty, which opens the slate. -->
        <button type="button" class="target tabular deal" data-slate aria-haspopup="dialog" aria-label={t("Deal {0} of {1}", game.coiffeurDeal.deal, game.coiffeurDeal.of)} title={t("Deal {0} of {1}", game.coiffeurDeal.deal, game.coiffeurDeal.of)} onclick={() => (game.slateOpen = true)}>{game.coiffeurDeal.deal}/{game.coiffeurDeal.of}</button>
      {:else}
        <span class="target tabular">{t("to {0}", formatNumber(game.score.target))}</span>
      {/if}
      <div class={["team", { mine: (east.mine) }]}  data-team="1">
        <span class="team-name">{t(east.mine ? "Us" : north.mine ? "Them" : "East–West")}</span>
        <strong class="tabular" aria-hidden={ew.current !== east.matchScore || undefined}>{formatNumber(Math.round(ew.current))}</strong>
        {#if east.roundPoints != null}<small class="tabular">+{formatNumber(east.roundPoints)}</small>{/if}
        <span class="bar" aria-hidden="true"><i style:--progress={east.progress}></i></span>
      </div>
    </div>
  {:else}
    <div class="scores placeholder"><span class="game-title">{game.title}</span></div>
  {/if}

  {#if game.hintAvailable}
    <button class="icon-button hint" type="button" aria-label={t("Hint")} onclick={() => game.askHint()} transition:scale={{ duration: 200 }}>
      <Lightbulb size={20} strokeWidth={2.4} aria-hidden="true" />
    </button>
  {:else}
    <span class="icon-spacer" aria-hidden="true"></span>
  {/if}
</header>

<!-- Differenzler (US-222): a deal's result reaches up to the status line, which is still announced but not drawn. -->
<div class={["status-row", { "over-result": (Boolean(game.round) && game.stage === "play"), "under-result": (Boolean(game.round?.rows) && game.stage === "play") }]}  >
  <p class={["status", { flash: (game.statusFlash) }]}  role="status">
    {#key game.status}<span in:fly={{ y: 6, duration: 200 }}><SuitText text={game.status} /></span>{/key}
  </p>
  {#if game.undo}
    <button class="undo" type="button" onclick={() => game.takeBack()} transition:scale={{ duration: 200 }}><Undo2 size={16} aria-hidden="true" />{t("Undo ({0} left)", game.undo.left)}</button>
  {/if}
  {#if game.watchers}
    <p class="watchers" role="status"><Eye size={14} aria-hidden="true" />{game.watchers}</p>
  {/if}
</div>
</div>

<style>
  .top {
    position: relative;
    z-index: 25;
    width: 100%;
    max-width: 52rem;
    margin: 0 auto;
  }
  .header {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: 0.5rem;
  }
  /* The account button is fixed at the top right of every page, the table included (US-200): on a landscape phone or a tablet the
     header leaves it room beside the hint (10 rem: the guest pill in French or Dutch is 9 rem wide), up to the width (67 rem) where the centred 52 rem header leaves the corner free
     (a 1024 px tablet needs it). A narrow portrait screen has no room for both (see e2e/key-screens.spec.ts). */
  @media (min-width: 37.5rem) and (max-width: 67rem) {
    .header {
      padding-inline-end: 10rem;
    }
  }
  /* A media query counts in the browser's rem, not the root size: with larger text (US-236) the centred header reaches the
     corner at a wider screen, so it keeps the room for the account button at every width above a phone's. */
  @media (min-width: 37.5rem) {
    :global(html[data-text-size="large"]) .header,
    :global(html[data-text-size="extra-large"]) .header {
      padding-inline-end: 10rem;
    }
  }
  .start {
    display: flex;
    align-items: center;
    gap: 0.25rem;
  }
  .menu-wrap {
    position: relative;
  }
  .individual-scores {
    min-width: 0;
  }
  /* Differenzler (US-222): up to four players' scores do not fit beside the account button on a narrow screen, so they take
     a row of their own under the menu. */
  @media (max-width: 37.49rem) {
    .header.individual .menu-wrap,
    .header.individual > :global(.icon-button),
    .header.individual > .icon-spacer {
      grid-row: 1;
    }
    .header.individual > :global(.hint),
    .header.individual > .icon-spacer {
      grid-column: 3;
    }
    .header.individual .individual-scores {
      grid-row: 2;
      grid-column: 1 / -1;
    }
  }
  .icon-button,
  .icon-spacer {
    display: grid;
    place-items: center;
    width: 2.75rem;
    height: 2.75rem;
    border-radius: 0.95rem;
  }
  .icon-button {
    color: var(--color-ink);
    background: rgb(255 255 255 / 0.08);
    border: 1px solid rgb(255 255 255 / 0.1);
    transition: transform 0.4s var(--ease-spring), background 0.2s;
  }
  .icon-button:active {
    transform: scale(0.9);
  }
  .icon-button.hint {
    color: #1b1203;
    background: linear-gradient(180deg, var(--color-honey-300), var(--color-honey-500));
    border: 0;
    box-shadow: 0 6px 18px -6px rgb(255 159 28 / 0.8);
  }
  .menu {
    position: absolute;
    z-index: 50;
    top: calc(100% + 0.4rem);
    inset-inline-start: 0;
    display: grid;
    min-width: 14rem;
    padding: 0.4rem;
    border-radius: 1.1rem;
    background: rgb(20 17 40 / 0.95);
    transform-origin: top left;
  }
  :global([dir="rtl"]) .menu {
    transform-origin: top right;
  }
  .menu-title {
    padding: 0.5rem 0.75rem 0.4rem;
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--color-faint);
  }
  .menu button,
  .menu a {
    display: flex;
    align-items: center;
    gap: 0.7rem;
    min-height: 2.75rem;
    padding: 0 0.75rem;
    border-radius: 0.8rem;
    color: var(--color-ink);
    font-weight: 600;
    text-decoration: none;
    text-align: start;
  }
  .menu button:hover,
  .menu a:hover {
    background: rgb(255 255 255 / 0.08);
  }
  .menu a {
    color: var(--color-coral-400);
  }
  .scores {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 0.4rem;
    min-width: 0;
  }
  .placeholder {
    display: flex;
    justify-content: center;
  }
  .game-title {
    font-family: var(--font-display);
    font-weight: 700;
  }
  .team {
    position: relative;
    display: grid;
    grid-template-columns: 1fr auto;
    grid-template-areas: "name points" "score points" "bar bar";
    align-items: center;
    column-gap: 0.3rem;
    padding: 0.35rem 0.6rem 0.45rem;
    border-radius: 0.95rem;
    background: rgb(255 255 255 / 0.06);
    border: 1px solid rgb(255 255 255 / 0.08);
    min-width: 0;
    --team: var(--color-violet-400);
  }
  .team.mine {
    --team: var(--color-honey-400);
    background: rgb(255 194 46 / 0.1);
    border-color: rgb(255 194 46 / 0.35);
  }
  .team-name {
    grid-area: name;
    font-size: 0.65rem;
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--team);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .team strong {
    grid-area: score;
    font-family: var(--font-display);
    font-size: 1.3rem;
    font-weight: 800;
    line-height: 1;
  }
  .team small {
    grid-area: points;
    align-self: end;
    padding: 0.1rem 0.35rem;
    border-radius: 0.5rem;
    font-size: 0.7rem;
    font-weight: 700;
    color: var(--team);
    background: rgb(0 0 0 / 0.2);
  }
  .bar {
    grid-area: bar;
    height: 0.22rem;
    margin-top: 0.3rem;
    border-radius: 99px;
    background: rgb(255 255 255 / 0.08);
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    width: calc(var(--progress) * 100%);
    border-radius: inherit;
    background: var(--team);
    transition: width 0.8s var(--ease-out-expo);
  }
  .target {
    font-size: 0.7rem;
    font-weight: 700;
    color: var(--color-faint);
    white-space: nowrap;
  }
  .target.deal {
    /* A touch target of 44 px showing "13/20", whatever the language: the words are its name. It stays above a team's round
       points when the largest of them run past their box, so it can always be tapped. */
    position: relative;
    z-index: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-height: 2.75rem;
    min-width: 2.75rem;
    padding: 0.15rem 0.4rem;
    border: 1px solid rgb(255 255 255 / 0.2);
    border-radius: 0.8rem;
    background: rgb(255 255 255 / 0.06);
    color: var(--color-ink-on-dark, #fff);
    cursor: pointer;
  }
  .target.deal:focus-visible {
    outline: 2px solid var(--color-honey-500);
    outline-offset: 2px;
  }
  .under-result {
    opacity: 0;
  }
  .status-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: 0.4rem;
    min-height: 2rem;
    margin-top: 0.35rem;
  }
  .status {
    padding: 0.3rem 0.85rem;
    border-radius: 99px;
    font-size: 0.85rem;
    font-weight: 650;
    color: var(--color-ink);
    background: rgb(0 0 0 / 0.25);
    border: 1px solid rgb(255 255 255 / 0.06);
    text-align: center;
    /* One line at any width: a rule appended to "Your turn" must not wrap and push the felt down. */
    min-width: 0;
    max-width: 100%;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .status:empty {
    display: none;
  }
  .status.flash {
    color: #1b1203;
    background: var(--color-honey-400);
  }
  .undo {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    min-height: 2rem;
    padding: 0 0.8rem;
    border-radius: 99px;
    font-size: 0.8rem;
    font-weight: 700;
    color: #1b1203;
    background: linear-gradient(180deg, var(--color-honey-300), var(--color-honey-500));
  }
  .watchers {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
    font-size: 0.75rem;
    color: var(--color-muted);
  }
  /* A phone on its side (US-263): the header and the status line are one bar of 44 px. The room of the account button (US-200) moves
     from the header to the bar, so that the status keeps clear of it. The scores are two lines (the name over the score), the
     progress bar a thread along the bottom edge. */
  @media (max-height: 640px) and (orientation: landscape) {
    .top {
      display: flex;
      align-items: center;
      gap: 0.4rem;
      padding-inline-end: 10rem;
    }
    :global(html) .top > .header {
      flex: 0 1 auto;
      padding-inline-end: 0;
    }
    .top .team {
      grid-template-areas: "name points" "score points";
      padding: 0.2rem 0.5rem 0.25rem;
    }
    .top .bar {
      position: absolute;
      inset-inline: 0.5rem;
      bottom: 0.15rem;
      height: 0.16rem;
      margin-top: 0;
    }
    .status-row {
      flex: 1;
      flex-wrap: nowrap;
      min-width: 0;
      min-height: 0;
      margin-top: 0;
    }
    .status {
      min-width: 0;
      padding-block: 0.2rem;
      overflow: hidden;
      white-space: nowrap;
      text-overflow: ellipsis;
    }
    /* A round's result reaches up into the bar: the status line is still announced but not drawn over its title. */
    .over-result .status {
      opacity: 0;
    }
  }
</style>
