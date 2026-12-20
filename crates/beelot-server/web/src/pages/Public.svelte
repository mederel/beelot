<script lang="ts">
  // Find a game (US-021): pick a variant and the server seats the player at an open table; bots take the empty seats after
  // a minute. A seat still held from an earlier visit is given up first.
  import { ArrowRight, Radar } from "@lucide/svelte";
  import { api, apiJson, forgetTableSession, getPrivateSession, setPrivateSession } from "$lib/api/client";
  import { formatNumber, t } from "$lib/i18n/i18n.svelte";
  import { onMount } from "svelte";
  import { account, defaultPlayerName } from "$lib/stores/account.svelte";
  import { navigate } from "$lib/stores/router.svelte";
  import { notices } from "$lib/stores/notices.svelte";
  import Button from "$lib/ui/Button.svelte";
  import { keepInView } from "$lib/ui/keepInView";
  import Segmented from "$lib/ui/Segmented.svelte";
  import Sheet from "$lib/ui/Sheet.svelte";

  let name = $state(defaultPlayerName());
  let variant = $state<"CLASSIC" | "CONTREE" | "BELA" | "BULGARIAN" | "KLABERJASS" | "KLAVERJAS" | "BAZAR_BLOT" | "PILOTTA" | "SCHIEBER" | "COIFFEUR" | "DIFFERENZLER">("CLASSIC");
  let busy = $state(false);
  let message = $state(notices.take("/online/public"));

  // How busy the lobby is (US-229): the server's own counts, kept a few seconds. Without an answer the line is not shown.
  let activity = $state<{ waiting: number; tables: number } | null>(null);
  onMount(() => {
    apiJson<{ waiting: number; tables: number }>("/api/lobby/activity")
      .then((counts) => (activity = counts))
      .catch(() => {});
  });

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
    } finally {
      busy = false;
    }
  }
</script>

<div class="page public">
  <header class="head">
    <p class="eyebrow">{t("Strangers welcome")}</p>
    <h1 class="page-title">{t("Find a game.")}</h1>
    <p class="lead">{t("Pick a variant and we'll seat you at an open table. If it isn't full within a minute, bots take the empty seats.")}</p>
  </header>

  {#if activity}
    <dl class="activity">
      <div><dt>{t("Players waiting")}</dt><dd>{formatNumber(activity.waiting)}</dd></div>
      <div><dt>{t("Tables in play")}</dt><dd>{formatNumber(activity.tables)}</dd></div>
    </dl>
  {/if}

  <form class="card glass" onsubmit={submit} use:keepInView>
    <div class="radar" aria-hidden="true"><span></span><span></span><span></span><Radar size={34} /></div>
    <h2>{t("Quick match")}</h2>
    <label>
      <span class="label">{t("Your name")}</span>
      <input class="field" autocomplete="name" maxlength="30" name="playerName" required bind:value={name} />
    </label>
    <Segmented name="public-variant" label={t("Game variant")} bind:value={variant} options={[{ value: "CLASSIC", label: t("Classic Belote") }, { value: "CONTREE", label: t("Contrée") }, { value: "BELA", label: t("Bela") }, { value: "BULGARIAN", label: t("Bulgarian Belot") }, { value: "KLABERJASS", label: t("Klaberjass") }, { value: "KLAVERJAS", label: t("Klaverjas") }, { value: "BAZAR_BLOT", label: t("Bazar Blot") }, { value: "PILOTTA", label: t("Pilotta") }, { value: "SCHIEBER", label: t("Schieber") }, { value: "COIFFEUR", label: t("Coiffeur") }, { value: "DIFFERENZLER", label: t("Differenzler") }]} />
    <p class="message" role="alert">{message}</p>
    <Button type="submit" size="lg" block {busy}>{t("Find a game")} <ArrowRight size={18} aria-hidden="true" /></Button>
  </form>
</div>

<Sheet bind:open={asking} variant="dialog" labelledby="seat-title" describedby="seat-message">
  <div class="seat-question">
    <h2 id="seat-title">{t("You are at a private table")}</h2>
    <p id="seat-message">{t("Finding a game gives up your seat there.")}</p>
    <Button block onclick={() => (asking = false)}>{t("Keep current table")}</Button>
    <Button block variant="danger" onclick={find}>{t("Leave and find a game")}</Button>
  </div>
</Sheet>

<style>
  .seat-question {
    display: grid;
    gap: 0.75rem;
  }
  .public {
    display: grid;
    gap: 1.25rem;
    max-width: 40rem;
  }
  .head {
    display: grid;
    gap: 0.6rem;
  }
  .lead {
    color: var(--color-muted);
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
    0% { scale: 0.4; opacity: 0.9; }
    100% { scale: 1.6; opacity: 0; }
  }
</style>
