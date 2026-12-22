<script lang="ts">
  // A page that cannot be shown (US-268, US-275): why, and where to go from here.
  import Logo from "$lib/brand/Logo.svelte";
  import WayOut from "./WayOut.svelte";
  let { title, text }: { title: string; text: string } = $props();
</script>

<div class="page lost">
  <Logo size="md" />
  <h1 class="page-title">{title}</h1>
  <p>{text}</p>
  <WayOut />
</div>

<style>
  .lost {
    display: grid;
    justify-items: start;
    gap: 1rem;
  }
</style>
