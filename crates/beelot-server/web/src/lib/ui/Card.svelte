<script lang="ts">
  // A panel of related content (US-268); with a label it is a region a screen reader can jump to.
  import type { Snippet } from "svelte";

  let { label, class: extra = "", children }: { label?: string; class?: string; children: Snippet } = $props();
</script>

<section class="card glass {extra}" aria-label={label}>
  {@render children()}
</section>

<style>
  .card {
    border-radius: var(--radius-2xl);
    padding: 1rem;
  }
</style>
