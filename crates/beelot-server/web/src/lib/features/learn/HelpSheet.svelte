<script lang="ts">
  // The help sheet (US-123, US-275): the rule of the turn and the hint when the table has them, the rules of the variant being
  // played, links to all the rules and to the tutorial. The table and the setup mount it, so that its rules are there when it
  // opens and nothing moves, and so that they are not in the first script.
  import { Lightbulb, GraduationCap } from "@lucide/svelte";
  import { t } from "$lib/i18n/i18n.svelte";
  import { LESSONS } from "$lib/models/coach";
  import { lessonsDone } from "$lib/models/prefs";
  import { local } from "$lib/storage";
  import { catalogOf } from "$lib/models/variant-catalog";
  import VariantRules from "./VariantRules.svelte";
  import { onDestroy } from "svelte";
  import { help } from "$lib/stores/sheets.svelte";
  import Sheet from "$lib/ui/Sheet.svelte";
  import Button from "$lib/ui/Button.svelte";

  // How far the player is in the course, read each time the sheet opens: the lessons are finished in another tab.
  const finished = $derived(help.open ? LESSONS.filter((lesson) => lessonsDone(local).includes(lesson.id)).length : 0);

  // The sheet goes with the screen that mounts it (the table or the setup): it is not open on the next one.
  onDestroy(() => {
    help.open = false;
    help.onClose = null;
  });

  function closed(reason: string) {
    const after = help.onClose;
    help.onClose = null;
    after?.(reason);
  }

  const slug = $derived(help.variant ? catalogOf(help.variant).slug : null);
</script>

<Sheet bind:open={help.open} labelledby="help-title" backCloses onclose={closed} wide>
  <header class="head">
    <p class="eyebrow">{t("Help")}</p>
    <h2 id="help-title">{t("Rules reference")}</h2>
  </header>
  {#if help.rule}<p class="rule">{help.rule}</p>{/if}
  {#if help.hint}
    {const hint = $derived(help.hint)}
    <Button block onclick={() => { help.open = false; hint(); }}><Lightbulb size={18} aria-hidden="true" />{t("Ask for a hint")}</Button>
  {/if}
  <div class="body">
    {#if help.open && help.variant}
      <VariantRules variant={help.variant} playFirst />
    {/if}
    <Button variant="link" href={slug ? `/rules?game=${slug}` : "/rules"} target={help.tutorial !== "here" ? "_blank" : undefined} rel={help.tutorial !== "here" ? "noopener" : undefined}>{t("All rules")}</Button>
  </div>
  {#if help.tutorial !== "none"}
    {const newTab = $derived(help.tutorial === "tab")}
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
  .rule {
    margin-bottom: 0.75rem;
    font-weight: 700;
    color: var(--text-honey);
  }
  .note {
    margin: 0.5rem 0 0;
    font-size: 0.85rem;
    text-align: center;
    color: var(--color-muted);
  }
</style>
