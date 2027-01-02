<script lang="ts">
  // The page: the banners, the navigation, the page of the address, the sheets that routes open, and the live regions.
  import { onMount, untrack } from "svelte";
  import { api, apiJson, setPrivateSession } from "$lib/api/client";
  import { createMusicPlayer, musicGain, musicSetKey, musicTrack, musicWanted } from "$lib/audio/music";
  import { createSetPlayer, parseSets, type MusicSet } from "$lib/audio/music-set";
  import { t } from "$lib/i18n/i18n.svelte";
  import { account, defaultPlayerName, loadAccount } from "$lib/stores/account.svelte";
  import { dismissInvite, type Invite } from "$lib/stores/friends.svelte";
  import { live } from "$lib/stores/live.svelte";
  import { notices } from "$lib/stores/notices.svelte";
  import { navigate, route, startRouter } from "$lib/stores/router.svelte";
  import { applySettings, settings, startMotionPreference } from "$lib/stores/settings.svelte";
  import { tableController } from "./table/session.svelte";
  import AccountButton from "./shell/AccountButton.svelte";
  import Banners from "./shell/Banners.svelte";
  import Nav from "./shell/Nav.svelte";
  import Home from "./pages/Home.svelte";
  import ErrorBoundary from "$lib/features/play/ErrorBoundary.svelte";
  import NotFound from "$lib/features/play/NotFound.svelte";
  import OfflinePage from "$lib/features/play/OfflinePage.svelte";
  import { connection } from "$lib/stores/connection.svelte";
  import { appUpdate } from "$lib/stores/app-update.svelte";
  import UpdateRequired from "./shell/UpdateRequired.svelte";

  // Only the home page, the navigation and the sheets are in the first script: the other pages and the table are chunks that
  // load when their address is opened, so that the page the visitor lands on is not slowed by the ones they do not open.
  applySettings();

  const loadTables = () => import("$lib/features/tables/Tables.svelte");
  const loadJoin = () => import("$lib/features/tables/JoinTable.svelte");
  const loadFriend = () => import("$lib/features/tables/AddFriend.svelte");
  const loadHandReplay = () => import("./pages/HandReplay.svelte");
  const loadTutorial = () => import("./pages/Tutorial.svelte");
  const loadRules = () => import("./pages/Rules.svelte");
  const loadStats = () => import("./pages/Stats.svelte");
  const loadLeaderboard = () => import("./pages/Leaderboard.svelte");
  const loadDaily = () => import("./pages/Daily.svelte");
  const loadSettings = () => import("./pages/Settings.svelte");
  const loadPrivacy = () => import("./pages/Privacy.svelte");
  const loadGameLibrary = () => import("$lib/features/play/GameLibrary.svelte");
  const loadTableSetup = () => import("$lib/features/play/TableSetup.svelte");
  const loadDirectDeal = () => import("$lib/features/play/DirectDeal.svelte");
  const loadTableView = () => import("./table/TableView.svelte");

  const current = $derived(route());
  // Setting up a game is a task of its own: no navigation, nothing floating (US-268).
  const settingUp = $derived(current.view === "table-setup" || current.sheet === "setup");

  // An address that needs the server, reached without a connection, is the offline page (US-275). Decided on arrival only:
  // a table already open stays when the connection drops.
  const arrival = $derived(`${current.view}/${current.params.id ?? ""}`);
  const offline = $derived.by(() => {
    const view = arrival.split("/")[0];
    return ["table", "join", "friend", "hand"].includes(view) && untrack(() => connection.offline);
  });

  // The offline note stays for as long as the connection is down: the pages start below it, so that it covers no control
  // (US-275). A table keeps its place.
  let bannerHeight = $state(0);
  const belowBanner = $derived(connection.offline && (current.view !== "table" || offline) ? `calc(${bannerHeight}px + 0.6rem)` : null);

  const titles: Record<string, string> = {
    "not-found": "Page not found",
    "game-library": "Choose game",
    "table-setup": "Set up your table",
    tables: "Tables",
    join: "Join a table.",
    friend: "Add a friend.",
    tutorial: "Tutorial",
    rules: "Rules",
    stats: "My statistics",
    leaderboard: "Rankings",
    daily: "Daily",
    settings: "Settings",
    privacy: "Privacy policy"
  };

  // The root says which view is shown, so that the stylesheet can cap the text size at a table (US-236).
  $effect(() => {
    document.documentElement.dataset.view = offline ? "offline" : current.view;
  });

  $effect(() => {
    const view = settingUp ? "table-setup" : current.view;
    document.title = offline ? `${t("You are offline")} — Beelot` : view === "home" ? t("Beelot — Play Belote") : view === "table" ? `${t("Play")} — Beelot` : `${t(view === "stats" && current.params.panel === "matches" ? "Matches" : (titles[view] ?? ""))} — Beelot`;
  });

  // The music plays at a table only, when the player turned it on and the page is visible (US-164).
  let player: ReturnType<typeof createMusicPlayer> | null = null;
  // The set player plays the table's set for the theme and scheme (US-297); the loops play when the manifest or the set is missing.
  let setPlayer: ReturnType<typeof createSetPlayer> | null = null;
  let musicSets = $state<MusicSet[]>([]);
  let setsRequested = false;
  let visible = $state(typeof document === "undefined" || document.visibilityState !== "hidden");
  $effect(() => {
    const want = musicWanted({ enabled: settings.music, view: current.view, visible });
    if (!player) {
      if (!settings.music) return;
      const audio = new Audio();
      audio.preload = "none";
      player = createMusicPlayer(audio, (callback, ms) => window.setTimeout(callback, ms));
    }
    if (!setPlayer && settings.music) {
      const pair = [new Audio(), new Audio()] as const;
      for (const audio of pair) {
        audio.preload = "auto";
        audio.addEventListener("error", () => setPlayer?.fail());
      }
      setPlayer = createSetPlayer([pair[0], pair[1]], (callback, ms) => window.setTimeout(callback, ms));
    }
    if (!setsRequested && settings.music) {
      setsRequested = true;
      apiJson("/music/sets.json")
        .then((json) => {
          musicSets = parseSets(json);
        })
        .catch(() => {});
    }
    const gain = musicGain(settings.musicVolume);
    const dark = document.documentElement.dataset.scheme === "dark" || (!document.documentElement.dataset.scheme && window.matchMedia?.("(prefers-color-scheme: dark)").matches);
    const key = musicSetKey(settings.theme, dark ? "dark" : "light");
    const playing = setPlayer?.update({ want, key, sets: musicSets, gain }) ?? false;
    if (playing) {
      player.update({ want: false, src: musicTrack(settings.theme), gain });
    } else {
      setPlayer?.update({ want: false, key, sets: [], gain });
      player.update({ want, src: musicTrack(settings.theme), gain });
    }
  });

  async function joinInvite(invite: Invite) {
    dismissInvite(invite);
    try {
      const access = await api.join(invite.code, defaultPlayerName());
      setPrivateSession(access);
      navigate(`/online/private/table/${access.tableId}`);
    } catch (error) {
      notices.set("/online/private", (error as Error).message);
      navigate("/online/private");
    }
  }

  onMount(() => {
    startRouter();
    const stopMotion = startMotionPreference();
    loadAccount();
    const onVisibility = () => (visible = document.visibilityState !== "hidden");
    document.addEventListener("visibilitychange", onVisibility);
    const gesture = () => {
      player?.gesture();
      setPlayer?.gesture();
    };
    document.addEventListener("pointerdown", gesture, { passive: true });
    document.addEventListener("keydown", gesture, { passive: true });
    if ("serviceWorker" in navigator) navigator.serviceWorker.register("/sw.js").catch(() => {});
    return () => {
      document.removeEventListener("visibilitychange", onVisibility);
      stopMotion();
    };
  });
