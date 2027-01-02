<script lang="ts">
  // The card table (US-119): the header with the scores and the menu, the felt with the four seats and the trick, the hand,
  // and what comes over them: the auction (US-120), the online lobby (US-121), the round's result, the match end, the
  // round review, the reactions, the pass-and-play cover and the leave question.
  import HelpSheet from "$lib/features/learn/HelpSheet.svelte";
  import { onDestroy, onMount, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { fly, scale } from "$lib/ui/motion";
  import { t } from "$lib/i18n/i18n.svelte";
  import { openHelp } from "$lib/stores/sheets.svelte";
  import { settings } from "$lib/stores/settings.svelte";
  import Sheet from "$lib/ui/Sheet.svelte";
  import Button from "$lib/ui/Button.svelte";
  import SuitText from "$lib/ui/SuitText.svelte";
  import Bee from "$lib/brand/Bee.svelte";
  import PlayingCard from "$lib/cards/PlayingCard.svelte";
  import { setDeck } from "$lib/cards/faces.svelte";
  import { MOMENTS } from "$lib/models/moments";
  import { TableGame } from "./game.svelte";
  import TableHeader from "./TableHeader.svelte";
  import Seat from "./Seat.svelte";
  import Trick from "./Trick.svelte";
  import Hand from "./Hand.svelte";
  import AuctionPanel from "./AuctionPanel.svelte";
  import LobbyPanel from "./LobbyPanel.svelte";
  import LobbySeat from "./LobbySeat.svelte";
  import RoundResult from "./RoundResult.svelte";
  import MatchEnd from "./MatchEnd.svelte";
  import RoundReview from "./RoundReview.svelte";
  import Reactions from "./Reactions.svelte";
  import CoachPanel from "./CoachPanel.svelte";
  import CoiffeurSlate from "./CoiffeurSlate.svelte";

  let { id, phase }: { id: string; phase: "auction" | "online" | null } = $props();

  // The view is keyed by the table id, so the game is made once for its id.
  const game = untrack(() => new TableGame(id, phase));
  let layer: HTMLDivElement;
  let felt: HTMLDivElement;

  $effect(() => {
    if (phase !== game.phase) game.setPhase(phase);
  });

  // A coinche shakes the table (full effects only).
  $effect(() => {
    if (game.shake && settings.effects === "full" && felt) {
      felt.animate([{ transform: "translate(0,0)" }, { transform: "translate(-6px,2px) rotate(-0.4deg)" }, { transform: "translate(5px,-2px) rotate(0.3deg)" }, { transform: "translate(-3px,1px)" }, { transform: "translate(0,0)" }], { duration: 420, easing: "ease-out" });
    }
  });

  // A Jass game wears the faces chosen in Settings (US-220); every other game, and every page off the table, the French ones.
  $effect(() => {
    setDeck(game.info?.variant, settings.cardFaces);
  });

  onMount(() => {
    game.anchors.layer = layer;
    game.load();
  });
  onDestroy(() => {
    setDeck(null, settings.cardFaces);
    game.destroy();
  });

  const placements = ["top", "left", "right"] as const;
  const seatAt = (placement: string) => game.seats.find((seat) => game.placement(seat.index) === placement);

  function openRules() {
    // The tutorial opens in a new tab: this table, and its game, stay as they are (US-251).
    openHelp({ variant: game.info?.variant ?? null, rule: game.turnRule(), hint: game.hintAvailable ? () => game.askHint() : null, tutorial: game.tutorial ? "none" : "tab" });
  }
</script>

<div class={["table-screen", { calling: (Boolean(game.tutorial?.callCoach)) }]}  data-stage={game.stage}>
  <h1 class="visually-hidden">{game.title}</h1>
  <TableHeader {game} onRules={openRules} />

  <div class="felt" bind:this={felt} aria-label={t(game.seatCount === 2 ? "Two-player card table" : game.seatCount === 3 ? "Three-player card table" : "Four-player card table")}>
    <div class="ring" aria-hidden="true"></div>
    {#if game.stage === "lobby" && game.lobby}
      <!-- The lobby is the table: its seats are on the felt, two by two, and the felt takes the height they need. -->
      {#each game.lobby.model.seats as seat (seat.position)}
        <div class="lobby-slot"><LobbySeat {game} {seat} /></div>
      {/each}
    {:else}
      {#each placements as placement (placement)}
        {const seat = $derived(seatAt(placement))}
        {#if seat && seat.name}
          <div class="seat-slot {placement}"><Seat {game} {seat} {placement} /></div>
        {/if}
      {/each}
    {/if}

    <div class="centre" bind:this={game.anchors.centre}>
      {#if game.stage === "play"}
        <span class="trick-count" aria-hidden="true">{t("Trick {0} / {1}", game.completedTricks, game.tricks)}</span>
      {/if}
      <Trick {game} />
      {#if game.stage === "auction" && game.auction?.bidding.upturnedCard && !game.upturnedHidden}
        <!-- Classic Belote: the card to take is turned face up in the middle of the table once the first packets are dealt, and stays until a player takes it. -->
        <div class="upturned-card" aria-hidden="true" in:fly={{ y: settings.effects === "full" ? -90 : 0, duration: 420, opacity: 0 }}>
          <PlayingCard card={game.auction.bidding.upturnedCard} />
        </div>
      {/if}
      {#if game.stage === "play" && game.snapshot?.differenzler?.trumpCard && !game.dealing}
        <!-- Differenzler (US-222): the card that named the trump stays face up until the first card is led. -->
        <div class="upturned-card" aria-hidden="true">
          <PlayingCard card={game.snapshot.differenzler.trumpCard} />
        </div>
      {/if}
    </div>

    {#if game.botLine}
      {const line = $derived(game.botLine)}
      {#key line.key}
        <p class="bot-line {game.placement(line.seat)}" aria-hidden="true" transition:scale={{ start: 0.6, duration: 260 }}>{line.text}</p>
      {/key}
    {/if}

    {#if game.celebration}
      {const moment = $derived(game.celebration)}
      {#key moment.key}
        <div class="celebration" data-kind={moment.kind} aria-hidden="true" in:scale={{ start: 0.3, duration: 520, easing: (x) => 1 - Math.pow(1 - x, 3) * Math.cos(x * 6) * 0.9 }} out:fade={{ duration: 220 }}>
          <strong>{t(MOMENTS[moment.kind].text)}</strong>
          {#if moment.chips.length}
            <span class="moment-chips">{#each moment.chips as chip, index (index)}<span>{chip.kind === "points" ? chip.text : t(chip.text)}</span>{/each}</span>
          {/if}
        </div>
      {/key}
    {/if}

    {#if game.toast}
      {const toast = $derived(game.toast)}
      {#key toast.key}
        <div class="toast {toast.kind}" role="status" in:fly={{ y: -12, duration: 260 }} out:fade={{ duration: 160 }}><SuitText text={toast.text} /></div>
      {/key}
    {/if}

    <Reactions {game} />
  </div>

  <div class="stage-bottom">
    {#if game.tutorial}
      <CoachPanel {game} />
    {/if}
    {#if game.stage === "auction" && game.auction}
      <AuctionPanel {game} />
    {/if}
    {#snippet chipRow()}
    {#if game.declare || game.chips.length}
      <!-- A chip that takes the focus is scrolled fully into the row: the browser left the second one 4 px past the screen's edge. -->
      <div class="chips" transition:fly={{ y: 10, duration: 240 }} onfocusin={(event) => (event.target as HTMLElement).scrollIntoView({ block: "nearest", inline: "nearest" })}>
        {#if game.declare}
          <button class="chip declare" type="button" role="switch" aria-checked={game.declareOn} onclick={() => (game.declareOn = !game.declareOn)}>
            <span class="tick" aria-hidden="true">{game.declareOn ? "✓" : ""}</span>{game.declare.label}
          </button>
        {/if}
        {#each game.chips as chip (chip.id)}
          <button class={["chip", { scored: (chip.scored) }]}  type="button" onclick={() => game.pushToast(chip.detail, "detail")}>{chip.text}</button>
        {/each}
      </div>
    {/if}
    {/snippet}
    {#if game.stage === "play"}
      <!-- The row of chips comes and goes with the declarations and the scores; its room is kept during the play, so that the felt above it does not shrink and grow (US-208). -->
      <div class="chips-slot">{@render chipRow()}</div>
    {:else}
      {@render chipRow()}
    {/if}
    {#if game.seats.length && game.stage !== "lobby" && !(game.stage === "auction" && game.auction?.open)}
      {const me = $derived(game.seats[game.viewer])}
      {#if me}<div class="me"><Seat {game} seat={me} placement="bottom" /></div>{/if}
    {/if}
    {#if game.stage === "lobby" && game.lobby}
      <!-- Under the felt, not over it: the seats stay in view while the code, the rules and Start are read. -->
      <LobbyPanel {game} />
    {/if}
    <Hand {game} />
  </div>

  {#if game.round && game.stage === "play"}
    <RoundResult {game} />
  {/if}
</div>

<div class="deal-layer" bind:this={layer} aria-hidden="true"></div>

{#if game.matchEnd}
  <MatchEnd {game} />
{/if}
{#if game.review && game.snapshot?.board?.roundResult}
  <RoundReview {game} />
{/if}

<Sheet open={Boolean(game.handoff)} variant="cover" dismissible={false} labelledby="handoff-title">
  <div class="handoff">
    <Bee size="4.5rem" />
    <p class="eyebrow">{t("Pass and play")}</p>
    <h2 id="handoff-title">{t("Pass the device to {0}", game.handoff?.name ?? "")}</h2>
    <p>{t("Keep your cards hidden from the other players.")}</p>
    <Button size="lg" onclick={() => game.handoffReady()}>{t("I'm ready")}</Button>
  </div>
</Sheet>

{#if game.coiffeurSlate}
  <Sheet bind:open={game.slateOpen} variant="dialog" labelledby="slate-title">
    <div class="slate-sheet">
      <h2 id="slate-title">{t("The slate")}</h2>
      {#if game.coiffeurDeal}<p class="slate-deal">{t("Deal {0} of {1}", game.coiffeurDeal.deal, game.coiffeurDeal.of)}</p>{/if}
      <CoiffeurSlate slate={game.coiffeurSlate} last={game.slateLast} teams={game.slateTeams} />
      <Button onclick={() => (game.slateOpen = false)}>{t("Close")}</Button>
    </div>
  </Sheet>
{/if}

<Sheet bind:open={game.leave.open} variant="dialog" labelledby="leave-title" describedby="leave-message">
  <div class="leave">
    <h2 id="leave-title">{game.leave.title}</h2>
    <p id="leave-message">{game.leave.message}</p>
    <div class="leave-actions">
      <Button onclick={() => (game.leave.open = false)}>{t("Stay")}</Button>
      <Button variant="danger" onclick={() => game.confirmLeave()}>{t("Leave")}</Button>
    </div>
  </div>
</Sheet>

<HelpSheet />

<style>
  .table-screen {
    position: relative;
    display: grid;
    /* One column as wide as the screen, never wider: an implicit column grows to its widest item, and a WebKit that does not clamp it
       pushed the hand and the reactions button off a 390 px phone. */
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: auto 1fr auto;
    height: 100dvh;
    overflow: hidden;
    padding-block: max(0.5rem, env(safe-area-inset-top)) 0;
    padding-inline: max(0.5rem, env(safe-area-inset-left)) max(0.5rem, env(safe-area-inset-right));
    --hand-cw: clamp(3.9rem, 18.5vw, 6.4rem);
    --trick-cw: clamp(3.5rem, 15vw, 5.4rem);
    /* The room the header, the margins, the notch, the home indicator and the hand take, whatever its size: the auction panel never grows past the rest of the screen. */
    --auction-reserve: calc(8.3rem + var(--hand-cw) * 1.4 + 1.6rem + env(safe-area-inset-top) + env(safe-area-inset-bottom));
  }
  /* In the app shell the page keeps its insets (app.css): the table fills the room between them, not the whole screen. */
  :global(html.in-app) .table-screen {
    height: 100%;
  }
  @media (min-width: 1024px) {
    .table-screen {
      --hand-cw: clamp(5rem, 7.2vw, 7rem);
      --trick-cw: clamp(4.6rem, 6vw, 6.2rem);
      padding: 1rem 1.5rem 0;
    }
  }
  /* A bidding lesson's coach sits above the auction panel (US-244): its room is taken from the panel's, so the hand stays on screen. */
  .table-screen.calling {
    --coach-room: min(9.5rem, 26dvh);
    --auction-reserve: calc(8.3rem + var(--hand-cw) * 1.4 + 1.6rem + env(safe-area-inset-top) + env(safe-area-inset-bottom) + var(--coach-room));
  }
  /* Until the table has arrived, the header has no status row, the bottom has no hand and no bids, and the felt takes all the room they
     will leave it: drawn then, everything below the header would move when they come (a layout shift of 0.33 on a phone, US-208).
     Hidden, the parts keep their place in the layout and show once, where they stay. */
  .table-screen[data-stage="loading"] > :global(:not(h1)) {
    visibility: hidden;
  }
  .felt {
    position: relative;
    margin: 0.4rem 0;
    border-radius: 2.25rem;
    background:
      var(--felt-pattern),
      radial-gradient(70% 60% at 50% 45%, color-mix(in srgb, var(--felt-a) 100%, white 6%), var(--felt-b) 85%);
    box-shadow:
      inset 0 0 0 1px rgb(255 255 255 / 0.08),
      inset 0 0 80px rgb(0 0 0 / 0.45),
      0 30px 60px -30px rgb(0 0 0 / 0.9);
    isolation: isolate;
    min-height: 0;
  }
  @media (min-width: 1024px) {
    .felt {
      margin: 0.75rem auto;
      width: min(100%, 72rem);
      border-radius: 50% / 40%;
    }
  }
  .ring {
    position: absolute;
    inset: 9% 7%;
    border-radius: 50%;
    border: 1.5px solid color-mix(in srgb, var(--ring) 45%, transparent);
    box-shadow: 0 0 40px var(--ring-soft), inset 0 0 40px var(--ring-soft);
    pointer-events: none;
    z-index: -1;
  }
  :global([data-effects="full"]) .ring {
    animation: ring-breathe 6s ease-in-out infinite;
  }
  @keyframes ring-breathe {
    50% {
      box-shadow: 0 0 60px var(--ring-soft), inset 0 0 60px var(--ring-soft);
      border-color: color-mix(in srgb, var(--ring) 70%, transparent);
    }
  }
  .seat-slot {
    position: absolute;
    z-index: 3;
  }
  .seat-slot.top {
    top: 0.6rem;
    left: 50%;
    translate: -50% 0;
  }
  .seat-slot.left {
    top: 42%;
    left: 0.4rem;
    translate: 0 -50%;
  }
  .seat-slot.right {
    top: 42%;
    right: 0.4rem;
    translate: 0 -50%;
  }
  @media (min-width: 1024px) {
    .seat-slot.left {
      left: 3%;
    }
    .seat-slot.right {
      right: 3%;
    }
    .seat-slot.top {
      top: 4%;
    }
  }
  /* The played cards sit over the seats (#666): the seat across the felt, on top of its own card, hid the card of the player who
     sat there, and its points. The centre is lower, so the top card clears most of that seat. */
  .centre {
    position: absolute;
    left: 50%;
    top: 68%;
    translate: -50% -50%;
    width: calc(var(--trick-cw) * 3.2);
    height: calc(var(--trick-cw) * 1.4 * 2.1);
    z-index: 4;
  }
  /* The lobby (US-270) has no trick and no hand: the felt is the seats, two by two, and takes the height they need; the sheet under it
     takes the rest of the screen and scrolls inside. */
  .table-screen[data-stage="lobby"] {
    grid-template-rows: auto auto minmax(0, 1fr);
  }
  .table-screen[data-stage="lobby"] .felt {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    justify-items: center;
    align-content: center;
    gap: 0.6rem 0.5rem;
    padding: 0.9rem 0.5rem;
    width: min(100%, 36rem);
    margin-inline: auto;
    border-radius: 2.25rem;
  }
  .table-screen[data-stage="lobby"] .centre,
  .table-screen[data-stage="lobby"] .stage-bottom :global(.hand) {
    display: none;
  }
  .table-screen[data-stage="lobby"] .stage-bottom {
    min-height: 0;
    overflow-y: auto;
  }
  .upturned-card {
    position: absolute;
    left: 50%;
    top: 50%;
    translate: -50% -50%;
    --cw: calc(var(--trick-cw) * 1.1);
    rotate: -4deg;
    filter: drop-shadow(0 10px 22px rgb(0 0 0 / 0.55)) drop-shadow(0 0 14px rgb(255 200 80 / 0.35));
  }
  .trick-count {
    position: absolute;
    left: 50%;
    bottom: 100%;
    translate: -50% -0.4rem;
    padding: 0.15rem 0.6rem;
    border-radius: 99px;
    font-size: 0.7rem;
    font-weight: 700;
    letter-spacing: 0.06em;
    color: rgb(255 255 255 / 0.55);
    background: rgb(0 0 0 / 0.25);
    white-space: nowrap;
    display: none;
  }
  @media (min-height: 700px) {
    .trick-count {
      display: block;
    }
  }
  .bot-line {
    position: absolute;
    /* Over the seats, under the played cards: a bubble that covered a card hid what the player played (#666). */
    z-index: 3;
    max-width: 11rem;
    padding: 0.55rem 0.8rem;
    border-radius: 1rem;
    font-size: 0.85rem;
    font-weight: 600;
    color: #1b1203;
    background: #fffaf0;
    box-shadow: 0 10px 24px -10px rgb(0 0 0 / 0.7);
  }
  .bot-line.top {
    top: 3.6rem;
    left: 50%;
    translate: -50% 0;
    border-top-left-radius: 0.25rem;
  }
  .bot-line.left {
    bottom: calc(58% + 2.6rem);
    left: 0.6rem;
    border-bottom-left-radius: 0.25rem;
  }
  .bot-line.right {
    bottom: calc(58% + 2.6rem);
    right: 0.6rem;
    border-bottom-right-radius: 0.25rem;
  }
  .bot-line.bottom {
    bottom: 1rem;
    left: 50%;
    translate: -50% 0;
  }
  .celebration {
    position: absolute;
    inset: 0;
    z-index: 8;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 0.6rem;
    pointer-events: none;
  }
  .celebration strong {
    padding: 0.4rem 1.4rem 0.55rem;
    border-radius: 1.2rem;
    font-family: var(--font-display);
    font-size: clamp(2.2rem, 11vw, 4rem);
    font-weight: 800;
    letter-spacing: -0.04em;
    color: #1b1203;
    background: linear-gradient(180deg, var(--color-honey-300), var(--color-honey-600));
    box-shadow: 0 0 0 4px rgb(255 255 255 / 0.15), 0 24px 60px -10px rgb(255 159 28 / 0.8);
    rotate: -4deg;
  }
  .celebration[data-kind="contractLost"] strong {
    color: #fff;
    background: linear-gradient(180deg, #ff8fa3, var(--color-coral-500));
    box-shadow: 0 24px 60px -10px rgb(255 92 122 / 0.7);
  }
  .celebration[data-kind="coincheWon"] strong {
    color: #fff;
    background: linear-gradient(180deg, var(--color-violet-400), var(--color-violet-600));
  }
  .moment-chips {
    display: flex;
    gap: 0.4rem;
  }
  .moment-chips span {
    padding: 0.3rem 0.75rem;
    border-radius: 99px;
    font-weight: 700;
    font-size: 0.85rem;
    color: var(--color-ink);
    background: rgb(0 0 0 / 0.45);
    border: 1px solid rgb(255 255 255 / 0.2);
  }
  .toast {
    position: absolute;
    z-index: 7;
    left: 50%;
    top: 30%;
    translate: -50% 0;
    max-width: min(22rem, 86%);
    padding: 0.6rem 1rem;
    border-radius: 1rem;
    font-size: 0.88rem;
    font-weight: 600;
    text-align: center;
    color: var(--color-ink);
    background: rgb(12 10 26 / 0.88);
    border: 1px solid rgb(255 255 255 / 0.14);
    box-shadow: 0 16px 30px -14px rgb(0 0 0 / 0.9);
    backdrop-filter: blur(10px);
    -webkit-backdrop-filter: blur(10px);
  }
  .toast.hint {
    border-color: rgb(255 194 46 / 0.5);
    color: var(--color-honey-200);
  }
  .stage-bottom {
    position: relative;
    display: grid;
    gap: 0.3rem;
    /* The fanned hand's outer cards hang a few pixels below this box: keep them clear of the home indicator too (nothing is added without one). */
    padding-bottom: calc(max(0.4rem, env(safe-area-inset-bottom)) + min(env(safe-area-inset-bottom), 0.5rem));
  }
  .me {
    display: flex;
    justify-content: center;
    position: relative;
    z-index: 4;
  }
  /* Not on a screen so short that the felt has no room to spare: a phone on its side keeps the row's room only while there are chips. */
  @media (min-height: 500px) {
    .chips-slot {
      min-height: 2.75rem;
    }
  }
  .chips {
    display: flex;
    justify-content: safe center;
    gap: 0.35rem;
    overflow-x: auto;
    scrollbar-width: none;
    padding: 0 0.25rem;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    flex: none;
    gap: 0.35rem;
    min-height: 2.75rem;
    padding: 0 0.75rem;
    border-radius: 99px;
    font-size: 0.8rem;
    font-weight: 650;
    color: var(--color-ink);
    background: rgb(255 255 255 / 0.08);
    border: 1px solid rgb(255 255 255 / 0.14);
  }
  .chip.scored {
    color: #1b1203;
    background: var(--color-honey-400);
  }
  .chip.declare[aria-checked="true"] {
    color: #1b1203;
    background: linear-gradient(180deg, var(--color-honey-300), var(--color-honey-500));
  }
  .tick {
    display: grid;
    place-items: center;
    width: 1.1rem;
    height: 1.1rem;
    border-radius: 0.35rem;
    font-size: 0.75rem;
    background: rgb(0 0 0 / 0.15);
  }
  .handoff {
    display: grid;
    justify-items: center;
    gap: 0.8rem;
    max-width: 22rem;
    padding: 2rem 1rem;
    text-align: center;
  }
  .handoff h2 {
    font-size: 1.9rem;
    font-weight: 800;
  }
  .handoff p:not(.eyebrow) {
    color: var(--color-muted);
  }
  .slate-sheet {
    display: grid;
    gap: 0.6rem;
  }
  .slate-sheet h2 {
    font-size: 1.4rem;
  }
  .slate-deal {
    color: var(--color-muted);
  }
  .leave {
    display: grid;
    gap: 0.8rem;
  }
  .leave h2 {
    font-size: 1.4rem;
  }
  .leave p {
    color: var(--color-muted);
  }
  .leave-actions {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.5rem;
    margin-top: 0.4rem;
  }
  /* Last of the rules, so that it wins over the base rules above it. */
  /* A phone on its side (US-263): the felt takes all the height under the bar, and the hand is laid over its lower edge instead of
     under it, with the player's seat as a chip at its left. The screen is as high as it was: larger text (--text-scale, US-236)
     must not make the cards bigger in it. */
  @media (max-height: 640px) and (orientation: landscape) {
    .table-screen {
      grid-template-rows: auto minmax(0, 1fr);
      /* The felt reaches the bottom of the screen, so it keeps clear of the home indicator itself (the hand's box does the same). */
      padding-bottom: env(safe-area-inset-bottom);
      --hand-cw: clamp(2.9rem / var(--text-scale, 1), 9dvh, 4.2rem / var(--text-scale, 1));
      --trick-cw: clamp(2.8rem / var(--text-scale, 1), 11dvh, 4.2rem / var(--text-scale, 1));
      /* The height of the fan that lies over the felt: what the trick must leave free at the bottom of it. */
      --fan-room: calc(var(--hand-cw) * 1.4 + 0.9rem);
    }
    .stage-bottom {
      position: absolute;
      inset-inline: max(0.5rem, env(safe-area-inset-left)) max(0.5rem, env(safe-area-inset-right));
      bottom: 0;
      /* The box takes no touch: what lies in it does (below), so the reactions button under its right end stays reachable. */
      pointer-events: none;
    }
    /* The row of chips is a full-width box: only its chips take the touch, so the reactions button under its right end stays reachable. */
    .stage-bottom > :global(*) {
      pointer-events: auto;
    }
    .stage-bottom :global(.chips-slot),
    .stage-bottom :global(.chips) {
      pointer-events: none;
    }
    .stage-bottom :global(.chips > *) {
      pointer-events: auto;
    }
    /* The lobby (US-270) has no hand: its sheet takes a column of its own beside the felt, so that the four seats stay in view. */
    .table-screen[data-stage="lobby"] {
      grid-template-rows: auto minmax(0, 1fr);
      grid-template-columns: minmax(0, 1fr) minmax(0, min(24rem, 46vw));
      column-gap: 0.5rem;
    }
    .table-screen[data-stage="lobby"] > :global(.top) {
      grid-column: 1 / -1;
    }
    .table-screen[data-stage="lobby"] .stage-bottom {
      position: relative;
      inset: auto;
      grid-column: 2;
      grid-row: 2;
      align-self: stretch;
      min-height: 0;
      overflow-y: auto;
      margin-block: 0.4rem;
      pointer-events: auto;
    }
    .table-screen[data-stage="lobby"] .felt {
      grid-column: 1;
      grid-row: 2;
    }
    /* The trick is centred between the top seat (3.4rem) and the fan, which is laid over the lower edge of the felt. */
    .centre {
      top: calc((3.4rem + 100% - var(--fan-room)) / 2);
    }
    /* A phone of 320 px high or less on its side (the smallest, held sideways): two cards and their captions no longer fit one above
       the other, so the cards keep the room and the captions go; the seats say who plays. */
    @media (max-height: 360px) {
      .table-screen {
        --trick-cw: calc(2.4rem / var(--text-scale, 1));
      }
      .centre :global(.who) {
        display: none;
      }
    }
    .me {
      position: absolute;
      inset-inline-start: 0;
      bottom: 0.6rem;
      justify-content: flex-start;
    }
  }
</style>
