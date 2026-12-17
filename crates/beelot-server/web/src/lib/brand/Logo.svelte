<script lang="ts">
  // The wordmark: the brand mark of the favicon and the README, and "beelot" in Bricolage, honey on night. Live text, so it
  // is crisp at every size. The mark is an image (US-267): the file's gradient ids cannot clash with another copy's.
  let { size = "md" }: { size?: "sm" | "md" | "lg" } = $props();
</script>

<span class="logo {size}">
  <img class="mark" src="/favicon.svg" alt="" />
  <span class="word">beelot</span>
</span>

<style>
  .logo {
    display: inline-flex;
    align-items: center;
    gap: 0.28em;
    font-family: var(--font-display);
    font-weight: 800;
    letter-spacing: -0.045em;
    line-height: 1;
  }
  .mark {
    width: 1.35em;
    height: 1.35em;
  }
  .sm {
    font-size: 1.35rem;
  }
  .md {
    font-size: 1.75rem;
  }
  .lg {
    font-size: clamp(2.4rem, 9vw, 3.4rem);
  }
  .word {
    background: linear-gradient(180deg, #fff6d9 0%, var(--color-honey-400) 55%, var(--color-honey-600) 100%);
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
    padding-bottom: 0.06em;
  }
</style>
