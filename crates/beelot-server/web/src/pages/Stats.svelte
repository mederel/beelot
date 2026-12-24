<script lang="ts">
  // Progress (US-024, US-068, US-124, US-276): Overview at /stats and Matches at /stats?panel=matches. A guest is offered to
  // sign in, with the public pages one link away; a signed-in player sees the record, the rating and its history, the
  // contracts and the matches.
  import { Flame, Swords, Trophy, Target } from "@lucide/svelte";
  import { onMount } from "svelte";
  import { fly } from "$lib/ui/motion";
  import { apiJson, type ApiError } from "$lib/api/client";
  import { formatNumber, language, localized, t } from "$lib/i18n/i18n.svelte";
  import { ratingRows, sparklinePoints, statsPanel, type RatingRow } from "$lib/models/small";
  import { kindRows, showChart, trendPoints, type MistakeWeek } from "$lib/models/mistake-trend";
  import { HINT_REASONS } from "../table/game.svelte";
  import { goals, goalText } from "$lib/stores/goals.svelte";
  import MatchList from "$lib/features/progress/MatchList.svelte";
  import { labelKey } from "$lib/features/progress/labels";
  import { route } from "$lib/stores/router.svelte";
  import Segmented from "$lib/ui/Segmented.svelte";
  import Button from "$lib/ui/Button.svelte";
  import SignInPanel from "./SignInPanel.svelte";
  import ProgressTabs from "./ProgressTabs.svelte";

  let view = $state<"loading" | "guest" | "empty" | "offline" | "error" | "ready">("loading");
  let ratingsFailed = $state(false);
  let stats = $state<any>(null);
  let ratings = $state<RatingRow[]>([]);
  let panel = $state<"overall" | "variant" | "difficulty">("overall");
  let signIn = $state(false);

  const label = (key: string) => t(labelKey(key));
  const percent = (value: number | null | undefined) => (value == null ? "—" : `${formatNumber(value)} %`);

  const matchesPanel = $derived(route().params.panel === "matches");
  // The two addresses are one view: the router does not scroll, so the panel starts at its top.
  let previous: boolean | null = null;
  $effect(() => {
    if (previous !== null && previous !== matchesPanel) window.scrollTo({ top: 0 });
    previous = matchesPanel;
  });

  async function load() {
    view = "loading";
    try {
      stats = await apiJson("/api/statistics");
    } catch (error) {
      stats = null;
      const failure = error as ApiError;
      view = failure.status === 401 ? "guest" : failure.network ? "offline" : "error";
      return;
    }
    if (!stats) {
      view = "error";
      return;
    }
    if (stats.overall.played === 0) {
      view = "empty";
      return;
    }
    view = "ready";
    await loadRatings();
  }

  async function loadRatings() {
    ratingsFailed = false;
    try {
      ratings = ratingRows((await apiJson("/api/ratings")).ratings);
    } catch {
      // The record is still shown.
      ratingsFailed = true;
    }
  }

  onMount(load);

  const facts = $derived.by(() => {
    if (!stats) return [];
    const contracts = stats.contracts;
    return [
      ["Contracts taken by your team", formatNumber(contracts.taken)],
      ["Contracts made", contracts.taken === 0 ? "—" : t("{0} ({1})", formatNumber(contracts.made), percent(Math.round((100 * contracts.made) / contracts.taken)))],
      ["Coinches by your team", t("{0}, {1} defeated the contract", formatNumber(contracts.coinchesByTeam), formatNumber(contracts.coinchesByTeamWon))],
      ["Coinches against your team", t("{0}, {1} defeated your contract", formatNumber(contracts.coinchesAgainstTeam), formatNumber(contracts.coinchesAgainstTeamWon))],
      ["Capots", formatNumber(contracts.capots)],
      ["Belotes", formatNumber(contracts.belotes)],
      ["Average points per round", stats.averagePointsPerRound == null ? "—" : formatNumber(stats.averagePointsPerRound)]
    ];
  });
  const winRate = $derived(stats?.overall?.winRate ?? 0);
  // The costly cards of the rounds played alone (US-243); an older server sends none.
  const weeks = $derived<MistakeWeek[]>(stats?.mistakes?.weeks ?? []);
  const kinds = $derived(kindRows(stats?.mistakes?.kinds));
  const points = $derived(trendPoints(weeks, 300, 60));
  const weekDate = (week: string) => new Intl.DateTimeFormat(language(), { dateStyle: "medium", timeZone: "UTC" }).format(new Date(`${week}T00:00:00Z`));
  const rate = (value: number) => formatNumber(Math.round(value * 100) / 100);
