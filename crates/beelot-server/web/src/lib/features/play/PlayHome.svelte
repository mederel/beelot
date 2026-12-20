<script lang="ts">
  // Play Home (US-268): the matches to resume (US-122, US-145), the usual game dealt in one tap, the way to choose another,
  // the daily deal (US-150), recent games, the goal line (US-113) and the tutorial banner (US-104).
  import { ArrowRight, CalendarDays, Globe, Repeat2, Sparkles, Users, X } from "@lucide/svelte";
  import Avatar from "$lib/avatars/Avatar.svelte";
  import { BOT_LEVELS } from "$lib/models/bot-levels";
  import { createDealController, type DealState } from "$lib/features/play/deal-controller";
  import { usualGame } from "$lib/features/play/home-model";
  import { canRemember, local } from "$lib/storage";
  import { seatCountOf } from "$lib/models/seat-count";
  import { readRecent } from "$lib/models/setup-memory";
  import { catalogOf } from "$lib/models/variant-catalog";
  import { fly, scale } from "$lib/ui/motion";
  import { onMount } from "svelte";
  import { api, apiJson, ApiError, setPrivateSession } from "$lib/api/client";
  import { t, formatNumber, language, localized } from "$lib/i18n/i18n.svelte";
  import { ONLINE_REFRESH_MS, playersOnline } from "$lib/models/players-online";
  import { forgetOnlineResume, forgetResume, onlineResumeCard, readOnlineResumes, readResume, resumeCard, type OnlineResumeCard, type ResumeCard } from "$lib/models/home-status";
  import { dailyCard, type DailyInfo } from "$lib/models/small";
  import { markTutorialSeen } from "$lib/models/prefs";
  import { versionView } from "$lib/models/version";
  import ReportLink from "$lib/ui/ReportLink.svelte";
  import { account, defaultPlayerName, refreshTutorialBanner } from "$lib/stores/account.svelte";
  import { goals, goalText } from "$lib/stores/goals.svelte";
  import { navigate } from "$lib/stores/router.svelte";
  import { settings } from "$lib/stores/settings.svelte";
  import Button from "$lib/ui/Button.svelte";
  import CodeBoxes from "$lib/ui/CodeBoxes.svelte";
  import PlayingCard from "$lib/cards/PlayingCard.svelte";
  import Bee from "$lib/brand/Bee.svelte";
  import Logo from "$lib/brand/Logo.svelte";

  let resume = $state<ResumeCard | null>(null);

  // The score on a resume card: both teams', or in Differenzler (US-222) the deal and the viewer's penalty points.
  const scoreLine = ({ variantLabel, yours, theirs, individual }: ResumeCard | OnlineResumeCard) =>
    individual
      ? t("{0} · deal {1} of {2}, your penalty points {3}", t(variantLabel), individual.deal, individual.of, formatNumber(individual.total))
      : t("{0} · your team {1}, theirs {2}", t(variantLabel), formatNumber(yours), formatNumber(theirs));
  let online = $state<OnlineResumeCard[]>([]);
  let daily = $state<ReturnType<typeof dailyCard> | null>(null);
  let message = $state("");
  let version = $state<{ text: string; href: string | null } | null>(null);
  let dailyBusy = $state(false);

  const heroCards = [
    { rank: "J", suit: "HEARTS" },
    { rank: "9", suit: "CLUBS" },
    { rank: "A", suit: "SPADES" },
    { rank: "10", suit: "DIAMONDS" },
    { rank: "K", suit: "HEARTS" }
  ] as const;

  // A table that is gone is forgotten; one that cannot be reached is kept, with Retry.
  let unreachable = $state<string[]>([]);
  async function reach<T>(tableId: string, card: () => Promise<T | null>, drop: () => void): Promise<T | null> {
    try {
      const model = await card();
      if (!model) drop();
      return model;
    } catch (error) {
      if ((error as ApiError).status === 404) drop();
      else unreachable = [...unreachable, tableId];
      return null;
    }
  }

  async function loadResumes() {
    unreachable = [];
    const record = readResume(local);
    resume = record ? await reach(record.tableId, async () => resumeCard(await api.table(record.tableId)), () => forgetResume(local)) : null;
    const cards: OnlineResumeCard[] = [];
    for (const other of readOnlineResumes(local)) {
      const model = await reach(other.tableId, async () => onlineResumeCard(await api.table(other.tableId)), () => forgetOnlineResume(local, other.tableId));
      if (model) cards.push(model);
    }
    online = cards;
  }

  function forgetUnreachable(tableId: string) {
    if (readResume(local)?.tableId === tableId) forgetResume(local);
    forgetOnlineResume(local, tableId);
    unreachable = unreachable.filter((id) => id !== tableId);
  }

  const usual = $derived(usualGame(local, language()));
  const recent = readRecent(local);
  const remembers = canRemember(local);
  const modeNames = { solo: "Solo", pass: "Pass and play", crew: "Crew" } as const;
  // The mode, and the bots and the target of a game that has them.
  const details = $derived(
    [
      t(modeNames[usual.mode]),
      usual.mode !== "crew" && t(BOT_LEVELS.find((level) => level.value === usual.setup.difficulty)!.title),
      usual.mode !== "crew" && usual.setup.target && formatNumber(usual.setup.target)
    ]
      .filter(Boolean)
      .join(" · ")
  );

  let dealing = $state<DealState>({ status: "idle", message: "", canRetry: false, notRemembered: false });
  const controller = createDealController({ createTable: api.createTable, storage: local, navigate, setPrivateSession, onchange: (state) => (dealing = state) });
  function dealNow() {
    // Pass and play needs two names before the server takes it: partners, to be renamed in the setup.
    const seats = seatCountOf(usual.setup.variant, usual.setup.players) === 2 ? [t("First player"), t("Second player"), "", ""] : [t("First player"), "", t("Second player"), ""];
    const names = usual.mode === "pass" ? { seats } : { playerName: defaultPlayerName() };
    void controller.deal(usual.setup, usual.mode, names);
  }
  const resumable = $derived(Boolean(resume) || online.length > 0);
  const share = (points: number, target: number) => Math.min(points, target);

  async function loadDaily() {
    try {
      daily = dailyCard(await apiJson<DailyInfo>("/api/daily?day=today"));
    } catch {
      daily = null;
    }
  }

  async function startDaily() {
    if (!daily?.canStart || dailyBusy) return;
    message = "";
    dailyBusy = true;
    try {
      const access = await api.startDaily();
      navigate(`/play/bot/bidding/${access.tableId}`);
    } catch (error) {
      message = (error as Error).message;
      loadDaily();
    } finally {
      dailyBusy = false;
    }
  }

  function forget(tableId: string) {
    forgetOnlineResume(local, tableId);
    online = online.filter((card) => card.tableId !== tableId);
  }

  // A friend's code (US-252): the invite link's own page takes it from here, so there is one way to join a table.
  let code = $state("");
  function openInvite(event: SubmitEvent) {
    event.preventDefault();
    navigate(`/join/${code}`);
  }

  function dismissTutorial() {
    markTutorialSeen(local);
    refreshTutorialBanner();
  }

  // Players online (US-247): asked again every half minute while the page is in view; an answer that fails or makes no
  // sense hides the line instead of showing an old number.
  let playersNow = $state<number | null>(null);
  function loadPlayersOnline() {
    if (document.hidden) return;
    apiJson("/api/lobby/activity")
      .then((body) => (playersNow = playersOnline(body)))
      .catch(() => (playersNow = null));
  }

  onMount(() => {
    loadResumes();
    loadDaily();
    loadPlayersOnline();
    const refresh = setInterval(loadPlayersOnline, ONLINE_REFRESH_MS);
    document.addEventListener("visibilitychange", loadPlayersOnline);
    apiJson("/api/version")
      .then((info) => {
        version = versionView(info);
        // The browser's share of the traces (US-158) is only loaded when the operator turned it on.
        if (info?.browserTraces === true) import("$lib/models/telemetry").then((module) => module.install(window));
      })
      .catch(() => {});
    return () => {
      controller.dispose();
      clearInterval(refresh);
      document.removeEventListener("visibilitychange", loadPlayersOnline);
    };
  });

  const shortcuts = [
    { href: "/leaderboard", icon: CalendarDays, title: "Daily", tone: "violet" },
    { href: "/play/local", icon: Repeat2, title: "Pass and play", tone: "mint" },
    { href: "/online/private", icon: Users, title: "Tables", tone: "honey" },
    { href: "/online/public", icon: Globe, title: "Find a game", tone: "coral" }
  ];
  const full = $derived(settings.effects === "full");
