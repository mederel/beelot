<script lang="ts">
  // A hand shared by a link (US-234), opened without an account: the round stepped card by card, with the "what if".
  import { onMount } from "svelte";
  import { api, type ApiError } from "$lib/api/client";
  import { t } from "$lib/i18n/i18n.svelte";
  import type { SharedHand } from "$lib/models/hand-replay";
  import HandStepper from "$lib/features/replay/HandStepper.svelte";
  import Button from "$lib/ui/Button.svelte";

  let { token }: { token: string } = $props();

  let hand = $state<SharedHand | null>(null);
  let missing = $state(false);

  onMount(async () => {
    try {
      hand = await api.sharedHand(token);
    } catch (error) {
      if ((error as ApiError).status === 404) missing = true;
    }
  });

  const seatNames = $derived([t("North"), t("East"), t("South"), t("West")]);

  let shared = $state(false);
  // The same link as the review's Share hand: a messenger gets it when there is one, else it is copied (US-234).
  async function share() {
    try {
      const url = location.href;
      if (navigator.share) await navigator.share({ url });
      else await navigator.clipboard.writeText(url);
      shared = true;
    } catch {
      /* cancelled, or nothing can share it: the button stays */
    }
  }

</script>

<div class="page replay">
  <header class="head">
    <h1 class="page-title">{t("Shared hand")}</h1>
  </header>
  {#if missing}
    <p class="glass note" role="alert">{t("This hand no longer exists.")}</p>
  {:else if hand}
    <HandStepper {hand} {seatNames} whatIf={(body) => api.whatIf(token, body)} />
    <div class="share"><Button variant="ghost" onclick={share}>{shared ? t("Copied") : t("Share hand")}</Button></div>
  {/if}
</div>

<style>
  .replay {
    min-height: 100dvh;
    display: flex;
    flex-direction: column;
  }
  .share {
    display: flex;
    justify-content: center;
  }
</style>
