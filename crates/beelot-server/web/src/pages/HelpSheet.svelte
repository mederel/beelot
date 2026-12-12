<script lang="ts">
  // The help sheet (US-123): the hint when the table has one, the card order and the rules, a link to the tutorial.
  import { Lightbulb, GraduationCap } from "@lucide/svelte";
  import { t } from "$lib/i18n/i18n.svelte";
  import { LESSONS } from "$lib/models/coach";
  import { lessonsDone } from "$lib/models/prefs";
  import { navigate, route } from "$lib/stores/router.svelte";
  import { local } from "$lib/storage";
  import { help } from "$lib/stores/sheets.svelte";
  import Sheet from "$lib/ui/Sheet.svelte";
  import Button from "$lib/ui/Button.svelte";
  import Rules from "./Rules.svelte";

  // /rules opens the sheet over home; closing it leaves the address.
  $effect(() => {
    if (route().sheet === "help" && !help.open) {
      help.routed = true;
      help.hint = null;
      help.tutorial = "here";
      help.onClose = null;
      help.open = true;
    }
  });

  // How far the player is in the course, read each time the sheet opens: the lessons are finished in another tab.
  const finished = $derived(help.open ? LESSONS.filter((lesson) => lessonsDone(local).includes(lesson.id)).length : 0);

  function closed(reason: string) {
    const after = help.onClose;
    help.onClose = null;
    if (help.routed && reason === "closed") navigate("/", { replace: true });
    help.routed = false;
    after?.(reason);
  }
</script>

<Sheet bind:open={help.open} labelledby="help-title" backCloses={!help.routed} onclose={closed} wide>
  <header class="head">
    <p class="eyebrow">{t("Help")}</p>
    <h2 id="help-title">{t("Rules reference")}</h2>
  </header>
  {#if help.hint}
    {@const hint = help.hint}
    <Button block onclick={() => { help.open = false; hint(); }}><Lightbulb size={18} aria-hidden="true" />{t("Ask for a hint")}</Button>
  {/if}
  <div class="body"><Rules /></div>
  {#if help.tutorial !== "none"}
    {@const newTab = help.tutorial === "tab"}
    <Button variant="secondary" block href="/tutorial" target={newTab ? "_blank" : undefined} rel={newTab ? "noopener" : undefined}>
      <GraduationCap size={18} aria-hidden="true" />{finished === 0 ? t("Start the 3-minute tutorial") : finished < LESSONS.length ? t("Resume the tutorial: {0} of {1} lessons done", finished, LESSONS.length) : t("Replay the tutorial")}
    </Button>
    {#if newTab}<p class="note">{t("The tutorial opens in a new tab: your game goes on here.")}</p>{/if}
  {/if}
</Sheet>

<style>
  .head {
    margin: 0.25rem 0 1rem;
  }
  h2 {
    font-size: 1.75rem;
    font-weight: 750;
  }
  .body {
    margin: 1.25rem 0;
  }
  .note {
    margin: 0.5rem 0 0;
    font-size: 0.85rem;
    text-align: center;
    color: var(--color-muted);
  }
</style>
