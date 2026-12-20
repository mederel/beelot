<script lang="ts">
  // The place of content still on its way (US-268): it holds the space, so nothing moves when the content arrives.
  let { label, width = "100%" }: { label: string; width?: string } = $props();
</script>

<div class="skeleton" role="status" style:width>
  <span class="visually-hidden">{label}</span>
</div>

<style>
  .skeleton {
    min-height: 2.75rem;
    border-radius: var(--radius-xl);
    background: rgb(var(--tint) / 0.08);
  }
  :global([data-effects="full"]) .skeleton {
    background: linear-gradient(100deg, rgb(var(--tint) / 0.06) 30%, rgb(var(--tint) / 0.14) 50%, rgb(var(--tint) / 0.06) 70%) 0 0 / 200% 100%;
    animation: var(--animate-shimmer);
  }
</style>
