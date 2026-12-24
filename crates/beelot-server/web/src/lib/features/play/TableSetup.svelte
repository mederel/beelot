<script lang="ts">
  // Step two of a new game (US-268): the chosen variant in any mode, with only what applies to it. It also answers the three
  // older setup addresses. Nothing is remembered before the table exists.
  import HelpSheet from "$lib/features/learn/HelpSheet.svelte";
  import { onMount, tick } from "svelte";
  import { ArrowRight, CircleHelp } from "@lucide/svelte";
  import { api, forgetTableSession, getPrivateSession, setPrivateSession } from "$lib/api/client";
  import Avatar from "$lib/avatars/Avatar.svelte";
  import { createDealController, type DealState } from "$lib/features/play/deal-controller";
  import { takeFocus } from "$lib/features/play/focus-handoff";
  import { formatNumber, t } from "$lib/i18n/i18n.svelte";
  import { BOT_LEVELS } from "$lib/models/bot-levels";
  import type { SetupMode } from "$lib/models/routes";
  import { seatCountOf } from "$lib/models/seat-count";
  import { CLASSIC_RULES, defaultTarget, isMoroccanRules, loadSetup, MOROCCAN_RULES, setupBlocks, setupPath, submitLabel, targetsOf, type Setup } from "$lib/models/setup-form";
  import { loadSetupForVariant } from "$lib/models/setup-memory";
  import { catalogOf, VARIANT_CATALOG } from "$lib/models/variant-catalog";
  import { account, defaultPlayerName } from "$lib/stores/account.svelte";
  import { navigate, route, router } from "$lib/stores/router.svelte";
  import { openHelp } from "$lib/stores/sheets.svelte";
  import { local } from "$lib/storage";
  import { slide } from "$lib/ui/motion";
  import Button from "$lib/ui/Button.svelte";
  import Segmented from "$lib/ui/Segmented.svelte";
  import SeatQuestion from "$lib/features/tables/SeatQuestion.svelte";

  const opened = route();
  const firstMode: SetupMode = opened.params.mode ?? "solo";
  const slug = VARIANT_CATALOG.find((entry) => entry.slug === opened.params.variant);

  let mode = $state<SetupMode>(firstMode);
  let setup = $state<Setup>(loadSetupForVariant(local, firstMode, slug?.variant ?? loadSetup(local, firstMode).variant));
  let seats = $state(["", "", "", ""]);
  let owner = $state(defaultPlayerName());
  let heading = $state<HTMLElement | null>(null);
  let rules = $state<HTMLElement | null>(null);

  const entry = $derived(catalogOf(setup.variant));
  const blocks = $derived(setupBlocks(mode, setup.variant));
  const targets = $derived(targetsOf(setup.variant, setup.multipliers));

  let dealing = $state<DealState>({ status: "idle", message: "", canRetry: false, notRemembered: false });
  const controller = createDealController({ createTable: api.createTable, storage: local, navigate, setPrivateSession, onchange: (state) => (dealing = state) });

  // The account's name fills an untouched name field once it is known (US-072).
  $effect(() => {
    if (account.name && (owner === "" || owner === t("Player"))) owner = account.name;
  });

  // Only a step the player took moves the focus here.
  onMount(() => {
    if (takeFocus()) void tick().then(() => heading?.focus());
    return () => controller.dispose();
  });

  function changeMode(next: SetupMode) {
    const path = opened.view === "table-setup" ? `/games/${entry.slug}?mode=${next}` : setupPath(next);
    history.replaceState(history.state, "", path);
    router.path = path;
  }

  // Schieber's targets follow the multipliers (US-220): a target at the default, or one no longer offered, follows them.
  function changeMultipliers(on: boolean) {
    if (setup.target === defaultTarget(setup.variant, setup.multipliers) || !targetsOf(setup.variant, on).includes(setup.target)) {
      setup.target = defaultTarget(setup.variant, on);
    }
    setup.multipliers = on;
  }

  // A seat still held at a private table is given up only when the player says so (US-273).
  let asking = $state(false);
  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (mode === "crew" && getPrivateSession()) asking = true;
    else void deal();
  }

  async function deal() {
    asking = false;
    const previous = getPrivateSession();
    if (mode === "crew" && previous) {
      await api.act(previous.tableId, { type: "leave" }).catch(() => {});
      forgetTableSession(previous.tableId);
      setPrivateSession(null);
    }
    void controller.deal($state.snapshot(setup), mode, { seats: [...seats], playerName: owner });
  }

  const seatLabels = $derived(
    seatCountOf(setup.variant, setup.players) === 2
      ? ["First player", "Second player"]
      : seatCountOf(setup.variant, setup.players) === 3
        ? ["First player", "Second player", "Third player"]
        : ["North", "East", "South", "West"]
  );
  const onOff = $derived([
    { value: "on", label: t("On") },
    { value: "off", label: t("Off") }
  ]);
  const klaverjasRuleChoices = $derived([
    { value: "AMSTERDAMS", label: t("Amsterdams") },
    { value: "ROTTERDAMS", label: t("Rotterdams") }
  ]);
  const pilottaRuleChoices = $derived([
    { value: "PILOTTA", label: t("Cyprus") },
    { value: "VIDA", label: t("Vida (Greece)") }
  ]);
  const classicRuleChoices = $derived([
    { value: "CLASSIC", label: t("Classic") },
    { value: "MOROCCAN", label: t("Moroccan") }
  ]);
  const classicRulesChoice = $derived(isMoroccanRules(setup.classicRules) ? "MOROCCAN" : "CLASSIC");
  const onOffText = (on: boolean) => (on ? t("On") : t("Off"));
  // What the collapsed rules hold, so that nothing is hidden.
  const summary = $derived(
    [
      blocks.announcements && `${t("Announcements")}: ${onOffText(setup.announcements)}`,
      blocks.allTrumps && `${t("Tout-atout and sans-atout")}: ${onOffText(setup.allTrumps)}`,
      blocks.klaverjasRules && klaverjasRuleChoices.find((choice) => choice.value === setup.klaverjasRules)?.label,
      blocks.schieberRules && `${t("Multipliers")}: ${onOffText(setup.multipliers)}`,
      blocks.pilottaRules && pilottaRuleChoices.find((choice) => choice.value === setup.pilottaRules)?.label,
      blocks.classicRules && classicRuleChoices.find((choice) => choice.value === classicRulesChoice)?.label
    ]
      .filter(Boolean)
      .join(" · ")
  );
  const modeNames = { solo: "Solo", pass: "Pass and play", crew: "Crew" } as const;
