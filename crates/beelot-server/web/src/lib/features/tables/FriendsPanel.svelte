<script lang="ts">
  // Friends (US-070, US-273): the friend link to copy or share, the requests, the presence and the Invite
  // button that sends a friend to the private table this tab holds. Guests see the sign-in offer; a failed
  // load says so and offers Retry.
  import { Check, Copy, Link2, Share2, UserMinus, UserPlus, X } from "@lucide/svelte";
  import { getPrivateSession } from "$lib/api/client";
  import { t } from "$lib/i18n/i18n.svelte";
  import { friendLinkUrl, sortFriends } from "$lib/models/small";
  import { account } from "$lib/stores/account.svelte";
  import { friendAction, friends, inviteFriend, loadFriends } from "$lib/stores/friends.svelte";
  import Button from "$lib/ui/Button.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";

  // The table this tab holds a seat at, if any: the Invite buttons target it.
  const seat = getPrivateSession();

  let copied = $state(false);
  let invited = $state<string[]>([]);
  let message = $state("");

  async function copyLink() {
    if (!friends.data) return;
    try {
      await navigator.clipboard.writeText(friendLinkUrl(location.origin, friends.data.code));
      copied = true;
      setTimeout(() => (copied = false), 2000);
    } catch {
      /* the link stays visible to copy by hand */
    }
  }

  async function shareLink() {
    if (!friends.data) return;
    try {
      await navigator.share({ text: t("Add me as a friend on Beelot"), url: friendLinkUrl(location.origin, friends.data.code) });
    } catch {
      /* sharing was cancelled */
    }
  }

  async function invite(friendId: string) {
    if (!seat) return;
    message = "";
    try {
      await inviteFriend(seat.tableId, friendId);
      invited = [...invited, friendId];
    } catch (error) {
      message = (error as Error).message;
    }
  }
</script>

{#if !account.loaded}
  <Skeleton label={t("Loading")} />
{:else if !account.signedIn}
  <section class="card glass">
    <h2>{t("Friends")}</h2>
    <p class="muted">{t("Sign in to see your friends.")}</p>
    <div><Button href="/settings" variant="secondary">{t("Sign in")}</Button></div>
  </section>
{:else if friends.error && !friends.data}
  <section class="card glass">
    <h2>{t("Friends")}</h2>
    <p class="message" role="alert">{t("Something went wrong. Please try again.")}</p>
    <div><Button variant="secondary" onclick={() => loadFriends()}>{t("Retry")}</Button></div>
  </section>
{:else if !friends.data}
  <Skeleton label={t("Loading")} />
{:else}
  {const data = $derived(friends.data!)}
  <section class="card glass friends">
    <h2>{t("Friends")}</h2>
    <div class="link-row">
      <label class="grow">
        <span class="label"><Link2 size={14} aria-hidden="true" /> {t("Your friend link")}</span>
        <input
          class="field"
          readonly
          value={friendLinkUrl(location.origin, data.code)}
          onfocus={(event) => (event.currentTarget as HTMLInputElement).select()}
        />
      </label>
      <Button variant="secondary" onclick={copyLink}
        >{#if copied}<Check size={18} aria-hidden="true" />{t("Copied")}{:else}<Copy size={18} aria-hidden="true" />{t(
            "Copy"
          )}{/if}</Button
      >
      {#if typeof navigator !== "undefined" && "share" in navigator}
        <Button variant="secondary" onclick={shareLink}><Share2 size={18} aria-hidden="true" />{t("Share")}</Button>
      {/if}
    </div>
    {#if data.requests.length}
      <h3>{t("Friend requests")}</h3>
      <ul class="list">
        {#each data.requests as person (person.id)}
          <li class="friend">
            <span class="who"><UserPlus size={18} aria-hidden="true" />{person.name}</span>
            <span class="buttons">
              <Button size="sm" onclick={() => friendAction("POST", `/api/friends/${person.id}/accept`)}>{t("Accept")}</Button>
              <Button size="sm" variant="secondary" onclick={() => friendAction("DELETE", `/api/friends/${person.id}`)}
                ><X size={16} aria-hidden="true" />{t("Decline")}</Button
              >
            </span>
          </li>
        {/each}
      </ul>
    {/if}
    {#if data.friends.length}
      <ul class="list">
        {#each sortFriends(data.friends) as friend (friend.id)}
          <li class="friend">
            <span class="who"
              ><span class={["dot", { online: (friend.online) }]}  aria-hidden="true"></span>{friend.name}<small
                >{friend.online === undefined ? "" : t(friend.online ? "Online" : "Offline")}</small
              ></span
            >
            <span class="buttons">
              <Button
                size="sm"
                variant="secondary"
                disabled={!seat || invited.includes(friend.id)}
                onclick={() => invite(friend.id)}
              >
                {#if invited.includes(friend.id)}<Check size={16} aria-hidden="true" />{t("Invited")}{:else}<UserPlus
                    size={16}
                    aria-hidden="true"
                  />{t("Invite")}{/if}
              </Button>
              <Button size="sm" variant="ghost" onclick={() => friendAction("DELETE", `/api/friends/${friend.id}`)}
                ><UserMinus size={16} aria-hidden="true" />{t("Remove")}</Button
              >
            </span>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="muted">{t("No friends yet. Share your link: when someone opens it and you accept, you are friends.")}</p>
    {/if}
    {#if !seat && data.friends.length}
      <p class="muted">{t("Open a private table to invite your friends.")}</p>
    {/if}
    <p class="message" role="alert">{message}</p>
  </section>
{/if}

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
  .card h3 {
    font-size: 1rem;
    color: var(--color-muted);
  }
  .muted {
    color: var(--color-muted);
    font-size: 0.92rem;
  }
  .message {
    color: var(--color-muted);
  }
  .list {
    display: grid;
    gap: 0.4rem;
    list-style: none;
    padding: 0;
  }
  .link-row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: flex-end;
  }
  .grow {
    flex: 1;
    min-width: 0;
  }
  .label :global(svg) {
    display: inline;
    vertical-align: -2px;
  }
  .friend {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    padding: 0.55rem 0.4rem 0.55rem 0.9rem;
    border-radius: 1rem;
    background: rgb(var(--tint) / 0.04);
  }
  .who {
    display: inline-flex;
    align-items: center;
    gap: 0.55rem;
    font-weight: 600;
    min-width: 0;
  }
  .who small {
    color: var(--color-faint);
    font-weight: 500;
  }
  .buttons {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 0.3rem;
  }
  .dot {
    width: 0.6rem;
    height: 0.6rem;
    border-radius: 50%;
    background: var(--color-faint);
  }
  .dot.online {
    background: var(--color-mint-400);
    box-shadow: 0 0 0 3px rgb(79 240 189 / 0.2);
  }
</style>
