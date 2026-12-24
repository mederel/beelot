<script lang="ts">
  // The tutorial (US-257): a short course of lessons, one idea each, from what a trick is to leaving the trick to your partner.
  import { Check } from "@lucide/svelte";
  import { api } from "$lib/api/client";
  import { BID_LESSONS, LESSONS } from "$lib/models/coach";
  import { navigate } from "$lib/stores/router.svelte";
  import { local } from "$lib/storage";
  import { t } from "$lib/i18n/i18n.svelte";
  import { lessonsDone } from "$lib/models/prefs";
  import Button from "$lib/ui/Button.svelte";
  import LearnTabs from "$lib/features/learn/LearnTabs.svelte";
  import { connection } from "$lib/stores/connection.svelte";

  // Each lesson opens a table where every hand is face up and a coach says which card to play; the player's side wins the
  // round when the coach is followed. Finishing the last lesson counts the tutorial as seen (US-104), in the coach panel.
  const done = lessonsDone(local);
  const finished = LESSONS.filter((lesson) => done.includes(lesson.id)).length;
  const bidFinished = BID_LESSONS.filter((lesson) => done.includes(lesson.id)).length;
  // Three lessons per variant: Classic Belote first, then Contrée (US-244).
  const groups = [
    { name: "Classic Belote", variant: "CLASSIC" },
    { name: "Contrée", variant: "CONTREE" }
  ];
  let opening = $state(false);
  let failure = $state("");

  async function open(lesson?: string) {
    if (opening) return;
    opening = true;
    failure = "";
    try {
      const access = await api.createTutorial(lesson);
      navigate(`/play/bot/game/${access.tableId}`);
    } catch (error) {
      failure = (error as Error).message;
    } finally {
      opening = false;
    }
  }
</script>

<div class="page tutorial">
  <LearnTabs current="tutorial" />
  <header class="head">
    <p class="eyebrow">{t("Learn Belote")}</p>
    <h1 class="page-title">{t("Tutorial")}</h1>
  </header>

  <!-- The course and its progress are in the build; a lesson is a table on the server (US-275). -->
  {#if connection.offline}<p class="offline" role="status">{t("The lessons need a connection.")}</p>{/if}

  <section class="course glass" aria-labelledby="course-title">
    <h2 id="course-title">{t("Coached lessons")}</h2>
    <p class="intro">{t("Six short lessons, one idea each. Follow the coach and you win every one.")}</p>
    <p class="intro">{t("Play real hands with every card face up. The coach tells you which card to play, and why not the others.")}</p>
    <p class="count">{t("{0} of {1} lessons done", finished, LESSONS.length)}</p>
    <ol class="lessons">
      {#each LESSONS as lesson, index (lesson.id)}
        <li>
          <span class={["number", { finished: (done.includes(lesson.id)) }]}  aria-hidden="true">{#if done.includes(lesson.id)}<Check size={16} />{:else}{index + 1}{/if}</span>
          <span class="what">
            <strong>{t(lesson.title)}</strong>
            <small>{t(lesson.goal)}</small>
          </span>
          <Button size="sm" variant={done.includes(lesson.id) ? "secondary" : "primary"} disabled={opening || connection.offline} onclick={() => open(lesson.id)}>
            {t(done.includes(lesson.id) ? "Replay lesson" : "Start lesson")}<span class="visually-hidden"> — {t(lesson.title)}</span>
          </Button>
        </li>
      {/each}
    </ol>
    <div class="free">
      <span class="what">
        <strong>{t("Free game")}</strong>
        <small>{t("A whole game against three bots, with the coach beside you.")}</small>
      </span>
      <Button size="sm" variant="secondary" disabled={opening || connection.offline} onclick={() => open()}>{t("Play a free game")}</Button>
    </div>
  </section>

  <section class="course glass" aria-labelledby="bidding-title">
    <h2 id="bidding-title">{t("Bidding lessons")}</h2>
    <p class="intro">{t("Six short lessons on the auction, three in Classic Belote then three in Contrée. You make the call, then the bots play the round to show what it led to.")}</p>
    <p class="count">{t("{0} of {1} lessons done", bidFinished, BID_LESSONS.length)}</p>
    {#each groups as group (group.variant)}
      <h3 class="group">{t(group.name)}</h3>
      <ol class="lessons">
        {#each BID_LESSONS.filter((lesson) => lesson.variant === group.variant) as lesson (lesson.id)}
          <li>
            <span class={["number", { finished: (done.includes(lesson.id)) }]}  aria-hidden="true">{#if done.includes(lesson.id)}<Check size={16} />{:else}{BID_LESSONS.indexOf(lesson) + 1}{/if}</span>
            <span class="what">
              <strong>{t(lesson.title)}</strong>
              <small>{t(lesson.goal)}</small>
            </span>
            <Button size="sm" variant={done.includes(lesson.id) ? "secondary" : "primary"} disabled={opening || connection.offline} onclick={() => open(lesson.id)}>
              {t(done.includes(lesson.id) ? "Replay lesson" : "Start lesson")}<span class="visually-hidden"> — {t(lesson.title)}</span>
            </Button>
          </li>
        {/each}
      </ol>
    {/each}
    {#if failure}<p class="failure" role="alert">{failure}</p>{/if}
  </section>
</div>

<style>
  .course {
    display: grid;
    gap: 0.75rem;
    padding: 1.25rem 1rem;
    border-radius: 1.6rem;
  }
  .group {
    font-size: 1rem;
    font-weight: 700;
    color: var(--text-honey);
  }
  .course h2 {
    font-size: 1.3rem;
    font-weight: 750;
  }
  .intro {
    color: rgb(var(--tint) / 0.85);
  }
  .lessons {
    display: grid;
    gap: 0.5rem;
    list-style: none;
    padding: 0;
  }
  .lessons li,
  .free {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: 0.65rem;
  }
  .free {
    grid-template-columns: 1fr auto;
  }
  .number {
    display: grid;
    place-items: center;
    width: 1.9rem;
    height: 1.9rem;
    border-radius: 50%;
    background: rgb(var(--tint) / 0.1);
    font-weight: 700;
    font-size: 0.85rem;
  }
  .number.finished {
    background: var(--color-honey-500);
    color: #1b1203;
  }
  .what {
    display: grid;
    gap: 0.1rem;
    min-width: 0;
  }
  .what small {
    color: var(--color-faint);
    font-size: 0.8rem;
  }
  .failure {
    color: var(--text-honey);
    font-weight: 600;
  }
  .offline {
    color: var(--text-honey);
    font-weight: 600;
  }
  .tutorial {
    display: grid;
    gap: 1rem;
    max-width: 40rem;
  }
  .count {
    color: var(--color-faint);
    font-size: 0.85rem;
    font-weight: 600;
  }
</style>
