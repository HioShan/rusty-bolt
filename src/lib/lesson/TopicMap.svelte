<script lang="ts">
  import { card, statusText, tr } from "$lib/language";
  import { course, familiar, isDone, isStarted, missing, nextLesson, prerequisites, startedLesson } from "$lib/course.svelte";
  import { progress } from "$lib/progress.svelte";

  const topics = $derived(course.lessons);
  const basics = $derived(topics.filter(item => !item.project));

  const target = $derived(startedLesson() ?? nextLesson() ?? topics.find(item => item.project && !isDone(item.id)));
</script>

{#if course.problem || progress.problem}
  <p role="alert">{statusText(course.problem || progress.problem || "")}</p>
{:else if course.ready && progress.ready}
  <section>
    <h2>{tr("Твой маршрут", "Your path")}</h2>

    {#if target}
      <a class="focus" href="/lesson/{target.id}">{isStarted(target.id) ? tr("Продолжить", "Continue") : tr("Попробовать", "Try")} · {card(target).title} →</a>
    {/if}
    {#if basics.some(item => item.season === 0 && !isDone(item.id))}
      <a class="test" href="/lessons?tab=test">{progress.view.known != null ? tr("Пройти тест заново", "Retake the test") : tr("Вступительный тест", "Placement test")} →</a>
    {/if}
  </section>
  {#each course.seasons as season}
  {@const units = season.lessons.filter(item => !item.project)}
  <section>
    <h2>{tr("Сезон", "Season")} {season.number} · {tr(season.title, season.number === 0 ? "From scratch" : "Getting started")}</h2>
    <small>{tr("Знакомо тем", "Familiar topics")} · {units.filter(item => familiar(item.id)).length} {tr("из", "of")} {units.length}</small>
    <div class="meter" aria-hidden="true">
      {#each units as item}<i class:filled={familiar(item.id)}></i>{/each}
    </div>
  </section>
  <ol>
    {#each season.lessons as item}
      {@const needs = missing(item)}
      {@const parents = prerequisites(item)}
      {@const marked = familiar(item.id)}
      <li class:marked class:current={target?.id === item.id}>
        <a href="/lesson/{item.id}">
          <span class="number">{isDone(item.id) ? "✓" : item.number}</span>
          <span>
            <small>{isDone(item.id) ? tr("Пройдено", "Completed") : isStarted(item.id) ? tr("Начато", "In progress") : marked ? tr("Знакомо по тесту", "Known from the test") : needs.length ? tr("Есть подготовка", "Review first") : tr("Можно начинать", "Ready to start")}</small>
            <strong>{card(item).title}</strong>
          </span>
          <span aria-hidden="true">→</span>
        </a>
        {#if parents.length}
          {#if item.season === 1 && item.number === 1}
            <div class="deps"><span>{tr("Опирается на основы сезона 0", "Builds on the basics from Season 0")}</span></div>
          {:else}
          <div class="deps">
            {needs.length ? tr("Сначала пригодится", "Helpful first") : tr("Опирается на", "Builds on")}
            {#each needs.length ? needs : parents as parent}
              <a href="/lesson/{parent.id}">{parent.number} · {card(parent).title}</a>
            {/each}
          </div>
          {/if}
        {/if}
      </li>
    {/each}
  </ol>
  {/each}
{:else}
  <p>{tr("Собираю карту…", "Loading the map…")}</p>
{/if}

<style>
  section, li { border: 1px solid var(--line); border-radius: 1rem; padding: 1rem; }
  section { display: grid; gap: .85rem; background: var(--panel); }
  h2 { font-size: 1.12rem; margin: 0; }
  a { color: inherit; text-underline-offset: .2rem; }
  .focus, .test { font-weight: 750; }
  .test { font-size: .9rem; color: var(--accent); }
  .meter, .deps { display: flex; gap: .35rem; }
  i { flex: 1; background: var(--line); height: .45rem; border-radius: 1rem; }
  i.filled, .marked .number { background: var(--accent); color: var(--on-accent); }
  ol { list-style: none; padding: 0; margin: 0; display: grid; gap: .75rem; }
  li { padding: .8rem; }
  .current { border-color: var(--accent); }
  li > a { display: grid; grid-template-columns: auto 1fr auto; align-items: center; gap: .75rem; text-decoration: none; }
  .number { display: grid; place-items: center; border-radius: 50%; width: 2rem; height: 2rem; background: var(--panel); font-weight: 800; }
  .current .number { box-shadow: 0 0 0 2px var(--accent); }
  small, .deps { color: var(--muted); font-size: .8rem; }
  strong { display: block; }
  .deps { align-items: baseline; flex-wrap: wrap; margin-top: .55rem; }
  .deps a { padding: .2rem .4rem; border-radius: .4rem; background: var(--panel); color: var(--text); }
</style>