</script>

{#if appUpdate.required}
  <UpdateRequired minVersion={appUpdate.minVersion} />
{/if}
<a class="skip" href="#main" onclick={(event) => { event.preventDefault(); document.getElementById("main")?.focus(); }}>{t("Skip to the content")}</a>
<Banners onReconnect={() => tableController.reconnectNow()} onJoinInvite={joinInvite} bind:height={bannerHeight} />
{#if current.view !== "home" && current.view !== "table" && !settingUp}
  <!-- The apps have no sign-in yet (ADR-013): the sign-in pill is left out of the app build. -->
  {#if !__APP_BUILD__}<AccountButton />{/if}
{/if}

<div class={["shell", { "at-table": (current.view === "table" && !offline), bare: (settingUp) }]}  >
  {#if current.tab && !settingUp}
    <Nav current={current.tab} />
  {/if}
  <main id="main" tabindex="-1" style:padding-top={belowBanner}>
    {#if settingUp}
      {#key current.params.variant}
        <ErrorBoundary load={loadTableSetup}>
          {#snippet children(TableSetup)}<TableSetup />{/snippet}
        </ErrorBoundary>
      {/key}
    {:else if offline}
      <OfflinePage />
    {:else if current.view === "home"}
      <Home />
    {:else if current.view === "not-found"}
      <NotFound />
    {:else if current.view === "direct-deal"}
      <ErrorBoundary load={loadDirectDeal}>
        {#snippet children(DirectDeal)}<DirectDeal />{/snippet}
      </ErrorBoundary>
    {:else if current.view === "game-library"}
      <ErrorBoundary load={loadGameLibrary}>
        {#snippet children(GameLibrary)}<GameLibrary />{/snippet}
      </ErrorBoundary>
    {:else if current.view === "tables"}
      <ErrorBoundary load={loadTables}>
        {#snippet children(Tables)}<Tables />{/snippet}
      </ErrorBoundary>
    {:else if current.view === "join"}
      <ErrorBoundary load={loadJoin}>
        {#snippet children(JoinTable)}<JoinTable code={current.params.id ?? ""} />{/snippet}
      </ErrorBoundary>
    {:else if current.view === "friend"}
      <ErrorBoundary load={loadFriend}>
        {#snippet children(AddFriend)}<AddFriend code={current.params.id ?? ""} />{/snippet}
      </ErrorBoundary>
    {:else if current.view === "hand"}
      <ErrorBoundary load={loadHandReplay}>
        {#snippet children(HandReplay)}<HandReplay token={current.params.id ?? ""} />{/snippet}
      </ErrorBoundary>
    {:else if current.view === "tutorial"}
      <ErrorBoundary load={loadTutorial}>
        {#snippet children(Tutorial)}<Tutorial />{/snippet}
      </ErrorBoundary>
    {:else if current.view === "rules"}
      <ErrorBoundary load={loadRules}>
        {#snippet children(Rules)}<Rules />{/snippet}
      </ErrorBoundary>
    {:else if current.view === "stats"}
      <ErrorBoundary load={loadStats}>
        {#snippet children(Stats)}<Stats />{/snippet}
      </ErrorBoundary>
    {:else if current.view === "daily"}
      <ErrorBoundary load={loadDaily}>
        {#snippet children(Daily)}<Daily />{/snippet}
      </ErrorBoundary>
    {:else if current.view === "leaderboard"}
      <ErrorBoundary load={loadLeaderboard}>
        {#snippet children(Leaderboard)}<Leaderboard />{/snippet}
      </ErrorBoundary>
    {:else if current.view === "settings"}
      <ErrorBoundary load={loadSettings}>
        {#snippet children(Settings)}<Settings />{/snippet}
      </ErrorBoundary>
    {:else if current.view === "privacy"}
      <ErrorBoundary load={loadPrivacy}>
        {#snippet children(Privacy)}<Privacy />{/snippet}
      </ErrorBoundary>
    {:else if current.view === "table" && current.params.id}
      {#key current.params.id}
        <ErrorBoundary load={loadTableView}>
          {#snippet children(TableView)}<TableView id={current.params.id!} phase={current.phase} />{/snippet}
        </ErrorBoundary>
      {/key}
    {/if}
  </main>
</div>

<span class="visually-hidden" role="status" aria-live="polite">{live.score}</span>
<span class="visually-hidden" role="status" aria-live="polite">{live.game}</span>
{#if account.notice}<span class="visually-hidden" role="status">{account.notice}</span>{/if}

<style>
  .skip {
    position: fixed;
    z-index: 100;
    top: 0.5rem;
    inset-inline-start: 0.5rem;
    padding: 0.6rem 1rem;
    border-radius: 99px;
    background: var(--color-honey-400);
    color: var(--color-on-honey);
    font-weight: 700;
    translate: 0 -200%;
    transition: translate 0.2s;
  }
  .skip:focus {
    translate: 0 0;
  }
  @media (prefers-reduced-motion: reduce) {
    .skip {
      transition: none;
    }
  }
  main {
    min-height: 100dvh;
    outline: none;
  }
  @media (min-width: 1024px) {
    .shell:not(.at-table):not(.bare) main {
      padding-inline-start: 15rem;
    }
  }
</style>
