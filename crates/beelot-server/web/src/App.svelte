<script lang="ts">
  // The page: the banners, the navigation, the page of the address, the sheets that routes open, and the live regions.
  import { onMount } from "svelte";
  import { api, setPrivateSession } from "$lib/api/client";
  import { createMusicPlayer, musicGain, musicTrack, musicWanted } from "$lib/audio/music";
  import { t } from "$lib/i18n/i18n.svelte";
  import { account, defaultPlayerName, loadAccount } from "$lib/stores/account.svelte";
  import { dismissInvite, type Invite } from "$lib/stores/friends.svelte";
  import { live } from "$lib/stores/live.svelte";
  import { navigate, route, router, startRouter } from "$lib/stores/router.svelte";
  import { applySettings, settings, startMotionPreference } from "$lib/stores/settings.svelte";
  import { tableController } from "./table/session.svelte";
  import AccountButton from "./shell/AccountButton.svelte";
  import Banners from "./shell/Banners.svelte";
  import Nav from "./shell/Nav.svelte";
  import Home from "./pages/Home.svelte";
  import SetupSheet from "./pages/SetupSheet.svelte";
  import HelpSheet from "./pages/HelpSheet.svelte";

  // Only the home page, the navigation and the sheets are in the first script: the other pages and the table are chunks that
  // load when their address is opened, so that the page the visitor lands on is not slowed by the ones they do not open.
  applySettings();

  const current = $derived(route());
  // An unknown address shows the home page until the app has a page of its own for it (US-268).
  const view = $derived(current.view === "not-found" ? "home" : current.view);
  let crewMessage = $state("");

  const titles: Record<string, string> = {
    private: "Bring the crew.",
    public: "Find a game.",
    tutorial: "Tutorial",
    stats: "My statistics",
    leaderboard: "Leaderboard",
    settings: "Settings",
    privacy: "Privacy policy"
  };

  // The root says which view is shown, so that the stylesheet can cap the text size at a table (US-236).
  $effect(() => {
    document.documentElement.dataset.view = view;
  });

  $effect(() => {
    document.title = view === "home" ? t("Beelot — Play Belote") : view === "table" ? `${t("Play")} — Beelot` : `${t(titles[view] ?? "")} — Beelot`;
  });

  // The music plays at a table only, when the player turned it on and the page is visible (US-164).
  let player: ReturnType<typeof createMusicPlayer> | null = null;
  let visible = $state(typeof document === "undefined" || document.visibilityState !== "hidden");
  $effect(() => {
    const want = musicWanted({ enabled: settings.music, view: current.view, visible });
    if (!player) {
      if (!settings.music) return;
      const audio = new Audio();
      audio.preload = "none";
      player = createMusicPlayer(audio, (callback, ms) => window.setTimeout(callback, ms));
    }
    player.update({ want, src: musicTrack(settings.theme), gain: musicGain(settings.musicVolume) });
  });

  async function joinInvite(invite: Invite) {
    dismissInvite(invite);
    try {
      const access = await api.join(invite.code, defaultPlayerName());
      setPrivateSession(access);
      navigate(`/online/private/table/${access.tableId}`);
    } catch (error) {
      crewMessage = (error as Error).message;
      navigate("/online/private");
    }
  }

  onMount(() => {
    startRouter();
    const stopMotion = startMotionPreference();
    loadAccount();
    const onVisibility = () => (visible = document.visibilityState !== "hidden");
    document.addEventListener("visibilitychange", onVisibility);
    const gesture = () => player?.gesture();
    document.addEventListener("pointerdown", gesture, { passive: true });
    document.addEventListener("keydown", gesture, { passive: true });
    if ("serviceWorker" in navigator) navigator.serviceWorker.register("/sw.js").catch(() => {});
    return () => {
      document.removeEventListener("visibilitychange", onVisibility);
      stopMotion();
    };
  });
</script>

<a class="skip" href="#main" onclick={(event) => { event.preventDefault(); document.getElementById("main")?.focus(); }}>{t("Skip to the content")}</a>
<Banners onReconnect={() => tableController.reconnectNow()} onJoinInvite={joinInvite} />
<AccountButton />

<div class="shell" class:at-table={current.view === "table"}>
  {#if current.tab}
    <Nav current={current.tab} />
  {/if}
  <main id="main" tabindex="-1">
    {#if view === "home"}
      <Home />
    {:else if current.view === "private"}
      {#await import("./pages/Crew.svelte") then { default: Crew }}
        <Crew bind:message={crewMessage} friendCode={router.path.startsWith("/friends/add/") ? current.params.id : undefined} joinCode={router.path.startsWith("/join/") ? current.params.id : undefined} />
      {/await}
    {:else if current.view === "hand"}
      {#await import("./pages/HandReplay.svelte") then { default: HandReplay }}
        <HandReplay token={current.params.id ?? ""} />
      {/await}
    {:else if current.view === "public"}
      {#await import("./pages/Public.svelte") then { default: Public }}
        <Public />
      {/await}
    {:else if current.view === "tutorial"}
      {#await import("./pages/Tutorial.svelte") then { default: Tutorial }}
        <Tutorial />
      {/await}
    {:else if current.view === "stats"}
      {#await import("./pages/Stats.svelte") then { default: Stats }}
        <Stats />
      {/await}
    {:else if current.view === "leaderboard"}
      {#await import("./pages/Leaderboard.svelte") then { default: Leaderboard }}
        <Leaderboard />
      {/await}
    {:else if current.view === "settings"}
      {#await import("./pages/Settings.svelte") then { default: Settings }}
        <Settings />
      {/await}
    {:else if current.view === "privacy"}
      {#await import("./pages/Privacy.svelte") then { default: Privacy }}
        <Privacy />
      {/await}
    {:else if current.view === "table" && current.params.id}
      {#key current.params.id}
        {#await import("./table/TableView.svelte") then { default: TableView }}
          <TableView id={current.params.id} phase={current.phase} />
        {/await}
      {/key}
    {/if}
  </main>
</div>

<SetupSheet />
<HelpSheet />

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
    .shell:not(.at-table) main {
      padding-inline-start: 15rem;
    }
  }
</style>
