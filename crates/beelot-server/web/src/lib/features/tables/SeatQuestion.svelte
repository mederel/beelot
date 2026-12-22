<script lang="ts">
  // The question a quick match, a join or a new private table asks before replacing a seat this tab still
  // holds (US-273): keeping the current table is the safe choice, giving it up is explicit.
  import { t } from "$lib/i18n/i18n.svelte";
  import Button from "$lib/ui/Button.svelte";
  import Sheet from "$lib/ui/Sheet.svelte";

  let {
    open = $bindable(false),
    message,
    confirmLabel,
    onconfirm
  }: { open?: boolean; message: string; confirmLabel: string; onconfirm: () => void } = $props();
</script>

<Sheet bind:open variant="dialog" labelledby="seat-title" describedby="seat-message">
  <div class="seat-question">
    <h2 id="seat-title">{t("You are at a private table")}</h2>
    <p id="seat-message">{message}</p>
    <Button block onclick={() => (open = false)}>{t("Keep current table")}</Button>
    <Button block variant="danger" onclick={onconfirm}>{confirmLabel}</Button>
  </div>
</Sheet>

<style>
  .seat-question {
    display: grid;
    gap: 0.75rem;
  }
</style>
