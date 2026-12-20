<script lang="ts" generics="T">
  // Loads a part of the app and shows it (US-268). A script that does not arrive, or a part that fails to draw, leaves a
  // message and Retry; what the player chose stays.
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n/i18n.svelte";
  import Button from "$lib/ui/Button.svelte";

  let { load, children }: { load: () => Promise<{ default: T }>; children: Snippet<[T]> } = $props();
  let attempt = $state(0);
  const loading = $derived.by(() => {
    void attempt;
    return load();
  });
</script>

{#snippet broken(retry: () => void)}
  <div class="page">
    <p role="alert">{t("This part of the page could not be loaded.")}</p>
    <Button variant="secondary" onclick={retry}>{t("Retry")}</Button>
  </div>
{/snippet}

<svelte:boundary>
  {#await loading then { default: Part }}
    {@render children(Part)}
  {:catch}
    {@render broken(() => attempt++)}
  {/await}
  {#snippet failed(_error, reset)}
    {@render broken(() => {
      attempt++;
      reset();
    })}
  {/snippet}
</svelte:boundary>
