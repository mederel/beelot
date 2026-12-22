<script lang="ts">
  // Where to go from a page that cannot be shown (US-268, US-275): Play, Learn, the documentation, or try again.
  import { onMount } from "svelte";
  import { apiJson } from "$lib/api/client";
  import { t } from "$lib/i18n/i18n.svelte";
  import Button from "$lib/ui/Button.svelte";

  // The documentation is in the repository the server names (a fork names its own). Without a connection it cannot be
  // asked, and the project's repository stands in.
  const pagesIn = (repository: string) => `${repository.replace(/\/+$/, "")}/tree/main/pages/docs`;
  let docs = $state<string | null>(pagesIn("https://github.com/mederel/beelot"));

  onMount(() => {
    apiJson("/api/version")
      .then(({ repositoryUrl }) => {
        docs = typeof repositoryUrl === "string" && /^https?:\/\//.test(repositoryUrl) ? pagesIn(repositoryUrl) : null;
      })
      .catch(() => {});
  });
</script>

<div class="ways">
  <Button href="/">{t("Play")}</Button>
  <Button variant="secondary" href="/tutorial">{t("Learn")}</Button>
  {#if docs}<Button variant="link" href={docs} rel="noopener noreferrer">{t("Docs")}</Button>{/if}
  <Button variant="link" onclick={() => location.reload()}>{t("Retry")}</Button>
</div>

<style>
  .ways {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
  }
</style>
