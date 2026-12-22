<script lang="ts">
  // The confirmation of an invite link /join/{code} (US-273): the code, the display name, Join and Watch,
  // with inline errors. Nothing is sent before the player asks, and a seat already held is given up only
  // after the question. Private tables are not blocked by the public leaver wait.
  import { Eye } from "@lucide/svelte";
  import { api, forgetTableSession, getPrivateSession, setPrivateSession } from "$lib/api/client";
  import { t } from "$lib/i18n/i18n.svelte";
  import { normalizeCode } from "$lib/models/small";
  import { account, defaultPlayerName } from "$lib/stores/account.svelte";
  import { navigate } from "$lib/stores/router.svelte";
  import Button from "$lib/ui/Button.svelte";
  import SeatQuestion from "./SeatQuestion.svelte";
  import { validJoinCode } from "./tables-model";

  let { code }: { code: string } = $props();
  const normalized = $derived(normalizeCode(code));
  const valid = $derived(validJoinCode(code));

  let name = $state(defaultPlayerName());
  let busy = $state(false);
  let message = $state("");
  let asking = $state(false);

  $effect(() => {
    if (account.name && (name === "" || name === t("Player"))) name = account.name;
  });

  function enter(access: { tableId: string; playerToken: string }) {
    setPrivateSession(access);
    navigate(`/online/private/table/${access.tableId}`);
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy || !valid) return;
    if (getPrivateSession()) asking = true;
    else void join();
  }

  async function join() {
    asking = false;
    if (busy) return;
    busy = true;
    message = "";
    try {
      const previous = getPrivateSession();
      if (previous) {
        await api.act(previous.tableId, { type: "leave" }).catch(() => {});
        forgetTableSession(previous.tableId);
        setPrivateSession(null);
      }
      enter(await api.join(normalized, name));
    } catch (error) {
      message = (error as Error).message;
    } finally {
      busy = false;
    }
  }

  async function watch() {
    if (busy || !valid) return;
    busy = true;
    message = "";
    try {
      enter(await api.watch(normalized));
    } catch (error) {
      message = (error as Error).message;
    } finally {
      busy = false;
    }
  }
</script>

<div class="page join">
  <header class="head">
    <h1 class="page-title">{t("Join a table.")}</h1>
    <p class="lead">{t("A friend invites you to this table. Join with your name, or just watch.")}</p>
  </header>

  <section class="card glass">
    <p class="code-line"><span class="label">{t("Invitation code")}</span> <strong class="code">{normalized || code}</strong></p>
    {#if !valid}
      <p class="message" role="alert">{t("An invitation code is six letters and digits.")}</p>
      <p><a class="link" href="/tables?panel=private">{t("Join friends")}</a></p>
    {:else}
      <form onsubmit={submit}>
        <label>
          <span class="label">{t("Your name")}</span>
          <input class="field" autocomplete="name" maxlength="30" name="playerName" required bind:value={name} />
        </label>
        <p class="message" role="alert">{message}</p>
        <div class="actions">
          <Button type="submit" {busy}>{t("Join table")}</Button>
          <Button variant="secondary" onclick={watch} disabled={busy}
            ><Eye size={18} aria-hidden="true" />{t("Watch this table")}</Button
          >
        </div>
      </form>
    {/if}
  </section>
</div>

<SeatQuestion
  bind:open={asking}
  message={t("This gives up your seat at your current table.")}
  confirmLabel={t("Leave and join this table")}
  onconfirm={join}
/>

<style>
  .join {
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
  .code-line {
    display: flex;
    align-items: baseline;
    gap: 0.6rem;
  }
  .code {
    font-size: 1.4rem;
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.12em;
  }
  form {
    display: grid;
    gap: 0.9rem;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
  .message {
    color: var(--color-muted);
  }
  .link {
    color: var(--color-ink);
    font-weight: 600;
  }
</style>
