<script lang="ts">
  // Step one of a new game (US-268): every variant, found by name or family, filtered, starred and chosen.
  import { Check, Star } from "@lucide/svelte";
  import { askFocus } from "$lib/features/play/focus-handoff";
  import { listGames, type LibraryFilter } from "$lib/features/play/library-model";
  import { language, t } from "$lib/i18n/i18n.svelte";
  import { loadLastSuccessful, readFavorites, readRecent, toggleFavorite } from "$lib/models/setup-memory";
  import { catalogOf, type VariantEntry } from "$lib/models/variant-catalog";
  import { navigate } from "$lib/stores/router.svelte";
  import { local } from "$lib/storage";
  import Button from "$lib/ui/Button.svelte";
  import Segmented from "$lib/ui/Segmented.svelte";

  // What was searched and chosen is kept with the history entry, so that Back finds it.
  const kept = history.state?.library ?? {};
  let q = $state<string>(kept.q ?? "");
  let filter = $state<LibraryFilter>(kept.filter ?? "all");
  let players = $state<number>(kept.players ?? 0);
  let selected = $state<string>(kept.selected ?? catalogOf(loadLastSuccessful(local, language()).setup.variant).slug);
  let favorites = $state(readFavorites(local));
  const recent = readRecent(local).map((game) => game.variant);

  const games = $derived(listGames({ q, filter, players }, recent, favorites, t));
  const chosen = $derived(games.some((entry) => entry.slug === selected));

  $effect(() => {
    history.replaceState({ ...history.state, library: { q, filter, players, selected } }, "");
  });

  function star(entry: VariantEntry) {
    favorites = toggleFavorite(local, entry.variant).favorites;
  }

  function next(event: SubmitEvent) {
    event.preventDefault();
    if (!chosen) return;
    askFocus();
    navigate(`/games/${selected}`);
  }
</script>