</script>

<div class="page home">
  <header class="top">
    <span class="mobile-logo"><Logo size="md" /></span>
  </header>

  <h1 class="visually-hidden">{t("Play")}</h1>
  <!-- The line keeps its place while the count is unknown, so that the answer moves nothing below it. -->
  <p class="online" data-testid="players-online">
    {#if playersNow !== null}<span class="dot" aria-hidden="true"></span>{localized({ code: "players-online", params: { count: playersNow } })}{/if}
  </p>

  <div class="status-cards">
    {#if resume}
      <a class="status-card resume primary-action" href={resume.path} in:fly={{ y: 16, duration: 320 }}>
        <span class="icon"><Sparkles size={20} aria-hidden="true" /></span>
        <span class="copy"><strong>{t("Resume your match")}</strong><small>{scoreLine(resume)}</small>{@render bars(resume)}</span>
        <ArrowRight size={20} aria-hidden="true" />
      </a>
    {/if}
    {#each online as card, index (card.tableId)}
      <div class="status-row" in:fly={{ y: 16, duration: 320 }}>
        <a class="status-card resume" class:primary-action={!resume && index === 0} href={card.path}>
          <span class="icon"><Globe size={20} aria-hidden="true" /></span>
          <span class="copy">
            <strong>{t("Resume your match")}</strong>
            <small>{card.waiting ? t("{0} · waiting for players", t(card.variantLabel)) : scoreLine(card)}</small>
            {#if !card.waiting}{@render bars(card)}{/if}
          </span>
          <ArrowRight size={20} aria-hidden="true" />
        </a>
        <button class="forget" type="button" aria-label={t("Forget this match")} onclick={() => forget(card.tableId)}><X size={18} aria-hidden="true" /></button>
      </div>
    {/each}
    {#each unreachable as tableId (tableId)}
      <div class="status-card unreachable" role="status">
        <span class="copy">{t("This match cannot be reached right now.")}</span>
        <Button size="sm" variant="secondary" data-testid="retry-resume" onclick={loadResumes}>{t("Retry")}</Button>
        <Button size="sm" variant="link" onclick={() => forgetUnreachable(tableId)}>{t("Forget this match")}</Button>
      </div>
    {/each}
  </div>

  <section class="usual" aria-labelledby="usual-name">
    <div class="table-art" aria-hidden="true">
      <span class="seat north"><Avatar name="Manon" size="2.6rem" /></span>
      <span class="seat west"><Avatar name="Hugo" size="2.6rem" /></span>
      <span class="seat east"><Avatar name="Camille" size="2.6rem" /></span>
      <div class="fan">
        {#each heroCards as card, index (index)}
          <div class="fan-card" style:--i={index - 2} in:fly={{ y: 80, duration: full ? 700 : 0, delay: full ? index * 70 : 0, opacity: 0 }}>
            <PlayingCard {card} label={false} />
          </div>
        {/each}
      </div>
    </div>
    <div class="summary" data-testid="usual">
      <div>
        <h2 id="usual-name">{t(usual.entry.name)}</h2>
        <p>{details}</p>
        {#if usual.source === "language"}<p class="reason" data-testid="usual-reason">{t("Picked for your language")}</p>{/if}
      </div>
      <a class="link change" href={usual.change}>{t("Change")}</a>
    </div>
    {#if dealing.status === "failed" || dealing.status === "invalid"}
      <div class="failure">
        <p role="alert" data-testid="deal-failed">{dealing.message || t("This browser cannot keep your seat.")}</p>
        {#if dealing.status === "failed"}
          <Button variant="felt" data-testid="retry-deal" disabled={!dealing.canRetry} onclick={() => controller.retry()}>{t("Retry")}</Button>
        {/if}
      </div>
    {/if}
    <div class="actions">
      <Button size="lg" block variant={resumable ? "secondary" : "primary"} busy={dealing.status === "dealing"} busyLabel={t("Dealing")} onclick={dealNow}>{t(usual.action)}</Button>
      <Button block variant="secondary" href="/games">{t("Choose game")}</Button>
    </div>
    {#if !remembers}<p class="note" data-testid="not-remembered">{t("This browser cannot remember your choices.")}</p>{/if}
  </section>

  <p class="message" role="alert">{message}</p>

  <nav class="shortcuts" aria-label={t("Game modes")}>
    {#each shortcuts as item (item.href)}
      {@const Icon = item.icon}
      <a class="shortcut {item.tone}" href={item.href}>
        <span class="mode-icon"><Icon size={22} strokeWidth={2.2} aria-hidden="true" /></span>
        <strong>{t(item.title)}</strong>
      </a>
    {/each}
  </nav>

  <div class="status-cards">
    {#if daily}
      <a class="status-card daily" class:done={!daily.canStart} href="/" aria-disabled={!daily.canStart || undefined} onclick={(event) => { event.preventDefault(); startDaily(); }} in:fly={{ y: 16, duration: 320 }}>
        <span class="icon"><CalendarDays size={20} aria-hidden="true" /></span>
        <span class="copy"><strong>{t("Daily deal")}</strong><small>{t("{0} · {1}", t(daily.variantKey), t(daily.detail, ...daily.values.map((value) => formatNumber(value))))}</small></span>
        {#if daily.canStart}<ArrowRight size={20} aria-hidden="true" />{/if}
      </a>
    {/if}
    {#if goals.ledger}
      <a class="goal" href="/stats" in:scale={{ start: 0.9, duration: 300 }}><span class="flame" aria-hidden="true">🔥</span>{goalText()}</a>
    {/if}
  </div>

  {#if recent.length}
    <section class="recent glass" data-testid="recent" aria-labelledby="recent-title">
      <h2 id="recent-title">{t("Recent games")}</h2>
      <ul>
        {#each recent as game (`${game.variant} ${game.mode}`)}
          {@const entry = catalogOf(game.variant)}
          <li><a class="link" href="/games/{entry.slug}?mode={game.mode}">{t(entry.name)} · {t(modeNames[game.mode])}</a></li>
        {/each}
      </ul>
    </section>
  {/if}

  {#if account.tutorialBanner}
    <aside class="tutorial glass" aria-labelledby="tutorial-title" transition:fly={{ y: 16, duration: 300 }}>
      <Bee size="2.6rem" flutter={false} />
      <div>
        <p id="tutorial-title" class="tutorial-title">{t("New to Belote? Learn it in 3 minutes")}</p>
        <div class="tutorial-actions">
          <Button size="sm" variant="secondary" href="/tutorial">{t("Start the tutorial")} <ArrowRight size={16} aria-hidden="true" /></Button>
          <Button size="sm" variant="ghost" onclick={dismissTutorial}>{t("Dismiss")}</Button>
        </div>
      </div>
    </aside>
  {/if}

  <form class="join-code glass" onsubmit={openInvite}>
    <h2 id="join-code-title">{t("Have a code?")}</h2>
    <CodeBoxes bind:value={code} labelledby="join-code-title" />
    <Button type="submit" variant="secondary">{t("Join table")}</Button>
  </form>

  <p class="learn">
    <a class="link" href="/rules">{t("Rules reference")}</a>
    <a class="link" href="/tutorial">{t("Learn the basics")}</a>
  </p>
  <footer class="footer">
    <a class="link" href="/privacy">{t("Privacy policy")}</a>
    <ReportLink class="link" />
    {#if version}
      {#if version.href}<a class="link" href={version.href} target="_blank" rel="noopener noreferrer" title={t("Release notes")}>{version.text}</a>{:else}<span>{version.text}</span>{/if}
    {/if}
  </footer>
</div>

{#snippet bars(card: ResumeCard)}
  <!-- Both sides towards the target; the line above says the same in words. -->
  {#if !card.individual}
    <span class="bars" aria-hidden="true">
      <meter min="0" max={card.target} value={share(card.yours, card.target)}></meter>
      <meter min="0" max={card.target} value={share(card.theirs, card.target)}></meter>
    </span>
  {/if}
{/snippet}

<style>
  .home {
    display: grid;
    /* Rows keep their own height: spare height of the screen is left below. */
    align-content: start;
    gap: 1.25rem;
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  @media (min-width: 1024px) {
    .mobile-logo {
      display: none;
    }
  }
  .online {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    min-height: 1.4rem;
    font-size: 0.9rem;
    font-weight: 600;
    color: var(--color-muted);
  }
  .online .dot {
    width: 0.55rem;
    height: 0.55rem;
    border-radius: 99px;
    background: var(--color-mint-500);
  }
  .status-cards {
    display: grid;
    gap: 0.6rem;
  }
  .status-cards:not(:has(*)) {
    display: none;
  }
  @media (min-width: 900px) {
    .status-cards {
      grid-template-columns: repeat(2, 1fr);
    }
  }
  .primary-action {
    box-shadow: inset 0 0 0 2px var(--primary-mid), 0 4px 0 var(--primary-edge);
  }
  .unreachable {
    flex-wrap: wrap;
  }
  .bars {
    display: grid;
    gap: 0.2rem;
    margin-top: 0.3rem;
  }
  .bars meter {
    width: 100%;
    height: 0.4rem;
  }
  .usual {
    display: grid;
    gap: 0.9rem;
    width: 100%;
    max-width: 30rem;
    margin-inline: auto;
  }
  .table-art {
    position: relative;
    height: 13rem;
    overflow: hidden;
    border-radius: 50% / 38%;
    background: radial-gradient(90% 80% at 50% 40%, var(--felt-a), var(--felt-b));
    border: 3px solid var(--ring);
  }
  .seat {
    position: absolute;
    translate: -50% 0;
  }
  .north {
    top: 0.6rem;
    left: 50%;
  }
  .west {
    top: 4rem;
    left: 14%;
  }
  .east {
    top: 4rem;
    left: 86%;
  }
  /* Change goes under the name when a large text leaves it no room beside (US-204). */
  .summary > div {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .summary {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
  }
  .summary h2 {
    font-size: 1.4rem;
    font-weight: 750;
  }
  .summary p {
    color: var(--color-muted);
  }
  .summary .reason {
    font-size: 0.85rem;
  }
  .failure {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.6rem;
    padding: 0.75rem 1rem;
    border-radius: var(--radius-xl);
    color: #fff;
    background: var(--felt-b);
  }
  .actions {
    display: grid;
    gap: 0.75rem;
  }
  .note {
    font-size: 0.85rem;
    color: var(--color-muted);
  }
  .shortcuts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 4.5rem), 1fr));
    gap: 0.5rem;
  }
  .shortcut {
    display: grid;
    justify-items: center;
    gap: 0.4rem;
    min-width: 0;
    padding: 0.6rem 0.25rem;
    border-radius: var(--radius-xl);
    color: var(--color-ink);
    text-align: center;
    text-decoration: none;
    font-size: 0.8rem;
    overflow-wrap: anywhere;
    background: rgb(var(--tint) / 0.05);
  }
  .recent {
    padding: 0.75rem 1rem;
    border-radius: 1.4rem;
  }
  .recent h2 {
    font-size: 1.1rem;
    font-weight: 700;
  }
  .recent ul {
    list-style: none;
    padding: 0;
  }
  .recent .link {
    display: inline-flex;
    align-items: center;
    min-height: 2.75rem;
  }
  .fan {
    position: absolute;
    left: 50%;
    bottom: 1.9rem;
    width: 1px;
    height: 1px;
    --cw: 3.6rem;
  }
  .fan-card {
    position: absolute;
    left: 0;
    top: 0;
    translate: -50% -70%;
    transform-origin: 50% 160%;
    rotate: calc(var(--i) * 13deg);
    filter: drop-shadow(0 10px 14px rgb(0 0 0 / 0.45));
  }
  .change {
    justify-content: center;
    min-width: 2.75rem;
  }
  .learn {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 1rem;
    font-size: 0.85rem;
  }
  .status-row {
    position: relative;
  }
  .status-card {
    display: flex;
    align-items: center;
    gap: 0.9rem;
    padding: 0.9rem 1rem;
    border-radius: 1.25rem;
    text-decoration: none;
    color: var(--color-ink);
    background: linear-gradient(120deg, rgb(var(--honey-rgb) / 0.16), rgb(var(--tint) / 0.04));
    border: 1px solid rgb(var(--honey-rgb) / 0.28);
    transition: transform 0.45s var(--ease-spring), background 0.2s;
  }
  .status-row .status-card {
    padding-inline-end: 3.5rem;
  }
  .status-card:hover {
    background: linear-gradient(120deg, rgb(var(--honey-rgb) / 0.24), rgb(var(--tint) / 0.06));
  }
  .status-card:active {
    transform: scale(0.98);
  }
  .status-card.daily {
    background: linear-gradient(120deg, rgb(var(--violet-rgb) / 0.22), rgb(var(--tint) / 0.04));
    border-color: rgb(var(--violet-soft-rgb) / 0.32);
  }
  .status-card.done {
    opacity: 0.7;
    cursor: default;
  }
  .icon {
    display: grid;
    place-items: center;
    flex: none;
    width: 2.6rem;
    height: 2.6rem;
    border-radius: 0.9rem;
    color: var(--color-on-honey);
    background: linear-gradient(140deg, var(--color-honey-300), var(--color-honey-600));
  }
  .daily .icon {
    color: #fff;
    background: linear-gradient(140deg, var(--color-violet-400), var(--color-violet-600));
  }
  .copy {
    display: grid;
    flex: 1;
    min-width: 0;
  }
  .copy small {
    color: var(--color-muted);
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .forget {
    position: absolute;
    top: 50%;
    inset-inline-end: 0.6rem;
    translate: 0 -50%;
    display: grid;
    place-items: center;
    width: 2.5rem;
    height: 2.5rem;
    border-radius: 50%;
    color: var(--color-muted);
    background: rgb(var(--tint) / 0.06);
  }
  .goal {
    display: inline-flex;
    align-items: center;
    min-height: 2.75rem;
    gap: 0.5rem;
    justify-self: start;
    padding: 0.55rem 1rem;
    border-radius: 99px;
    font-weight: 650;
    font-size: 0.92rem;
    color: var(--text-honey-pale);
    background: rgb(var(--amber-rgb) / 0.12);
    border: 1px solid rgb(var(--amber-rgb) / 0.3);
    text-decoration: none;
  }
  .tutorial {
    display: flex;
    gap: 1rem;
    align-items: center;
    padding: 1rem 1.1rem;
    border-radius: 1.4rem;
  }
  .tutorial-title {
    font-weight: 700;
    font-size: 1.02rem;
  }
  .tutorial-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
    margin-top: 0.5rem;
  }
  .join-code {
    display: grid;
    gap: 0.75rem;
    /* Pixels at the sides: a padding in rem leaves the six boxes under 44 px on a 375 px screen at Extra large text. */
    padding: 1rem 8px;
    border-radius: 1.4rem;
  }
  .join-code h2 {
    font-size: 1.1rem;
    font-weight: 700;
  }
  @media (min-width: 560px) {
    .join-code {
      grid-template-columns: minmax(0, 22rem) auto;
      justify-content: start;
      align-items: center;
    }
    .join-code h2 {
      grid-column: 1 / -1;
    }
  }
  .mode-icon {
    display: grid;
    place-items: center;
    width: 2.75rem;
    height: 2.75rem;
    border-radius: 0.9rem;
    color: var(--ink-on, var(--color-on-honey));
    background: var(--tone);
  }
  .honey {
    --tone: linear-gradient(140deg, var(--color-honey-300), var(--color-honey-600));
  }
  .violet {
    --tone: linear-gradient(140deg, var(--color-violet-300), var(--color-violet-600));
    --ink-on: #fff;
  }
  .mint {
    --tone: linear-gradient(140deg, #9ff7dd, var(--color-mint-500));
  }
  .coral {
    --tone: linear-gradient(140deg, #ffb3c1, var(--color-coral-500));
    --ink-on: #fff;
  }
  /* :global: the report link is drawn by ReportLink, a child component, and the footer's rule must reach it (#663). */
  .footer :global(.link),
  .learn .link,
  .footer .link,
  .change,
  .recent .link {
    display: inline-flex;
    align-items: center;
    min-height: 2.75rem;
  }
  .footer {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 1rem;
    color: var(--color-faint);
    font-size: 0.85rem;
  }
  /* A short screen keeps the deal in sight (US-268): a lower table, and beside the summary on a phone on its side. */
  @media (max-height: 600px) {
    .home {
      gap: 0.6rem;
    }
    .table-art {
      height: 8.5rem;
    }
    .west,
    .east {
      top: 2.5rem;
    }
    .north {
      top: 0.25rem;
    }
    .fan {
      --cw: 2.8rem;
      bottom: 1.3rem;
    }
  }
  @media (max-height: 500px) and (min-width: 600px) {
    .usual {
      grid-template-columns: 1fr 1fr;
      max-width: 48rem;
      align-items: center;
    }
    .table-art {
      grid-row: span 3;
    }
  }
</style>
