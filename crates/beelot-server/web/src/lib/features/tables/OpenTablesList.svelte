<script lang="ts">
  // The open tables of this tab (US-273), shared by the Find game and Private panels: resume links, and on
  // the Private panel the invite code of a waiting private table (copy, link, share, QR) and an explicit
  // Forget.
  import { ArrowRight, Check, Copy, Link2, QrCode as QrIcon, Share2 } from "@lucide/svelte";
  import { t } from "$lib/i18n/i18n.svelte";
  import { inviteLinkUrl, type OpenTable } from "$lib/models/small";
  import Button from "$lib/ui/Button.svelte";
  import QrCode from "$lib/ui/QrCode.svelte";
  import Sheet from "$lib/ui/Sheet.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";

  let {
    tables,
    loading = false,
    forgettable = false,
    onforget
  }: { tables: OpenTable[]; loading?: boolean; forgettable?: boolean; onforget?: (table: OpenTable) => void } =
    $props();

  let copied = $state<string | null>(null);
  let linkCopied = $state<string | null>(null);
  let qrTable = $state<OpenTable | null>(null);
  let qrOpen = $state(false);

  function flash(set: (id: string | null) => void, id: string) {
    set(id);
    setTimeout(() => set(null), 2000);
  }

  async function copy(table: OpenTable) {
    try {
      await navigator.clipboard.writeText(table.code ?? "");
      flash((id) => (copied = id), table.id);
    } catch {
      /* the code stays visible to copy by hand */
    }
  }

  async function copyLink(table: OpenTable) {
    try {
      await navigator.clipboard.writeText(inviteLinkUrl(location.origin, table.code ?? ""));
      flash((id) => (linkCopied = id), table.id);
    } catch {
      /* the link stays visible to copy by hand */
    }
  }

  async function share(table: OpenTable) {
    try {
      await navigator.share({
        text: t("Join my Beelot table: code {0}", table.code ?? ""),
        url: inviteLinkUrl(location.origin, table.code ?? "")
      });
    } catch {
      /* sharing was cancelled */
    }
  }

  function showQr(table: OpenTable) {
    qrTable = table;
    qrOpen = true;
  }
</script>

<section class="card glass" aria-labelledby="open-tables-title">
  <h2 id="open-tables-title">{t("Your open tables")}</h2>
  {#if loading}
    <Skeleton label={t("Loading")} />
  {:else if tables.length === 0}
    <p class="muted">{t("No open tables.")}</p>
  {:else}
    <ul class="list">
      {#each tables as table (table.id)}
        <li class="open-table">
          <a class="row-link" href={table.path}>
            <span>{t("{0} · {1}", t(table.variantLabel), t(table.waiting ? "Waiting" : "Resume"))}</span>
            <ArrowRight size={18} aria-hidden="true" />
          </a>
          {#if table.kind === "PRIVATE" && table.code && table.waiting}
            <div class="invite">
              <strong class="code">{table.code}</strong>
              <Button size="sm" variant="secondary" onclick={() => copy(table)}>
                {#if copied === table.id}<Check size={16} aria-hidden="true" />{t("Copied")}{:else}<Copy
                    size={16}
                    aria-hidden="true"
                  />{t("Copy")}{/if}
              </Button>
              <Button size="sm" variant="secondary" onclick={() => copyLink(table)}>
                {#if linkCopied === table.id}<Check size={16} aria-hidden="true" />{t("Copied")}{:else}<Link2
                    size={16}
                    aria-hidden="true"
                  />{t("Copy link")}{/if}
              </Button>
              {#if typeof navigator !== "undefined" && "share" in navigator}
                <Button size="sm" variant="secondary" onclick={() => share(table)}
                  ><Share2 size={16} aria-hidden="true" />{t("Share")}</Button
                >
              {/if}
              <Button size="sm" variant="secondary" onclick={() => showQr(table)}
                ><QrIcon size={16} aria-hidden="true" />{t("QR code")}</Button
              >
            </div>
          {/if}
          {#if forgettable && onforget}
            <Button size="sm" variant="ghost" onclick={() => onforget(table)}>{t("Forget")}</Button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>

<Sheet bind:open={qrOpen} variant="dialog" labelledby="qr-title">
  <div class="qr">
    <h2 id="qr-title">{t("QR code")}</h2>
    {#if qrTable}
      <QrCode text={inviteLinkUrl(location.origin, qrTable.code ?? "")} label={t("QR code")} />
    {/if}
  </div>
</Sheet>

<style>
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
  .muted {
    color: var(--color-muted);
    font-size: 0.92rem;
  }
  .list {
    display: grid;
    gap: 0.4rem;
    list-style: none;
    padding: 0;
  }
  .open-table {
    display: grid;
    gap: 0.5rem;
  }
  .row-link {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 0.5rem;
    padding: 0.8rem 1rem;
    border-radius: 1rem;
    background: rgb(var(--tint) / 0.05);
    color: var(--color-ink);
    text-decoration: none;
    font-weight: 600;
  }
  .invite {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.4rem;
    padding-inline-start: 0.4rem;
  }
  .code {
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.12em;
  }
  .qr {
    display: grid;
    gap: 0.75rem;
    justify-items: center;
  }
</style>
