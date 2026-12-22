<script lang="ts">
  // The views of one destination as links between their addresses (US-268, US-275): Statistics and Leaderboard, Lessons and Rules.
  let { label, items }: { label: string; items: { href: string; text: string; current: boolean }[] } = $props();
</script>

<nav class="sub" aria-label={label}>
  {#each items as item (item.href)}<a href={item.href} aria-current={item.current ? "page" : undefined}>{item.text}</a>{/each}
</nav>

<style>
  /* A long word (Armenian, US-216) wraps inside its tab rather than pushing the page sideways. */
  .sub {
    display: inline-flex;
    justify-self: start;
    max-width: 100%;
    gap: 0.25rem;
    padding: 0.3rem;
    border-radius: 99px;
    background: rgb(var(--tint) / 0.06);
    border: 1px solid rgb(var(--tint) / 0.08);
  }
  /* The account button is fixed at the top right of every page: on a narrow screen the tabs start below it. */
  @media (max-width: 30rem) {
    .sub {
      margin-top: 2.5rem;
    }
  }
  a {
    min-width: 0;
    overflow-wrap: anywhere;
    padding: 0.75rem 1rem;
    border-radius: 99px;
    color: var(--color-muted);
    font-weight: 600;
    font-size: 0.9rem;
    text-align: center;
    text-decoration: none;
  }
  a[aria-current="page"] {
    color: #1b1203;
    background: var(--color-honey-400);
  }
</style>
