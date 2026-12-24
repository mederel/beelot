<script lang="ts">
  // The finished matches as cards that fit a phone (US-276): result, variant, difficulty, score and date. Each opens its score
  // sheet, asked for when it is first opened.
  import { apiJson, type ApiError } from "$lib/api/client";
  import { formatNumber, language, playerName, suitName, t } from "$lib/i18n/i18n.svelte";
  import { individualRecent } from "$lib/models/differenzler";
  import Button from "$lib/ui/Button.svelte";
  import Sheet from "$lib/ui/Sheet.svelte";
  import RoundReplay from "$lib/features/replay/RoundReplay.svelte";
  import { labelKey } from "./labels";

  let { matches }: { matches: any[] } = $props();

  type Scores = { state: "loading" } | { state: "failed"; offline: boolean } | { state: "ready"; rounds: any[] };
  let open = $state<Record<string, boolean>>({});
  let sheets = $state<Record<string, Scores>>({});

  // The round being replayed, over the page.
  let replaying = $state<{ matchId: string; round: number } | null>(null);
  let replayOpen = $state(false);
  function replay(matchId: string, round: number) {
    replaying = { matchId, round };
    replayOpen = true;
  }

  const dateFormat = $derived(new Intl.DateTimeFormat(language(), { dateStyle: "medium", timeStyle: "short" }));
  const label = (code: string) => t(labelKey(code));

  async function load(id: string) {
    sheets[id] = { state: "loading" };
    try {
      sheets[id] = { state: "ready", rounds: (await apiJson(`/api/matches/${id}`)).rounds };
    } catch (error) {
      sheets[id] = { state: "failed", offline: (error as ApiError).network === true };
    }
  }

  function toggle(id: string) {
    open[id] = !open[id];
    if (open[id] && sheets[id]?.state !== "ready") load(id);
  }
</script>

<ul class="matches">
  {#each matches as match, index (match.id ?? index)}
    {const alone = $derived(individualRecent(match))}
    <li class="match">
      <div class="top">
        <span class={["result", { won: (match.won) }]} >{alone && !match.won ? t("Place {0}", alone.place) : t(match.won ? "Won" : "Lost")}</span>
        <strong>{label(match.variant)}</strong>
        <span class="score tabular">{alone ? formatNumber(alone.total) : `${formatNumber(match.teamScore)} – ${formatNumber(match.opponentScore)}`}</span>
      </div>
      <p class="facts">
        {dateFormat.format(new Date(match.endedAt))} · {match.mode === "SOLO" && match.difficulty ? t("{0} ({1})", label(match.mode), label(match.difficulty)) : label(match.mode)}
      </p>
      <p class="facts">
        {#if alone}
          {alone.others.map((player) => `${playerName(player.name)} (${formatNumber(player.score)})`).join(", ")}
        {:else}
          {t("Partner")}: {match.partner ? playerName(match.partner) : "—"} · {t("Opponents")}: {match.opponents.map(playerName).join(", ")}
        {/if}
      </p>
      {#if match.id}
        <Button variant="link" size="sm" aria-expanded={open[match.id] ?? false} onclick={() => toggle(match.id)}>{t("Score sheet")}</Button>
        {#if open[match.id]}
          {const sheet = $derived(sheets[match.id])}
          {#if !sheet || sheet.state === "loading"}
            <p class="facts" role="status">{t("Loading the score sheet.")}</p>
          {:else if sheet.state === "failed"}
            <p class="facts" role="alert">{sheet.offline ? t("You are offline. Your matches and statistics need a connection.") : t("Something went wrong. Please try again.")}</p>
            <Button variant="secondary" size="sm" onclick={() => load(match.id)}>{t("Retry")}</Button>
          {:else}
            <ol class="rounds">
              {#each sheet.rounds as round, number (number)}
                <li>
                  <span>{t("Round {0}", formatNumber(number + 1))} · {suitName(round.trump)}{#if round.contractValue != null}{" "}{formatNumber(round.contractValue)}{/if}{#if round.coinched}{" · "}{t("Coinche")}{/if}</span>
                  {#if round.seats}
                    <span class="facts">{round.seats.map((seat: any) => t("{0}: {1} announced, {2} taken", playerName(seat.name), formatNumber(seat.prediction), formatNumber(seat.points))).join(" · ")}</span>
                  {:else}
                    <span class="facts">{t("Taken by: {0}", t(round.taker === "us" ? "Us" : "Them"))} · {t(round.made ? "Contract made" : "Contract failed")}</span>
                    <span class="tabular">{t("Us")} {formatNumber(round.us)} – {formatNumber(round.them)} {t("Them")}</span>
                  {/if}
                  {#if round.replay}
                    <Button variant="link" size="sm" onclick={() => replay(match.id, number)}>{t("Replay")}<span class="visually-hidden"> — {t("Round {0}", formatNumber(number + 1))}</span></Button>
                  {/if}
                </li>
              {/each}
            </ol>
          {/if}
        {/if}
      {/if}
    </li>
  {/each}
</ul>

<Sheet bind:open={replayOpen} labelledby="replay-title" wide>
  {#if replaying}
    <h2 id="replay-title">{t("Round {0}", formatNumber(replaying.round + 1))}</h2>
    {#if replayOpen}
      {#key `${replaying.matchId}/${replaying.round}`}<RoundReplay matchId={replaying.matchId} round={replaying.round} />{/key}
    {/if}
  {/if}
</Sheet>

<style>
  .matches,
  .rounds {
    display: grid;
    gap: 0.5rem;
    list-style: none;
    padding: 0;
    margin: 0;
  }
  .match {
    display: grid;
    gap: 0.25rem;
    justify-items: start;
    min-width: 0;
    padding: 0.8rem;
    border-radius: 1rem;
    background: rgb(var(--tint) / 0.04);
    overflow-wrap: anywhere;
  }
  .top {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }
  .facts {
    color: var(--color-muted);
    font-size: 0.85rem;
  }
  .score {
    font-weight: 700;
  }
  .rounds {
    justify-self: stretch;
  }
  .rounds li {
    display: grid;
    padding: 0.5rem 0;
    border-bottom: 1px solid rgb(var(--tint) / 0.06);
  }
  .result {
    padding: 0.2rem 0.6rem;
    border-radius: 99px;
    font-weight: 650;
    font-size: 0.8rem;
    color: var(--text-coral);
    background: rgb(255 92 122 / 0.12);
  }
  .result.won {
    color: var(--text-mint);
    background: rgb(79 240 189 / 0.12);
  }
</style>
