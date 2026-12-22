<script lang="ts">
  // "Was this game fun?" at the end of a match (US-245): optional, dismissible, and anonymous (the server only counts).
  import { t } from "$lib/i18n/i18n.svelte";
  import Button from "$lib/ui/Button.svelte";
  import type { TableGame } from "./game.svelte";

  let { game, onclosed }: { game: TableGame; onclosed?: () => void } = $props();
  let thanked = $state(false);

  function answer(fun: boolean) {
    thanked = true;
    game.answerFun(fun);
    onclosed?.();
  }

  function notNow() {
    game.closeFeedback();
    onclosed?.();
  }
</script>

<section class="feedback glass" aria-labelledby="feedback-text">
  {#if thanked}
    <p role="status">{t("Thanks for your answer!")}</p>
  {:else}
    <p id="feedback-text">{t("Was this game fun?")}</p>
    <div class="row">
      <Button size="sm" variant="secondary" onclick={() => answer(true)}>{t("Yes")}</Button>
      <Button size="sm" variant="secondary" onclick={() => answer(false)}>{t("No")}</Button>
      <Button size="sm" variant="ghost" onclick={notNow}>{t("Not now")}</Button>
    </div>
    <small>{t("Only counted: nothing links your answer to you.")}</small>
  {/if}
</section>

<style>
  .feedback {
    display: grid;
    gap: 0.6rem;
    width: 100%;
    padding: 1rem;
    border-radius: 1.2rem;
  }
  small {
    color: var(--color-faint);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 0.45rem;
  }
</style>
