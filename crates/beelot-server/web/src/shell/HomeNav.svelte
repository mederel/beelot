<script lang="ts">
  // The home page's sticky bar (US-250): anchors to its sections and a link to the rules, the section in view marked. It is
  // a row that scrolls sideways when the phone is too narrow for it. A click scrolls by script, since the router would take
  // a link to "/#learn" for a visit to "/"; the smooth scroll stops under `prefers-reduced-motion`.
  import { onMount } from "svelte";
  import { t } from "$lib/i18n/i18n.svelte";
  import { activeAnchor, HOME_NAV, type HomeAnchor } from "$lib/models/home-nav";

  const ANCHORS: HomeAnchor[] = ["play", "private", "learn"];
  let bar: HTMLElement;
  let current = $state<HomeAnchor>("play");

  function update() {
    const line = bar.getBoundingClientRect().bottom + 8;
    const tops = Object.fromEntries(ANCHORS.map((id) => [id, document.getElementById(id)?.getBoundingClientRect().top ?? Infinity])) as Record<HomeAnchor, number>;
    const atEnd = window.innerHeight + window.scrollY >= document.documentElement.scrollHeight - 2;
    current = activeAnchor(tops, line, atEnd);
  }

  // A link the keyboard reaches is brought whole into the bar: the browser's own scroll leaves a link at the edge partly hidden.
  function reveal(event: FocusEvent) {
    (event.currentTarget as HTMLElement).scrollIntoView({ block: "nearest", inline: "nearest" });
  }

  function go(event: MouseEvent, anchor: HomeAnchor | null) {
    if (!anchor || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    document.getElementById(anchor)?.scrollIntoView({ behavior: reduced ? "auto" : "smooth", block: "start" });
    current = anchor;
  }

  onMount(() => {
    update();
    window.addEventListener("scroll", update, { passive: true });
    window.addEventListener("resize", update);
    return () => {
      window.removeEventListener("scroll", update);
      window.removeEventListener("resize", update);
    };
  });
</script>

<nav class="homenav" bind:this={bar} aria-label={t("Home sections")} data-testid="home-nav">
  {#each HOME_NAV as item (item.label)}
    <a href={item.href} aria-current={item.anchor && item.anchor === current ? "location" : undefined} onclick={(event) => go(event, item.anchor)} onfocus={reveal}>{t(item.label)}</a>
  {/each}
</nav>

<style>
  .homenav {
    position: sticky;
    top: max(0.5rem, env(safe-area-inset-top));
    z-index: 30;
    display: flex;
    gap: 0.25rem;
    padding: 0.25rem;
    overflow-x: auto;
    /* A focused link scrolls whole into the bar, not just to its edge (the keyboard's Tab). */
    scroll-padding-inline: 0.5rem;
    scrollbar-width: none;
    border-radius: 1.2rem;
    background: linear-gradient(180deg, rgb(32 28 62 / 0.78), rgb(16 14 32 / 0.86));
    border: 1px solid rgb(255 255 255 / 0.1);
    box-shadow: 0 10px 28px -12px rgb(0 0 0 / 0.8);
    backdrop-filter: blur(18px) saturate(160%);
    -webkit-backdrop-filter: blur(18px) saturate(160%);
  }
  .homenav::-webkit-scrollbar {
    display: none;
  }
  a {
    flex: 1 0 auto;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-height: 2.75rem;
    padding-inline: 0.9rem;
    border-radius: 0.95rem;
    color: var(--color-muted);
    font-size: 0.9rem;
    font-weight: 650;
    white-space: nowrap;
    text-decoration: none;
  }
  a:hover {
    color: var(--color-ink);
  }
  a[aria-current="location"] {
    color: var(--color-ink);
    background: linear-gradient(180deg, rgb(255 194 46 / 0.22), rgb(255 159 28 / 0.1));
    box-shadow: inset 0 0 0 1px rgb(255 194 46 / 0.35);
  }
</style>
