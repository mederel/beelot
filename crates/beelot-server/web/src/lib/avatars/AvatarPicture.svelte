<script lang="ts">
  // An avatar as Settings shows it in its picker (US-235): the colour and the drawing, with nothing of a seat. Settings is a
  // page loaded apart, and importing the seat's Avatar.svelte from it made the build split that component (and the suit
  // symbol) into chunks of their own that every page then preloaded; this one lives in the page's own chunk.
  import { AVATAR_COLOURS, type AvatarId } from "./avatars";
  import type { Part } from "./avatar-art";

  let { avatar, size = "2.2rem" }: { avatar: AvatarId; size?: string } = $props();

  let art = $state<Record<string, Part[]> | null>(null);
  $effect(() => {
    if (!art) void import("./avatar-art").then((module) => (art = module.ART));
  });
</script>

<svg viewBox="0 0 64 64" style:--size={size} aria-hidden="true" data-avatar={avatar}>
  <rect width="64" height="64" fill={AVATAR_COLOURS[avatar]} />
  {#each art?.[avatar] ?? [] as [tag, attributes], index (index)}<svelte:element this={tag} {...attributes} />{/each}
</svg>

<style>
  svg {
    display: block;
    width: var(--size);
    height: var(--size);
    border-radius: 50%;
    overflow: hidden;
  }
</style>
