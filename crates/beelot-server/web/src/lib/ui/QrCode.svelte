<script lang="ts">
  // A QR code of `text` (US-252), always black on white with its quiet zone, so that a camera reads it in every theme.
  // The encoder is loaded here, when a code is first shown.
  import { onMount } from "svelte";
  import { t } from "$lib/i18n/i18n.svelte";
  import { qrPath } from "$lib/models/qr";

  let { text, label }: { text: string; label: string } = $props();
  let code = $state<{ size: number; path: string } | null>(null);
  let failed = $state(false);

  onMount(async () => {
    try {
      const { encode } = await import("uqr");
      const { size, data } = encode(text, { border: 4 });
      code = { size, path: qrPath(data) };
    } catch {
      failed = true;
    }
  });
</script>

{#if code}
  <svg viewBox="0 0 {code.size} {code.size}" role="img" aria-label={label} shape-rendering="crispEdges">
    <rect width={code.size} height={code.size} fill="#fff" />
    <path d={code.path} fill="#000" />
  </svg>
{:else if failed}
  <p role="alert">{t("The QR code could not be drawn. Copy the link instead.")}</p>
{/if}

<style>
  svg {
    display: block;
    width: min(100%, 18rem);
    aspect-ratio: 1;
    margin-inline: auto;
    border-radius: 0.8rem;
    forced-color-adjust: none;
  }
</style>
