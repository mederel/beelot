<script lang="ts">
  // A labelled control with its hint and its error (US-268). The control, given as children, uses the id in `for` and may
  // name `{for}-hint` and `{for}-error` in its aria-describedby.
  import type { Snippet } from "svelte";

  let { label, for: id, hint, error, children }: { label: string; for: string; hint?: string; error?: string; children: Snippet } = $props();
</script>

<div>
  <label class="label" for={id}>{label}</label>
  {@render children()}
  {#if hint}<p class="hint" id="{id}-hint">{hint}</p>{/if}
  {#if error}<p class="message" id="{id}-error" role="alert">{error}</p>{/if}
</div>

<style>
  .hint {
    margin-top: 0.35rem;
    font-size: 0.85rem;
    color: var(--color-muted);
  }
</style>
