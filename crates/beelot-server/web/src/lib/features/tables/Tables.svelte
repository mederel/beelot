<script lang="ts">
  // Tables (US-273): one destination with three peer panels — Find game, Private, Friends. The panel is the
  // route's own (?panel= on /tables, or the panel of an older address such as /online/private), and choosing
  // another panel navigates to its address, so every panel can be linked to.
  import { t } from "$lib/i18n/i18n.svelte";
  import type { TablesPanel } from "$lib/models/routes";
  import { navigate, route } from "$lib/stores/router.svelte";
  import Segmented from "$lib/ui/Segmented.svelte";
  import FindGamePanel from "./FindGamePanel.svelte";
  import FriendsPanel from "./FriendsPanel.svelte";
  import PrivatePanel from "./PrivatePanel.svelte";
  import { panelPath } from "./tables-model";

  const current = $derived(route());
  const panel = $derived<TablesPanel>(current.panel ?? "find");
  const options = $derived<{ value: TablesPanel; label: string }[]>([
    { value: "find", label: t("Find a game") },
    { value: "private", label: t("Private") },
    { value: "friends", label: t("Friends") }
  ]);
</script>

<div class="page tables">
  <header class="head">
    <h1 class="page-title">{t("Tables")}</h1>
    <p class="lead">{t("Find a game, join your crew or bring your friends.")}</p>
  </header>

  <Segmented
    name="tables-panel"
    label={t("Tables")}
    visibleLabel={false}
    value={panel}
    {options}
    onchange={(next) => navigate(panelPath(next))}
  />

  {#if panel === "find"}
    <FindGamePanel />
  {:else if panel === "private"}
    <PrivatePanel />
  {:else}
    <FriendsPanel />
  {/if}
</div>

<style>
  .tables {
    display: grid;
    gap: 1.25rem;
    max-width: 44rem;
  }
  .head {
    display: grid;
    gap: 0.6rem;
  }
  .lead {
    color: var(--color-muted);
    max-width: 34rem;
  }
</style>
