<script lang="ts">
  // The rules reference (US-123, US-275): every variant, found by search, one shown at a time; `?game=` names it. It works
  // offline: everything here is in the build.
  import LearnTabs from "$lib/features/learn/LearnTabs.svelte";
  import { searchRules, variantOfSlug } from "$lib/features/learn/rules-content";
  import VariantRules from "$lib/features/learn/VariantRules.svelte";
  import { language, t } from "$lib/i18n/i18n.svelte";
  import { loadLastSuccessful } from "$lib/models/setup-memory";
  import { catalogOf } from "$lib/models/variant-catalog";
  import { route } from "$lib/stores/router.svelte";
  import { local } from "$lib/storage";

  let q = $state("");
  const last = loadLastSuccessful(local, language()).setup.variant;
  const shown = $derived(variantOfSlug(route().params.variant) ?? last);
  const found = $derived(searchRules(q, t));

  // Choosing a variant brings its rules into view; arriving on the page does not move it.
  let article = $state<HTMLElement>();
  let previous: string | null = null;
  $effect(() => {
    const variant = shown;
    if (previous && previous !== variant) article?.scrollIntoView({ block: "start" });
    previous = variant;
  });
</script>

<div class="page learn">
  <LearnTabs current="rules" />
  <header>
    <p class="eyebrow">{t("Learn Belote")}</p>
    <h1 class="page-title">{t("Rules reference")}</h1>
  </header>
  <label>
    <span class="label">{t("Search the rules")}</span>
    <input class="field" type="search" autocomplete="off" bind:value={q} />
  </label>
  {#if found.length}
    <nav aria-label={t("Game variant")}>
      <ul>
        {#each found as entry (entry.slug)}
          <li><a href="/rules?game={entry.slug}" aria-current={entry.variant === shown ? "true" : undefined}>{t(entry.name)}</a></li>
        {/each}
      </ul>
    </nav>
  {:else}
    <p role="status">{t("No rule matches your search.")}</p>
  {/if}
  <div class="shown glass" bind:this={article}>
    {#key catalogOf(shown).slug}<VariantRules variant={shown} />{/key}
  </div>
</div>

<style>
  .learn {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 1rem;
    max-width: 40rem;
  }
  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
    list-style: none;
    padding: 0;
  }
  li {
    min-width: 0;
  }
  a {
    display: inline-flex;
    align-items: center;
    min-height: 2.75rem;
    padding: 0.4rem 0.9rem;
    border-radius: 99px;
    border: 1px solid rgb(var(--tint) / 0.14);
    background: rgb(var(--tint) / 0.06);
    font-weight: 600;
    font-size: 0.9rem;
    text-decoration: none;
    overflow-wrap: anywhere;
  }
  a[aria-current="true"] {
    color: #1b1203;
    background: var(--color-honey-400);
  }
  .shown {
    padding: 1.25rem 1rem;
    border-radius: 1.6rem;
    scroll-margin-top: 1rem;
  }
</style>
