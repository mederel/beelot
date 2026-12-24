<script lang="ts">
  // Find game (US-021, US-273): pick a variant and the server seats the player at an open table; bots take
  // the empty seats after a minute. The players online and the lobby's own counts keep a few seconds, the
  // open tables of this tab are listed, and a leaver wait says what stays open. A seat still held from an
  // earlier visit is given up only when the player says so.
  import { ArrowRight, Radar } from "@lucide/svelte";
  import { onMount } from "svelte";
  import { api, apiJson, forgetTableSession, getPrivateSession, setPrivateSession, type ApiError } from "$lib/api/client";
  import { formatNumber, localized, t } from "$lib/i18n/i18n.svelte";
  import { ONLINE_REFRESH_MS, playersOnline } from "$lib/models/players-online";
  import type { OpenTable } from "$lib/models/small";
  import { account, defaultPlayerName } from "$lib/stores/account.svelte";
  import { navigate } from "$lib/stores/router.svelte";
  import { notices } from "$lib/stores/notices.svelte";
  import Button from "$lib/ui/Button.svelte";
  import { keepInView } from "$lib/ui/keepInView";
  import Segmented from "$lib/ui/Segmented.svelte";
  import OpenTablesList from "./OpenTablesList.svelte";
  import SeatQuestion from "./SeatQuestion.svelte";
  import { loadOpenTables } from "./open-tables";
  import { leaverWaitMinutes } from "./tables-model";

  let name = $state(defaultPlayerName());
  let variant = $state<
    "CLASSIC" | "CONTREE" | "BELA" | "BULGARIAN" | "KLABERJASS" | "KLAVERJAS" | "BAZAR_BLOT" | "PILOTTA" | "SCHIEBER" | "COIFFEUR" | "DIFFERENZLER"
  >("CLASSIC");
  let busy = $state(false);
  let message = $state("");
  let waitMinutes = $state<number | null>(null);

  // How busy the lobby is (US-229) and how many players are online (US-247): the server's own counts, kept
  // a few seconds. Without an answer the lines are not shown.
  let activity = $state<{ waiting: number; tables: number } | null>(null);
  let playersNow = $state<number | null>(null);
  let open = $state<OpenTable[]>([]);
  let openLoading = $state(true);

  function loadActivity() {
    if (document.hidden) return;
    apiJson("/api/lobby/activity")
      .then((body) => {
        activity =
          typeof body?.waiting === "number" && typeof body?.tables === "number"
            ? { waiting: body.waiting, tables: body.tables }
            : null;
        playersNow = playersOnline(body);
      })
      .catch(() => {
        activity = null;
        playersNow = null;
      });
  }

  $effect(() => {
    if (account.name && (name === "" || name === t("Player"))) name = account.name;
  });

  // A seat at a private table is only given up when the player says so (US-268).
  let asking = $state(false);
  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    if (getPrivateSession()) asking = true;
    else void find();
  }

  async function find() {
    asking = false;
    if (busy) return;
    busy = true;
    message = "";
    waitMinutes = null;
    try {
      const previous = getPrivateSession();
      if (previous) {
        await api.act(previous.tableId, { type: "leave" }).catch(() => {});
        forgetTableSession(previous.tableId);
        setPrivateSession(null);
      }
      const access = await api.quickMatch(variant, name);
      setPrivateSession(access);
      navigate(`/online/public/table/${access.tableId}`);
    } catch (error) {
      message = (error as Error).message;
      waitMinutes = leaverWaitMinutes((error as ApiError).body);
    } finally {
      busy = false;
    }
  }

  onMount(() => {
    message = notices.take("/online/public") || notices.take("/tables");
    loadActivity();
    void loadOpenTables().then((tables) => {
      open = tables;
      openLoading = false;
    });
    const refresh = setInterval(loadActivity, ONLINE_REFRESH_MS);
    document.addEventListener("visibilitychange", loadActivity);
    return () => {
      clearInterval(refresh);
      document.removeEventListener("visibilitychange", loadActivity);
    };
  });
</script>

