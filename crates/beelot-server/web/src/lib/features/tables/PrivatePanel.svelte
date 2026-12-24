<script lang="ts">
  // Private (US-070, US-124, US-273): create a table, join or watch one with its six-character code, and the
  // open tables of this tab with their invite code and an explicit Forget. Joining gives up a seat this tab
  // still holds only when the player says so; watching never does.
  import { ArrowRight, Eye, Plus } from "@lucide/svelte";
  import { onMount } from "svelte";
  import { api, forgetTableSession, getPrivateSession, setPrivateSession } from "$lib/api/client";
  import { t } from "$lib/i18n/i18n.svelte";
  import type { OpenTable } from "$lib/models/small";
  import { account, defaultPlayerName } from "$lib/stores/account.svelte";
  import { navigate } from "$lib/stores/router.svelte";
  import { notices } from "$lib/stores/notices.svelte";
  import Button from "$lib/ui/Button.svelte";
  import CodeBoxes from "$lib/ui/CodeBoxes.svelte";
  import { keepInView } from "$lib/ui/keepInView";
  import OpenTablesList from "./OpenTablesList.svelte";
  import SeatQuestion from "./SeatQuestion.svelte";
  import { forgetOpenTable, loadOpenTables } from "./open-tables";

  let name = $state(defaultPlayerName());
  let code = $state("");
  let busy = $state(false);
  let message = $state("");
  let asking = $state(false);
  let open = $state<OpenTable[]>([]);
  let openLoading = $state(true);

  $effect(() => {
    if (account.name && (name === "" || name === t("Player"))) name = account.name;
  });

  function enter(access: { tableId: string; playerToken: string }) {
    setPrivateSession(access);
    navigate(`/online/private/table/${access.tableId}`);
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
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
      enter(await api.join(code, name));
    } catch (error) {
      message = (error as Error).message;
    } finally {
      busy = false;
    }
  }

  async function watch() {
    message = "";
    try {
      enter(await api.watch(code));
    } catch (error) {
      message = (error as Error).message;
    }
  }

  async function forget(table: OpenTable) {
    await forgetOpenTable(table);
    open = open.filter((entry) => entry.id !== table.id);
  }

  onMount(async () => {
    message = notices.take("/online/private") || notices.take("/tables");
    open = await loadOpenTables();
    openLoading = false;
  });
</script>

<div class="panel">
  <div class="grid">
    <section class="card create glass">
      <span class="badge"><Plus size={22} aria-hidden="true" /></span>
      <h2>{t("Create a table")}</h2>
      <p>{t("You get a code to share. Friends join in one tap; bots can fill the empty seats.")}</p>
      <Button href="/online/private/new" size="lg" block
        >{t("Create a private table")} <ArrowRight size={18} aria-hidden="true" /></Button
      >
    </section>

    <form class="card glass" onsubmit={submit} {@attach keepInView}>
      <h2>{t("Join friends")}</h2>
      <label>
        <span class="label">{t("Your name")}</span>
        <input class="field" autocomplete="name" maxlength="30" name="playerName" required bind:value={name} />
      </label>
      <span class="label" id="invitation-code-label">{t("Invitation code")}</span>
      <CodeBoxes bind:value={code} labelledby="invitation-code-label" />
      <div class="actions">
        <Button type="submit" {busy}>{t("Join table")}</Button>
        <Button variant="secondary" onclick={watch}><Eye size={18} aria-hidden="true" />{t("Watch this table")}</Button>
      </div>
    </form>
  </div>

  <p class="message" role="alert">{message}</p>

  <OpenTablesList tables={open} loading={openLoading} forgettable onforget={forget} />
</div>

<SeatQuestion
  bind:open={asking}
  message={t("This gives up your seat at your current table.")}
  confirmLabel={t("Leave and join this table")}
  onconfirm={join}
/>

<style>
  .panel {
    display: grid;
    gap: 1.25rem;
  }
  .grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 1rem;
  }
  @media (min-width: 900px) {
    .grid {
      grid-template-columns: 1fr 1.2fr;
    }
  }
  .card {
    display: grid;
    gap: 0.9rem;
    align-content: start;
    padding: 1.25rem;
    border-radius: 1.5rem;
  }
  .card h2 {
    font-size: 1.3rem;
    font-weight: 700;
  }
  .create p {
    color: var(--color-muted);
    font-size: 0.92rem;
  }
  .create {
    background: linear-gradient(150deg, rgb(var(--honey-rgb) / 0.16), rgb(var(--tint) / 0.03));
  }
  .badge {
    display: grid;
    place-items: center;
    width: 3rem;
    height: 3rem;
    border-radius: 1rem;
    color: var(--color-on-honey);
    background: linear-gradient(140deg, var(--color-honey-300), var(--color-honey-600));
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
