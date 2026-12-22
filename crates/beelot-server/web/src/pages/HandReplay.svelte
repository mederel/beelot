<script lang="ts">
  // A hand shared by a link (US-234), opened without an account: step through the round card by card and, at any card,
  // tap another card of the player to move to see what the bots would have done (the "what if").
  import { onMount } from "svelte";
  import { ChevronLeft, ChevronRight } from "@lucide/svelte";
  import { api, type ApiError } from "$lib/api/client";
  import { cardName, formatNumber, t } from "$lib/i18n/i18n.svelte";
  import { cardText, parseCard, SEATS, stepCount, stepOf, trickExplanation, type SharedHand } from "$lib/models/hand-replay";
  import PlayingCard from "$lib/cards/PlayingCard.svelte";
  import Button from "$lib/ui/Button.svelte";

  let { token }: { token: string } = $props();

  let hand = $state<SharedHand | null>(null);
  let missing = $state(false);
  let step = $state(0);
  let answer = $state<any>(null);
  let refusal = $state("");

  onMount(async () => {
    try {
      hand = await api.sharedHand(token);
    } catch (error) {
      if ((error as ApiError).status === 404) missing = true;
    }
  });

  const view = $derived(hand ? stepOf(hand, step) : null);
  const seatNames = $derived([t("North"), t("East"), t("South"), t("West")]);
  // The seat that won the last complete trick, in words, once a trick is finished (US-272).
  const explanation = $derived(hand && view && view.trick.length === SEATS ? trickExplanation(hand, view.trickNumber) : null);

  let shared = $state(false);
  // The same link as the review's Share hand: a messenger gets it when there is one, else it is copied (US-234).
  async function share() {
    try {
      const url = location.href;
      if (navigator.share) await navigator.share({ url });
      else await navigator.clipboard.writeText(url);
      shared = true;
    } catch {
      /* cancelled, or nothing can share it: the button stays */
    }
  }

  function go(by: number) {
    answer = null;
    refusal = "";
    step = Math.min(stepCount(hand!), Math.max(0, step + by));
  }

  async function tryCard(card: string) {
    if (!view?.place) return;
    refusal = "";
    try {
      answer = await api.whatIf(token, { ...view.place, card });
    } catch (error) {
      answer = null;
      refusal = (error as ApiError).message;
    }
  }
</script>

<div class="page replay">
  <header class="head">
    <h1 class="page-title">{t("Shared hand")}</h1>
  </header>
  {#if missing}
    <p class="glass note" role="alert">{t("This hand no longer exists.")}</p>
  {:else if hand && view}
    <div class="glass board">
      {#each view.hands as cards, seat (seat)}
        <section class="hand" class:turn={seat === view.next}>
          <h2>{seatNames[seat]}</h2>
          <div class="cards">
            {#each cards as card (cardText(card))}
              {#if seat === view.next}
                <button type="button" class="try" aria-label={cardName(card)} onclick={() => tryCard(cardText(card))}><PlayingCard {card} label={false} /></button>
              {:else}
                <PlayingCard {card} />
              {/if}
            {/each}
          </div>
        </section>
      {/each}
      <section class="trick" aria-label={t("Trick {0} of {1}", view.trickNumber, hand.tricks.length)}>
        {#each view.trick as { seat, card } (cardText(card))}
          <div class="slot"><small>{seatNames[seat]}</small><PlayingCard {card} /></div>
        {/each}
      </section>
    </div>
    <p class="status" role="status" aria-live="polite">{view.trickNumber === 0 ? t("Deal") : t("Trick {0} of {1}", view.trickNumber, hand.tricks.length)}</p>
    {#if explanation}<p class="explain">{t("{0} takes trick {1}.", seatNames[explanation.winner], view.trickNumber)}</p>{/if}
    <div class="actions">
      <Button variant="secondary" disabled={step === 0} onclick={() => go(-1)}><ChevronLeft size={18} aria-hidden="true" />{t("Previous")}</Button>
      <Button disabled={view.next === null} onclick={() => go(1)}>{t("Next")}<ChevronRight size={18} aria-hidden="true" /></Button>
    </div>
    <div class="share"><Button variant="ghost" onclick={share}>{shared ? t("Copied") : t("Share hand")}</Button></div>
    {#if view.next !== null}<p class="muted">{t("Tap one of the cards to see what would have happened.")}</p>{/if}
    {#if refusal}<p class="note" role="alert">{refusal}</p>{/if}
    {#if answer}
      <section class="glass what-if" aria-live="polite">
        <h2>{t("What if")}</h2>
        <p>{t("Card points: North–South {0}, East–West {1}", formatNumber(answer.points.northSouth), formatNumber(answer.points.eastWest))}</p>
        <div class="rows">
          {#each answer.tricks.slice(view.place!.trick) as trick, index (index)}
            <div class="row">{#each trick.cards as { card } (card)}<PlayingCard card={parseCard(card)} />{/each}</div>
          {/each}
        </div>
        <Button variant="ghost" onclick={() => go(0)}>{t("Original round")}</Button>
      </section>
    {:else}
      <p class="muted">{t("Card points: North–South {0}, East–West {1}", formatNumber(hand.points.northSouth), formatNumber(hand.points.eastWest))}</p>
    {/if}
  {/if}
</div>

<style>
  .replay {
    min-height: 100dvh;
    display: flex;
    flex-direction: column;
  }
  .explain {
    font-weight: 600;
  }
  .share {
    display: flex;
    justify-content: center;
  }
  .board {
    display: grid;
    gap: 0.6rem;
    padding: 0.8rem;
    --cw: clamp(1.7rem, 8.5vw, 2.6rem);
  }
  .hand h2 {
    font-size: 0.8rem;
  }
  .hand.turn h2 {
    color: var(--accent, gold);
  }
  .cards,
  .trick,
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem;
  }
  .slot {
    display: grid;
    justify-items: center;
  }
  /* The cards to tap are wide enough for a finger: 44 px. */
  .hand.turn {
    --cw: 2.8rem;
  }
  .try {
    min-width: 2.75rem;
    min-height: 2.75rem;
    padding: 0;
    border-radius: 0.4rem;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 0.6rem;
    margin-block: 0.6rem;
  }
  .what-if {
    display: grid;
    gap: 0.5rem;
    padding: 0.8rem;
    --cw: clamp(1.5rem, 7vw, 2.2rem);
  }
  .rows {
    display: grid;
    gap: 0.4rem;
  }
</style>
