<script lang="ts">
  // A short message over the page (US-268): polite, or assertive for what the player must hear now.
  let { message, tone = "info", live = "polite" }: { message: string; tone?: "info" | "error"; live?: "polite" | "assertive" } = $props();
</script>

<div class="toast glass {tone}" role={live === "assertive" ? "alert" : "status"}>{message}</div>

<style>
  .toast {
    max-width: min(30rem, 100%);
    border-radius: var(--radius-xl);
    padding: 0.75rem 1rem;
  }
  .error {
    color: var(--color-coral-400);
  }
</style>