<div class="panel">
  {#if playersNow !== null}
    <p class="online" data-testid="players-online">
      <span class="dot" aria-hidden="true"></span>{localized({ code: "players-online", params: { count: playersNow } })}
    </p>
  {/if}

  {#if activity}
    <dl class="activity">
      <div><dt>{t("Players waiting")}</dt><dd>{formatNumber(activity.waiting)}</dd></div>
      <div><dt>{t("Tables in play")}</dt><dd>{formatNumber(activity.tables)}</dd></div>
    </dl>
  {/if}

  <form class="card glass" onsubmit={submit} {@attach keepInView}>
    <div class="radar" aria-hidden="true"><span></span><span></span><span></span><Radar size={34} /></div>
    <h2>{t("Quick match")}</h2>
    <label>
      <span class="label">{t("Your name")}</span>
      <input class="field" autocomplete="name" maxlength="30" name="playerName" required bind:value={name} />
    </label>
    <Segmented
      name="public-variant"
      label={t("Game variant")}
      bind:value={variant}
      options={[
        { value: "CLASSIC", label: t("Classic Belote") },
        { value: "CONTREE", label: t("Contrée") },
        { value: "BELA", label: t("Bela") },
        { value: "BULGARIAN", label: t("Bulgarian Belot") },
        { value: "KLABERJASS", label: t("Klaberjass") },
        { value: "KLAVERJAS", label: t("Klaverjas") },
        { value: "BAZAR_BLOT", label: t("Bazar Blot") },
        { value: "PILOTTA", label: t("Pilotta") },
        { value: "SCHIEBER", label: t("Schieber") },
        { value: "COIFFEUR", label: t("Coiffeur") },
        { value: "DIFFERENZLER", label: t("Differenzler") }
      ]}
    />
    <p class="message" role="alert">{message}</p>
    {#if waitMinutes !== null}
      <p class="wait-note">{t("Private tables, solo games and watching stay open.")}</p>
    {/if}
    <Button type="submit" size="lg" block {busy}>{t("Find a game")} <ArrowRight size={18} aria-hidden="true" /></Button>
  </form>

  <OpenTablesList tables={open} loading={openLoading} />
</div>

<SeatQuestion
  bind:open={asking}
  message={t("Finding a game gives up your seat there.")}
  confirmLabel={t("Leave and find a game")}
  onconfirm={find}
/>

<style>
  .panel {
    display: grid;
    gap: 1.25rem;
    max-width: 40rem;
  }
  .online {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    color: var(--color-muted);
    font-size: 0.92rem;
  }
  .dot {
    width: 0.6rem;
    height: 0.6rem;
    border-radius: 50%;
    background: var(--color-mint-400);
  }
  .activity {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem 1.5rem;
    margin: 0;
  }
  .activity div {
    display: flex;
    align-items: baseline;
    gap: 0.5rem;
    min-width: 0;
  }
  .activity dt {
    color: var(--color-muted);
    overflow-wrap: anywhere;
  }
  .activity dd {
    margin: 0;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }
  .card {
    position: relative;
    display: grid;
    gap: 1rem;
    padding: 1.5rem 1.25rem;
    border-radius: 1.6rem;
    overflow: hidden;
  }
  h2 {
    font-size: 1.35rem;
    font-weight: 700;
  }
  .message {
    color: var(--color-muted);
  }
  .wait-note {
    color: var(--color-muted);
    font-size: 0.92rem;
  }
  .radar {
    position: relative;
    display: grid;
    place-items: center;
    width: 4.5rem;
    height: 4.5rem;
    color: var(--text-violet-soft);
  }
  .radar span {
    position: absolute;
    inset: 0;
    border-radius: 50%;
    border: 1.5px solid rgb(var(--violet-soft-rgb) / 0.5);
    opacity: 0;
  }
  :global([data-effects="full"]) .radar span {
    animation: ping 2.4s ease-out infinite;
  }
  .radar span:nth-child(2) {
    animation-delay: 0.8s;
  }
  .radar span:nth-child(3) {
    animation-delay: 1.6s;
  }
  @keyframes ping {
    0% {
      scale: 0.4;
      opacity: 0.9;
    }
    100% {
      scale: 1.6;
      opacity: 0;
    }
  }
</style>
