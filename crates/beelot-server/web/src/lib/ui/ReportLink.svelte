<script lang="ts">
  // "Report a problem" (US-245): opens a GitHub issue prefilled with the version, the screen and the language, and nothing
  // personal. Without a repository to report to (the server says which) there is no link.
  import { onMount } from "svelte";
  import { apiJson } from "$lib/api/client";
  import { language, t } from "$lib/i18n/i18n.svelte";
  import { reportUrl } from "$lib/models/game-feedback";
  import { router } from "$lib/stores/router.svelte";

  let { class: className = "" }: { class?: string } = $props();
  let info = $state<any>(null);

  onMount(() => {
    apiJson("/api/version")
      .then((answer) => (info = answer))
      .catch(() => {});
  });

  const href = $derived(info ? reportUrl({ repositoryUrl: info.repositoryUrl, version: info.version, path: router.path, language: language() }) : null);
</script>

{#if href}<a class={className} {href} target="_blank" rel="noopener noreferrer">{t("Report a problem")}</a>{/if}