<form class="page library" onsubmit={next}>
  <h1 class="page-title">{t("Choose game")}</h1>
  <label>
    <span class="label">{t("Search games")}</span>
    <input class="field" type="search" autocomplete="off" bind:value={q} />
  </label>
  <Segmented name="filter" label={t("Show")} size="sm" bind:value={filter} options={[{ value: "all", label: t("All {0}", 11) }, { value: "recent", label: t("Recent") }, { value: "favorites", label: t("Favorites") }]} />
  <Segmented name="players" label={t("Number of players")} size="sm" bind:value={players} options={[{ value: 0, label: t("Any") }, ...[2, 3, 4].map((n) => ({ value: n, label: String(n) }))]} />

  {#if games.length}
    <ul class="games" aria-label={t("Game variant")}>
      {#each games as entry (entry.slug)}
        <li class={["tile", { checked: (selected === entry.slug) }]}  data-variant={entry.slug}>
          <label>
            <input class="visually-hidden" type="radio" name="game" value={entry.slug} bind:group={selected} />
            <span class="back {entry.slug}" aria-hidden="true">
              {#if selected === entry.slug}<span class="badge"><Check size={16} /></span>{/if}
            </span>
            <strong>{t(entry.name)}</strong>
            <span class="facts">{t(entry.region)} · {t("{0} cards", entry.cards)}</span>
            <span class="dots" aria-hidden="true">{#each { length: entry.players[entry.players.length - 1] } as _, index (index)}<i></i>{/each}</span>
            <span class="visually-hidden">{entry.players.map((n) => t("{0} players", n)).join(", ")}. {t(entry.summary)}</span>
          </label>
          <button type="button" class="star" aria-pressed={favorites.includes(entry.variant)} aria-label={favorites.includes(entry.variant) ? t("Remove {0} from favorites", t(entry.name)) : t("Add {0} to favorites", t(entry.name))} onclick={() => star(entry)}>
            <Star size={20} aria-hidden="true" fill={favorites.includes(entry.variant) ? "currentColor" : "none"} />
          </button>
        </li>
      {/each}
    </ul>
  {:else}
    <p data-testid="nothing" role="status">{t("No game matches your search.")}</p>
  {/if}

  <div class="footer">
    <Button type="submit" size="lg" block disabled={!chosen}>{t("Continue")}</Button>
  </div>
</form>

<style>
  .library {
    display: grid;
    gap: 1rem;
    align-content: start;
  }
  .games {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 9rem), 1fr));
    gap: 0.6rem;
    list-style: none;
    padding: 0;
  }
  .tile {
    position: relative;
    display: grid;
    min-width: 0;
    border-radius: var(--radius-xl);
    background: rgb(var(--tint) / 0.05);
    border: 2px solid transparent;
  }
  .tile.checked {
    border-color: var(--primary-mid);
  }
  .tile:has(input:focus-visible) {
    outline: 3px solid var(--focus-ring);
    outline-offset: 3px;
  }
  .tile label {
    display: grid;
    gap: 0.3rem;
    align-content: start;
    padding: 0.75rem;
    cursor: pointer;
    overflow-wrap: anywhere;
  }
  .facts {
    font-size: 0.8rem;
    color: var(--color-muted);
  }
  .dots {
    display: flex;
    gap: 0.2rem;
  }
  .dots i {
    width: 0.4rem;
    height: 0.4rem;
    border-radius: 50%;
    background: currentColor;
  }
  .star {
    position: absolute;
    top: 0.25rem;
    inset-inline-end: 0.25rem;
    display: grid;
    place-items: center;
    width: 2.75rem;
    height: 2.75rem;
    color: var(--text-honey);
  }
  .back {
    position: relative;
    width: 3rem;
    height: 4.2rem;
    border-radius: 0.4rem;
    border: 2px solid #fffaf0;
    background: var(--a);
  }
  .badge {
    position: absolute;
    inset: auto -0.5rem -0.5rem auto;
    display: grid;
    place-items: center;
    width: 1.5rem;
    height: 1.5rem;
    border-radius: 50%;
    color: var(--color-on-honey);
    background: var(--primary-mid);
  }
  .classic { --a: repeating-linear-gradient(45deg, #0e4f41 0 4px, #136b57 4px 8px); }
  .contree { --a: radial-gradient(#f8bd45 1.5px, transparent 2px) 0 0 / 10px 10px #7a2638; }
  .bela { --a: repeating-conic-gradient(#c8102e 0 25%, #fff 0 50%) 0 0 / 14px 14px; }
  .bulgarian { --a: linear-gradient(#fff 33%, #00966e 33% 66%, #d62612 66%); }
  .klaberjass { --a: repeating-conic-gradient(#17231f 0 25%, #2b3a35 0 50%) 0 0 / 12px 12px; }
  .klaverjas { --a: repeating-linear-gradient(#e8720c 0 8px, #fff 8px 12px, #21468b 12px 20px); }
  .bazar-blot { --a: repeating-linear-gradient(45deg, #f2a800 0 5px, #c1272d 5px 10px); }
  .pilotta { --a: repeating-radial-gradient(circle at 50% 100%, #1f5fa8 0 5px, #fff 5px 8px); }
  .schieber { --a: linear-gradient(#fff 0 0) center / 60% 12% no-repeat, linear-gradient(#fff 0 0) center / 16% 44% no-repeat, #c8102e; }
  .coiffeur { --a: linear-gradient(#c8102e 0 0) center / 60% 12% no-repeat, linear-gradient(#c8102e 0 0) center / 16% 44% no-repeat, #fff; }
  .differenzler { --a: linear-gradient(#c8102e 0 0) center / 70% 70% no-repeat, #fff; }
  /* The one action stays within reach of the thumb, above the navigation. */
  .footer {
    position: sticky;
    bottom: 5rem;
    padding-block: 0.75rem;
    background: var(--color-night-900);
  }
  @media (min-width: 1024px) {
    .footer {
      bottom: 1rem;
    }
  }
</style>