</script>

<div class="page stats">
  <header class="head">
    <ProgressTabs current={matchesPanel ? "matches" : "overview"} />
    <p class="eyebrow">{t("Your progress")}</p>
    <h1 class="page-title">{matchesPanel ? t("Matches") : t("My statistics")}</h1>
    {#if goals.ledger && !matchesPanel}<p class="goal"><Flame size={18} aria-hidden="true" />{goalText()}</p>{/if}
  </header>

  {#if view === "loading"}
    <p class="muted" role="status">{t("Loading your statistics.")}</p>
  {:else if view === "guest"}
    <section class="card glass" in:fly={{ y: 12, duration: 300 }}>
      <h2>{localized({ code: "sign-in-statistics" }, "Sign in to see your statistics.")}</h2>
      <p class="muted">{t("Create an account with a passkey to keep your results and see your progress here.")}</p>
      {#if signIn}<SignInPanel ondone={load} />{:else}<Button variant="secondary" onclick={() => (signIn = true)}>{t("Sign in")}</Button>{/if}
      <div class="ways">
        <Button variant="link" href="/leaderboard">{t("See the rankings")}</Button>
        <Button variant="link" href="/daily">{t("See the daily deal")}</Button>
      </div>
    </section>
  {:else if view === "empty"}
    <p class="card glass muted">{t("No finished matches yet. Finish a match while signed in and it will appear here.")}</p>
  {:else if view === "offline" || view === "error"}
    <section class="card glass">
      <p class="muted" role="alert">{view === "offline" ? t("You are offline. Your matches and statistics need a connection.") : t("Something went wrong. Please try again.")}</p>
      <Button variant="secondary" size="sm" onclick={load}>{t("Retry")}</Button>
    </section>
  {:else if view === "ready" && stats && matchesPanel}
    <p class="note">{t("Your last {0} matches.", formatNumber(20))}</p>
    <MatchList matches={stats.recentMatches} />
  {:else if view === "ready" && stats}
    <section class="overview" aria-label={t("Match record")} in:fly={{ y: 12, duration: 300 }}>
      <div class="ring glass" style:--rate={winRate}>
        <svg viewBox="0 0 120 120" aria-hidden="true"><circle class="track" cx="60" cy="60" r="50" /><circle class="value" cx="60" cy="60" r="50" pathLength="100" /></svg>
        <span><strong class="tabular">{percent(stats.overall.winRate)}</strong><small>{t("Win rate")}</small></span>
      </div>
      <div class="tiles">
        <p class="tile glass"><Swords size={18} aria-hidden="true" /><strong class="tabular">{formatNumber(stats.overall.played)}</strong><span>{t("Matches played")}</span></p>
        <p class="tile glass"><Trophy size={18} aria-hidden="true" /><strong class="tabular">{formatNumber(stats.overall.won)}</strong><span>{t("Wins")}</span></p>
        <p class="tile glass"><Target size={18} aria-hidden="true" /><strong class="tabular">{formatNumber(stats.overall.lost)}</strong><span>{t("Losses")}</span></p>
      </div>
    </section>

    <Segmented name="stats-view" label={t("Record")} bind:value={panel} options={[{ value: "overall", label: t("Overall") }, { value: "variant", label: t("By variant") }, { value: "difficulty", label: t("By bot difficulty") }]} />

    {#if statsPanel(panel) !== "overall"}
      {const rows = $derived(panel === "variant" ? stats.byVariant : stats.byDifficulty)}
      <section class="card glass" in:fly={{ y: 8, duration: 250 }}>
        <h2>{t(panel === "variant" ? "By variant" : "Solo games by difficulty")}</h2>
        <div class="scroll">
          <table class="data-table">
            <thead><tr><th scope="col"></th><th scope="col">{t("Played")}</th><th scope="col">{t("Wins")}</th><th scope="col">{t("Losses")}</th><th scope="col">{t("Win rate")}</th></tr></thead>
            <tbody>
              {#each rows as record (record.key)}
                <tr><th scope="row">{label(record.key)}</th><td>{formatNumber(record.played)}</td><td>{formatNumber(record.won)}</td><td>{formatNumber(record.lost)}</td><td>{percent(record.winRate)}</td></tr>
              {/each}
            </tbody>
          </table>
        </div>
      </section>
    {/if}

    {#if ratingsFailed}
      <section class="card glass">
        <h2>{t("Rating")}</h2>
        <p class="muted" role="alert">{t("Your rating could not be loaded.")}</p>
        <Button variant="secondary" size="sm" onclick={loadRatings}>{t("Retry")}</Button>
      </section>
    {:else if ratings.length}
      <section class="card glass">
        <h2>{t("Rating")}</h2>
        <div class="ratings">
          {#each ratings as row (row.variant)}
            <div class="rating">
              <span class="muted">{label(row.variant)}</span>
              <strong class="tabular">{row.provisional ? t("{0} ± {1} (provisional)", formatNumber(row.rating), formatNumber(row.deviation)) : t("{0} ± {1}", formatNumber(row.rating), formatNumber(row.deviation))}</strong>
              <small class="muted">{t("Matches")}: {formatNumber(row.matches)}</small>
              {#if row.history.length > 1}
                <svg class="spark" viewBox="0 0 200 40" role="img" aria-label={t("Rating history, {0}: from {1} to {2}", label(row.variant), formatNumber(row.history[0].rating), formatNumber(row.history[row.history.length - 1].rating))}>
                  <polyline points={sparklinePoints(row.history, 200, 40)} />
                </svg>
              {/if}
            </div>
          {/each}
        </div>
        <p class="note">{t("Public matches with only human players change your rating (Glicko-2). A rating stays provisional until its uncertainty is small.")}</p>
      </section>
    {/if}

    <section class="card glass" aria-labelledby="mistakes-title">
      <h2 id="mistakes-title">{t("My mistakes")}</h2>
      {#if weeks.length === 0}
        <p class="muted">{t("Play a few solo rounds while signed in and your progress appears here.")}</p>
      {:else}
        {#if showChart(weeks)}
          <svg class="trend" viewBox="-6 -6 312 72" role="img" aria-label={t("Costly cards per round, by week: from {0} to {1}", rate(points[0].rate), rate(points[points.length - 1].rate))}>
            <polyline points={points.map((point) => `${point.x.toFixed(1)},${point.y.toFixed(1)}`).join(" ")} />
            {#each points as point (point.week)}<circle cx={point.x} cy={point.y} r="3" />{/each}
          </svg>
        {:else}
          <p class="note">{t("The chart appears once you have played in three different weeks.")}</p>
        {/if}
        <div class="scroll">
          <table class="data-table">
            <caption class="visually-hidden">{t("Costly cards per round, by week")}</caption>
            <thead><tr><th scope="col"></th><th scope="col">{t("Rounds")}</th><th scope="col">{t("Costly cards")}</th><th scope="col">{t("Per round")}</th><th scope="col">{t("Points lost")}</th></tr></thead>
            <tbody>
              {#each weeks as row (row.week)}
                <tr><th scope="row">{t("Week of {0}", weekDate(row.week))}</th><td>{formatNumber(row.rounds)}</td><td>{formatNumber(row.costly)}</td><td>{rate(row.costly / row.rounds)}</td><td>{formatNumber(row.pointsLost)}</td></tr>
              {/each}
            </tbody>
          </table>
        </div>
        {#if kinds.length}
          <h3>{t("What you miss most often")}</h3>
          <ul class="kinds">
            {#each kinds as kind (kind.reason)}<li>{t("{0} ({1})", t(HINT_REASONS[kind.reason] ?? "The best card for the rest of the round"), formatNumber(kind.count))}</li>{/each}
          </ul>
        {/if}
        <p class="note">{t("Rounds analysed: {0}", formatNumber(stats.mistakes.analysedRounds))}{#if stats.mistakes.partialRounds > 0}{" · "}{t("Analysed only in part: {0}", formatNumber(stats.mistakes.partialRounds))}{/if}</p>
      {/if}
    </section>

    <section class="card glass">
      <h2>{t("Contracts")}</h2>
      <dl class="facts">
        {#each facts as [term, value] (term)}<div><dt>{t(term)}</dt><dd class="tabular">{value}</dd></div>{/each}
      </dl>
    </section>

    <section class="card glass">
      <h2>{t("Recent matches")}</h2>
      <MatchList matches={stats.recentMatches.slice(0, 5)} />
      <Button variant="link" href="/stats?panel=matches">{t("All matches")}</Button>
    </section>
  {/if}
</div>

<style>
  .stats {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 1.1rem;
  }
  .head {
    display: grid;
    gap: 0.6rem;
    justify-items: start;
  }
  .goal {
    display: inline-flex;
    align-items: center;
    min-height: 2.75rem;
    gap: 0.4rem;
    color: var(--text-honey-soft);
    font-weight: 600;
  }
  .card {
    display: grid;
    gap: 0.8rem;
    padding: 1.25rem;
    border-radius: 1.5rem;
  }
  .card h2 {
    font-size: 1.2rem;
    font-weight: 700;
  }
  .ways {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
  }
  .muted {
    color: var(--color-muted);
  }
  .overview {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 0.75rem;
  }
  /* On a 320 px screen the ring and the three tiles do not fit side by side: the tiles go under the ring. */
  @media (max-width: 24rem) {
    .overview {
      grid-template-columns: minmax(0, 1fr);
    }
    .ring {
      justify-self: center;
    }
  }
  .ring {
    position: relative;
    display: grid;
    place-items: center;
    width: 9.5rem;
    aspect-ratio: 1;
    border-radius: 1.5rem;
  }
  .ring svg {
    position: absolute;
    inset: 0.75rem;
    rotate: -90deg;
  }
  .ring circle {
    fill: none;
    stroke-width: 10;
    stroke-linecap: round;
  }
  .track {
    stroke: rgb(var(--tint) / 0.08);
  }
  .value {
    stroke: var(--color-honey-500);
    stroke-dasharray: var(--rate) 100;
    filter: drop-shadow(0 0 8px rgb(var(--amber-rgb) / 0.6));
  }
  .ring span {
    display: grid;
    text-align: center;
  }
  .ring strong {
    font-family: var(--font-display);
    font-size: 1.6rem;
  }
  .ring small {
    color: var(--color-muted);
    font-size: 0.75rem;
  }
  .tiles {
    display: grid;
    gap: 0.5rem;
  }
  .tile {
    display: grid;
    grid-template-columns: auto auto 1fr;
    align-items: center;
    gap: 0.6rem;
    padding: 0.6rem 0.9rem;
    border-radius: 1rem;
  }
  .tile :global(svg) {
    color: var(--text-honey);
  }
  .tile strong {
    font-family: var(--font-display);
    font-size: 1.3rem;
  }
  .tile span {
    color: var(--color-muted);
    font-size: 0.85rem;
  }
  .scroll {
    overflow-x: auto;
    margin: 0 -0.5rem;
  }
  .ratings {
    display: grid;
    gap: 0.75rem;
  }
  @media (min-width: 720px) {
    .ratings {
      grid-template-columns: 1fr 1fr;
    }
  }
  .rating {
    display: grid;
    gap: 0.2rem;
    padding: 0.9rem;
    border-radius: 1rem;
    background: rgb(var(--tint) / 0.04);
  }
  .rating strong {
    font-family: var(--font-display);
    font-size: 1.3rem;
  }
  .spark {
    width: 100%;
    height: 3rem;
    margin-top: 0.4rem;
  }
  .spark polyline {
    fill: none;
    stroke: var(--color-violet-400);
    stroke-width: 2.5;
    stroke-linejoin: round;
    stroke-linecap: round;
  }
  .trend {
    width: 100%;
    height: 6rem;
  }
  .trend polyline {
    fill: none;
    stroke: var(--color-violet-400);
    stroke-width: 2.5;
    stroke-linejoin: round;
    stroke-linecap: round;
  }
  .trend circle {
    fill: var(--color-violet-400);
  }
  .kinds {
    margin: 0;
    padding-left: 1.2rem;
  }
  .note {
    color: var(--color-faint);
    font-size: 0.82rem;
  }
  .facts {
    display: grid;
    gap: 0.25rem;
  }
  .facts div {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.6rem 0;
    border-bottom: 1px solid rgb(var(--tint) / 0.06);
  }
  dt {
    color: var(--color-muted);
  }
  dd {
    font-weight: 650;
    text-align: end;
  }
</style>
