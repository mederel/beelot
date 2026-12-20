<script lang="ts">
  // An address that is no page of the app (US-268): where to go from here.
  import { onMount } from "svelte";
  import { apiJson } from "$lib/api/client";
  import Logo from "$lib/brand/Logo.svelte";
  import { t } from "$lib/i18n/i18n.svelte";
  import Button from "$lib/ui/Button.svelte";

  let docs = $state<string | null>(null);

  // The documentation is in the repository the server names; without one there is no link.
  onMount(() => {
    apiJson("/api/version")
      .then(({ repositoryUrl }) => {
        if (typeof repositoryUrl === "string" && /^https?:\/\//.test(repositoryUrl)) docs = `${repositoryUrl.replace(/\/+$/, "")}/tree/main/pages/docs`;
      })
      .catch(() => {});
  });
</script>

<div class="page lost">
  <Logo size="md" />
  <h1 class="page-title">{t("Page not found")}</h1>
  <p>{t("This page does not exist or has moved.")}</p>
  <div class="ways">
    <Button href="/">{t("Play")}</Button>
    <Button variant="secondary" href="/tutorial">{t("Learn")}</Button>
    {#if docs}<Button variant="link" href={docs} rel="noopener noreferrer">{t("Docs")}</Button>{/if}
    <Button variant="link" onclick={() => location.reload()}>{t("Retry")}</Button>
  </div>
</div>

<style>
  .lost {
    display: grid;
    justify-items: start;
    gap: 1rem;
  }
  .ways {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
  }
</style>
