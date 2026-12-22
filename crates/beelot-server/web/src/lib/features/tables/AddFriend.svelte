<script lang="ts">
  // The confirmation of a friend link /friends/add/{code} (US-273): an explicit Add friend, the server's
  // answer inline, and the sign-in offer when the player is a guest. Nothing is sent before the player asks.
  import { UserPlus } from "@lucide/svelte";
  import { apiJson, tableRequest, type ApiError } from "$lib/api/client";
  import { t } from "$lib/i18n/i18n.svelte";
  import { linkMessage, normalizeCode } from "$lib/models/small";
  import { loadFriends } from "$lib/stores/friends.svelte";
  import Button from "$lib/ui/Button.svelte";

  let { code }: { code: string } = $props();
  const normalized = $derived(normalizeCode(code));

  let busy = $state(false);
  let message = $state("");
  let done = $state(false);
  let guest = $state(false);

  async function add() {
    if (busy) return;
    busy = true;
    message = "";
    guest = false;
    try {
      const result = await apiJson("/api/friends/link", tableRequest("POST", { code: normalized }));
      const { text: key, values } = linkMessage(result);
      message = t(key, ...values);
      done = true;
      loadFriends();
    } catch (error) {
      guest = (error as ApiError).status === 401;
      message = guest ? t("Sign in to add friends, then open the link again.") : (error as Error).message;
    } finally {
      busy = false;
    }
  }
</script>

<div class="page friend">
  <header class="head">
    <h1 class="page-title">{t("Add a friend.")}</h1>
    <p class="lead">{t("A friend shared their link with you. Add them to your friends?")}</p>
  </header>

  <section class="card glass">
    {#if done}
      <p role="status">{message}</p>
      <div><Button href="/tables?panel=friends">{t("Friends")}</Button></div>
    {:else if guest}
      <p class="message" role="alert">{message}</p>
      <div><Button href="/settings" variant="secondary">{t("Sign in")}</Button></div>
    {:else}
      <p class="message" role="alert">{message}</p>
      <div class="actions">
        <Button onclick={add} {busy}><UserPlus size={18} aria-hidden="true" />{t("Add friend")}</Button>
        {#if message}<Button variant="secondary" onclick={add}>{t("Retry")}</Button>{/if}
      </div>
    {/if}
  </section>
</div>

<style>
  .friend {
    display: grid;
    gap: 1.25rem;
    max-width: 40rem;
  }
  .head {
    display: grid;
    gap: 0.6rem;
  }
  .lead {
    color: var(--color-muted);
  }
  .card {
    display: grid;
    gap: 0.9rem;
    align-content: start;
    padding: 1.25rem;
    border-radius: 1.5rem;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
  .message {
    color: var(--color-muted);
  }
</style>
