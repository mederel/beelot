<script lang="ts">
  // The update screen of an app older than the server's minimum (US-317). It covers the page: the game needs a newer app.
  import { t } from "$lib/i18n/i18n.svelte";

  let { minVersion }: { minVersion: string } = $props();
</script>

<div class="update-required" role="alertdialog" aria-labelledby="update-required-title" aria-describedby="update-required-text">
  <h1 id="update-required-title">{t("Update Beelot to keep playing")}</h1>
  <p id="update-required-text">{t("This app is too old for the Beelot server. Update it to keep playing.")}</p>
  {#if minVersion}
    <p>{t("Minimum version")}: {minVersion}</p>
  {/if}
</div>

<style>
  .update-required {
    position: fixed;
    inset: 0;
    z-index: 1000;
    display: grid;
    place-content: center;
    gap: 0.75rem;
    padding: 1.5rem;
    text-align: center;
    background: var(--color-paper, #fff);
    color: var(--color-ink, #111);
  }
</style>