</script>

<form class="page setup" onsubmit={submit}>
  <header>
    <p class="eyebrow">{t("New game")}</p>
    <h1 class="page-title" tabindex="-1" bind:this={heading}>{t("Set up your table")}</h1>
  </header>

  <div class="chosen glass" data-testid="chosen">
    <div>
      <strong>{t(entry.name)}</strong>
      <small>{t(modeNames[mode])}</small>
    </div>
    <a class="link" href="/games">{t("Change")}</a>
  </div>

  <Segmented
    name="setup-mode"
    label={t("Mode")}
    bind:value={mode}
    onchange={changeMode}
    options={[
      { value: "solo", label: t("Solo") },
      { value: "pass", label: t("Pass and play") },
      { value: "crew", label: t("Crew") }
    ]}
  />

    {#if blocks.players}
      <div transition:slide={{ duration: 220 }}>
        <Segmented name="setup-players" label={t("Number of players")} size="sm" bind:value={setup.players} options={[{ value: 3, label: t("{0} players", 3) }, { value: 4, label: t("{0} players", 4) }]} />
      </div>
    {/if}

    {#if blocks.seats}
      <fieldset class="seats" transition:slide={{ duration: 220 }}>
        <legend class="label">{t("Players")}</legend>
        <div class="seat-grid">
          {#each seatLabels as seat, index (seat)}
            <label class="seat">
              <span>{t(seat)}</span>
              <input class="field" autocomplete="off" maxlength="30" placeholder={t("Bot")} bind:value={seats[index]} name={seat.toLowerCase()} />
            </label>
          {/each}
        </div>
      </fieldset>
    {/if}

    {#if blocks.owner}
      <label class="owner" transition:slide={{ duration: 220 }}>
        <span class="label">{t("Your name")}</span>
        <input class="field" autocomplete="name" maxlength="30" required bind:value={owner} name="playerName" />
      </label>
    {/if}

    {#if blocks.bots}
      <div class="bots" role="radiogroup" aria-label={t("Bots")} transition:slide={{ duration: 220 }}>
        <span class="label">{t("Bots")}</span>
        <div class="bot-choices">
          {#each BOT_LEVELS as level (level.value)}
            <label class={["bot", { checked: (setup.difficulty === level.value) }]} >
              <input type="radio" name="setup-difficulty" value={level.value} checked={setup.difficulty === level.value} onchange={() => (setup.difficulty = level.value as Setup["difficulty"])} />
              <span class="faces">{#each level.faces as face (face)}<Avatar name={face} size="2rem" expression={setup.difficulty === level.value ? "pleased" : "neutral"} />{/each}</span>
              <strong>{t(level.title)}</strong>
              <small>{t(level.text)}</small>
            </label>
          {/each}
        </div>
      </div>
    {/if}

    {#if blocks.target}
      <Segmented name="setup-target" label={t("Match target")} size="sm" bind:value={setup.target} options={targets.map((value) => ({ value, label: formatNumber(value) }))} />
    {:else if blocks.rules && setup.variant === "DIFFERENZLER"}
      <p class="no-target">{t("A match is 12 deals: the lowest total of penalty points wins.")}</p>
    {:else if blocks.rules && setup.variant === "COIFFEUR"}
      <p class="no-target">{t("A match is twenty deals: each team plays every contract of its slate once.")}</p>
    {/if}

    {#if summary}
      <details class="more">
        <summary>{t("More rules")} <small>{summary}</small></summary>
        <div class="more-body">
          {#if blocks.announcements}
          <div>
            <Segmented name="setup-announcements" label={t("Announcements")} size="sm" value={setup.announcements ? "on" : "off"} onchange={(value) => (setup.announcements = value === "on")} options={onOff} />
            <p class="note">{t("Announcements are bonus combinations in your hand, such as tierce, cinquante, cent and carré, that score extra points when declared.")}</p>
          </div>
          {/if}
          {#if blocks.allTrumps}
            <Segmented name="setup-all-trumps" label={t("Tout-atout and sans-atout")} size="sm" value={setup.allTrumps ? "on" : "off"} onchange={(value) => (setup.allTrumps = value === "on")} options={onOff} />
          {/if}
          {#if blocks.klaverjasRules}
          <div>
            <Segmented name="setup-klaverjas-rules" label={t("Klaverjas rules")} size="sm" bind:value={setup.klaverjasRules} options={klaverjasRuleChoices} />
            <p class="note">{t("In Rotterdam, a player who cannot follow must trump, and overtrump, even when their partner is winning the trick.")}</p>
          </div>
          {/if}
          {#if blocks.schieberRules}
          <div>
            <Segmented name="setup-multipliers" label={t("Multipliers")} size="sm" value={setup.multipliers ? "on" : "off"} onchange={(value) => changeMultipliers(value === "on")} options={onOff} />
            <p class="note">{t("Hearts and diamonds count double, Obenabe triple and Undenufe four times.")}</p>
          </div>
          {/if}
          {#if blocks.pilottaRules}
          <div>
            <Segmented name="setup-pilotta-rules" label={t("Pilotta rules")} size="sm" bind:value={setup.pilottaRules} options={pilottaRuleChoices} />
            <p class="note">{t("In Greece, the double (vida) climbs on: kontra vida, third and fourth vida, up to eight times the bid.")}</p>
          </div>
          {/if}
          {#if blocks.classicRules}
          <div>
            <Segmented name="setup-classic-rules" label={t("Classic rules")} size="sm" value={classicRulesChoice} onchange={(value) => (setup.classicRules = value === "MOROCCAN" ? MOROCCAN_RULES : CLASSIC_RULES)} options={classicRuleChoices} />
            <p class="note">{t("In Morocco, play runs counter-clockwise, the capot scores 252, and an upturned jack must be taken by the first player.")}</p>
          </div>
          {/if}
        </div>
      </details>
    {/if}

    <button class="what" type="button" bind:this={rules} onclick={() => openHelp({ variant: setup.variant, onClose: () => rules?.focus() })}><CircleHelp size={16} aria-hidden="true" />{t("Open the rules and card order")}</button>

  <div class="footer">
    {#if dealing.status === "failed" || dealing.status === "invalid"}
      <div class="failure">
        <p class="message" role="alert">{dealing.message || t("This browser cannot keep your seat.")}</p>
        {#if dealing.status === "failed"}
          <Button size="sm" variant="secondary" data-testid="retry-deal" disabled={!dealing.canRetry} onclick={() => controller.retry()}>{t("Retry")}</Button>
        {:else}
          <Button size="sm" variant="secondary" href="/games">{t("Choose game")}</Button>
        {/if}
      </div>
    {/if}
    <Button type="submit" size="lg" block busy={dealing.status === "dealing"} busyLabel={t("Dealing")}>{t(submitLabel(mode))} <ArrowRight size={20} strokeWidth={2.6} aria-hidden="true" /></Button>
  </div>
</form>

<SeatQuestion
  bind:open={asking}
  message={t("This gives up your seat at your current table.")}
  confirmLabel={t("Leave and create a table")}
  onconfirm={deal}
/>

<HelpSheet />

<style>
  .chosen {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    padding: 0.75rem 1rem;
    border-radius: var(--radius-xl);
  }
  .chosen div {
    display: grid;
  }
  .chosen .link {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 2.75rem;
    min-height: 2.75rem;
  }
  summary small {
    display: block;
    color: var(--color-muted);
    font-weight: 500;
  }
 /* The one action stays within reach of the thumb. */
  .footer {
    position: sticky;
    bottom: 0;
    display: grid;
    gap: 0.5rem;
    padding-block: 0.75rem max(0.75rem, env(safe-area-inset-bottom));
    background: var(--color-night-900);
  }
  .failure {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
  }
  .no-target {
    font-size: 0.85rem;
    color: var(--color-muted);
  }
  .setup {
    display: grid;
    gap: 1.1rem;
  }
  .bot-choices {
    display: grid;
    /* two columns, one when the text is large and a column would be narrower than its longest word (US-204) */
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 8rem), 1fr));
    gap: 0.6rem;
  }
  .bot {
    position: relative;
    display: grid;
    gap: 0.2rem;
    align-content: start;
    padding: 0.9rem;
    border-radius: 1.1rem;
    background: rgb(var(--tint) / 0.05);
    border: 1.5px solid rgb(var(--tint) / 0.1);
    cursor: pointer;
    transition: border-color 0.2s, background 0.2s, transform 0.4s var(--ease-spring);
  }
  .bot:active {
    transform: scale(0.97);
  }
  .bot.checked {
    background: rgb(var(--honey-rgb) / 0.12);
    border-color: var(--color-honey-400);
    box-shadow: 0 10px 30px -18px rgb(var(--amber-rgb) / 0.9);
  }
  .bot strong {
    font-family: var(--font-display);
    font-size: 1.05rem;
  }
  .bot small {
    color: var(--color-muted);
    font-size: 0.8rem;
    line-height: 1.3;
  }
  .bot input {
    position: absolute;
    inset: 0;
    opacity: 0;
    cursor: pointer;
  }
  .bot:has(input:focus-visible) {
    outline: 3px solid var(--color-honey-400);
    outline-offset: 2px;
  }
  .faces {
    display: flex;
    margin-bottom: 0.3rem;
  }
  .faces :global(svg + svg) {
    margin-inline-start: -0.5rem;
  }
  .what {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    justify-self: start;
    min-height: 2.75rem;
    margin-top: -0.75rem;
    color: var(--text-honey-soft);
    font-size: 0.85rem;
    font-weight: 600;
  }
  .seats {
    border: 0;
    padding: 0;
    margin: 0;
  }
  .seat-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.5rem;
  }
  .seat span {
    display: block;
    margin-bottom: 0.25rem;
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--color-faint);
    text-transform: uppercase;
    letter-spacing: 0.08em;
  }
  .more {
    border-radius: 1.1rem;
    background: rgb(var(--tint) / 0.04);
    border: 1px solid rgb(var(--tint) / 0.08);
  }
  .more summary {
    padding: 0.9rem 1rem;
    font-weight: 650;
    cursor: pointer;
    list-style-position: inside;
  }
  .more-body {
    display: grid;
    gap: 1rem;
    padding: 0 1rem 1rem;
  }
  .note {
    margin-top: 0.45rem;
    color: var(--color-faint);
    font-size: 0.8rem;
  }
  /* A narrow screen holds the faces of a level on two lines rather than scroll sideways (US-204). */
  /* A grid item is otherwise as wide as its longest word, and pushes the page sideways. */
  .setup > :global(*),
  .bot {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .bot .faces {
    flex-wrap: wrap;
    min-width: 0;
  }
  .setup {
    max-width: 36rem;
    padding-block-end: 0;
  }
</style>
