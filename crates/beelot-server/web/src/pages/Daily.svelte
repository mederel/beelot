<script lang="ts">
  // The Daily hub (US-274): today's deal, your attempt and result, and the Today and Yesterday boards in one place.
  import { CalendarDays } from "@lucide/svelte";
  import { onMount } from "svelte";
  import { api, apiJson, type ApiError } from "$lib/api/client";
  import { formatNumber, t } from "$lib/i18n/i18n.svelte";
  import { account } from "$lib/stores/account.svelte";
  import { goals, goalText } from "$lib/stores/goals.svelte";
  import { navigate } from "$lib/stores/router.svelte";
  import { dailyMineNote, dailyStatus, dailyVariantKey, type DailyInfo } from "$lib/models/small";
  import Button from "$lib/ui/Button.svelte";
  import Card from "$lib/ui/Card.svelte";
  import Segmented from "$lib/ui/Segmented.svelte";

  let day = $state<"today" | "yesterday">("today");
  // The deal card reads today's attempt; the board shows the chosen day.
  let today = $state<DailyInfo | null>(null);
  let board = $state<DailyInfo | null>(null);
  let loading = $state(true);
  let failed = $state(false);
  let offline = $state(false);
  // The server's own message for a refused request (its status is not a connection problem); empty means the generic text.
  let failure = $state("");
  let starting = $state(false);
  let startError = $state("");

  async function load() {
    loading = true;
    failed = false;
    offline = false;
    failure = "";
    try {
      const [now, chosen] = await Promise.all([
        apiJson<DailyInfo>("/api/daily?day=today"),
        day === "today" ? Promise.resolve(null) : apiJson<DailyInfo>("/api/daily?day=yesterday"),
      ]);
      today = now;
      board = chosen ?? now;
    } catch (error) {
      // The wrapper has shown the connection note when the connection was the cause.
      offline = (error as ApiError).network === true;
      // A refused request carries its status: show the server's message, which says what was refused.
      failure = !offline && (error as ApiError).status ? (error as Error).message : "";
      failed = true;
    } finally {
      loading = false;
    }
  }

  async function startDeal() {
    if (starting) return;
    startError = "";
    starting = true;
    try {
      const access = await api.startDaily();
      navigate(`/play/bot/bidding/${access.tableId}`);
    } catch (error) {
      startError = (error as Error).message;
      load();
    } finally {
      starting = false;
    }
  }

  onMount(load);

  const status = $derived(today ? dailyStatus(today, account.signedIn) : null);
  const mine = $derived(today ? dailyMineNote(today.mine) : null);
</script>

<div class="page daily">
  <header>
    <p class="eyebrow">{t("Today's deal")}</p>
    <h1 class="page-title">{t("Daily")}</h1>
  </header>

  {#if goals.ledger}<p class="goal">{goalText()}</p>{/if}

  {#if loading && !today}
    <p class="muted" role="status">{t("Loading the daily deal.")}</p>
  {:else if failed && !today}
    <Card>
      <div class="failure">
        <p role="alert">{offline ? t("You are offline. The deal and the boards need a connection.") : failure || t("Something went wrong. Please try again.")}</p>
        <div class="retry">
          <Button variant="secondary" size="sm" onclick={load}>{t("Retry")}</Button>
        </div>
      </div>
    </Card>
  {:else if today}
    <Card class="deal">
      <h2><CalendarDays size={20} aria-hidden="true" />{t(dailyVariantKey(today))}</h2>
      <p class="muted">{t("The bots play at the Challenging level. The same deal for everyone.")}</p>

      {#if status === "ready" || status === "guest"}
        <Button disabled={starting} onclick={startDeal}>{t("Play today's deal")}</Button>
        {#if status === "guest"}
          <p class="note">{t("Guests can play it but are not ranked.")}</p>
        {:else}
          <p class="note">{t("Your first attempt of the day is ranked.")}</p>
        {/if}
      {:else if status === "open"}
        <p class="note">{t("Your attempt is open. Finish it or wait for tomorrow's deal.")}</p>
      {:else if status === "played" && today.mine?.score != null}
        <p class="result">{t("Your score: {0}", formatNumber(today.mine.score))}</p>
        {#if mine}<p class="mine" role="status">{t(mine.text, ...mine.values.map((value) => formatNumber(value)))}</p>{/if}
      {/if}

      {#if startError}<p role="alert">{startError}</p>{/if}
    </Card>

    <Card>
      <h2>{t("Boards")}</h2>
      <Segmented name="daily-day" label={t("Day")} size="sm" bind:value={day} onchange={load} options={[{ value: "today", label: t("Today") }, { value: "yesterday", label: t("Yesterday") }]} />

      {#if loading}
        <p class="muted" role="status">{t("Loading the daily deal.")}</p>
      {:else if failed}
        <div class="failure">
          <p role="alert">{offline ? t("You are offline. The deal and the boards need a connection.") : failure || t("Something went wrong. Please try again.")}</p>
          <div class="retry">
            <Button variant="secondary" size="sm" onclick={load}>{t("Retry")}</Button>
          </div>
        </div>
      {:else if board && board.rows.length === 0}
        <p class="muted">{t("No score yet for this day.")}</p>
      {:else if board}
        <table class="data-table">
          <thead><tr><th scope="col">#</th><th scope="col">{t("Player")}</th><th scope="col">{t("Score")}</th></tr></thead>
          <tbody>
            {#each board.rows as row (row.rank)}<tr><th scope="row">{formatNumber(row.rank)}</th><td>{row.name}</td><td>{formatNumber(row.score)}</td></tr>{/each}
          </tbody>
        </table>
      {/if}
      <p class="note">{t("The same deal for everyone, one try a day for signed-in players. Guests can play it but are not ranked.")}</p>
    </Card>
  {/if}
</div>

<style>
  .daily {
    display: grid;
    gap: 1rem;
  }
  .daily h2 {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 1.2rem;
  }
  .muted {
    color: var(--color-muted);
  }
  .failure {
    display: grid;
    gap: 0.9rem;
    justify-items: start;
  }
  .failure p {
    margin: 0;
    line-height: 1.5;
    font-weight: 600;
  }
  .retry {
    margin-top: 0.25rem;
  }
  .note {
    color: var(--color-faint);
    font-size: 0.82rem;
  }
  .result {
    font-family: var(--font-display);
    font-weight: 750;
    font-size: 1.3rem;
  }
  .mine {
    padding: 0.7rem 1rem;
    border-radius: 1rem;
    color: var(--text-honey-pale);
    background: rgb(var(--amber-rgb) / 0.1);
    border: 1px solid rgb(var(--amber-rgb) / 0.25);
    font-weight: 600;
  }
</style>
