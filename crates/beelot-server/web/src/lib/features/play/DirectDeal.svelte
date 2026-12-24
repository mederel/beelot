<script lang="ts">
  // The direct-deal link /play/now (US-283): the usual game is dealt at once, with the same controller as Home's
  // one-tap deal. The address is then replaced by the table's, so Back and a refresh open the table and never deal again.
  import { onDestroy, onMount } from "svelte";
  import { api, setPrivateSession } from "$lib/api/client";
  import { createDealController, type DealState } from "$lib/features/play/deal-controller";
  import { usualGame } from "$lib/features/play/home-model";
  import { seatCountOf } from "$lib/models/seat-count";
  import { t, language } from "$lib/i18n/i18n.svelte";
  import { defaultPlayerName } from "$lib/stores/account.svelte";
  import { navigate } from "$lib/stores/router.svelte";
  import { local } from "$lib/storage";
  import Button from "$lib/ui/Button.svelte";

  const usual = usualGame(local, language());
  // The link's source (US-283), sent with the deal so the server can count direct deals per source (US-286).
  const source = typeof location === "undefined" ? "" : new URLSearchParams(location.search).get("source") ?? "";
  let dealing = $state<DealState>({ status: "idle", message: "", canRetry: false, notRemembered: false });
  const controller = createDealController({
    createTable: (body) => api.createTable(source ? { ...body, source } : body),
    storage: local,
    navigate: (path) => navigate(path, { replace: true }),
    setPrivateSession,
    onchange: (state) => (dealing = state)
  });

  function names() {
    if (usual.mode !== "pass") return { playerName: defaultPlayerName() };
    // Pass and play needs two names before the server takes it, as on Home.
    const two = seatCountOf(usual.setup.variant, usual.setup.players) === 2;
    return { seats: two ? [t("First player"), t("Second player"), "", ""] : [t("First player"), "", t("Second player"), ""] };
  }

  // Once per visit: the page is dealt when it opens, and its address changes to the table after that.
  onMount(() => {
    void controller.deal(usual.setup, usual.mode, names());
  });

  onDestroy(() => controller.dispose());
</script>

<div class="page direct">
  <section class="card glass" aria-live="polite">
    <h1 class="page-title">{t("Dealing")}</h1>
    {#if dealing.status === "failed" || dealing.status === "invalid"}
      <p class="message" role="alert">{dealing.message || t("The game could not be dealt.")}</p>
      <div class="actions">
        {#if dealing.canRetry}
          <Button onclick={() => controller.retry()}>{t("Retry")}</Button>
        {/if}
        <a class="link" href="/games">{t("Choose game")}</a>
      </div>
    {/if}
  </section>
</div>

<style>
  .direct {
    display: grid;
    gap: 1.25rem;
    max-width: 40rem;
  }
  .card {
    display: grid;
    gap: 0.9rem;
    align-content: start;
    padding: 1.25rem;
    border-radius: 1.5rem;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: center;
  }
  .message {
    color: var(--color-muted);
  }
  .link {
    color: var(--color-ink);
    font-weight: 600;
  }
</style>
