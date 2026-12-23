<script lang="ts">
  import { tr, card, statusText } from "$lib/language";
  // Список сезонов и уроков. Стоит в боковой панели на компьютере
  // и на экране «Уроки» на телефоне.
  //
  // Перед каждым уроком точка: закрашена — пройден, закрашена наполовину —
  // начат и брошен посередине, кольцо — следующий по порядку, серая — впереди.
  // Открыть можно любой урок: порядок — это подсказка, а не запрет.
  import { page } from "$app/state";
  import { course, lessonState } from "$lib/course.svelte";

  // compact — узкий вид для боковой панели: строки ниже, без пометки «пройден».
  let { compact = false }: { compact?: boolean } = $props();
</script>

{#if course.problem}
  <p class="problem">{tr("Не получилось загрузить уроки", "Couldn’t load lessons")} · {statusText(course.problem)}</p>
{/if}

<div class="seasons" class:compact>
  {#each course.seasons as season (season.number)}
    <section>
      <h2>{tr("Сезон", "Season")} {season.number} · {tr(season.title, season.number === 0 ? "From scratch" : "Getting started")}</h2>
      <ul>
        {#each season.lessons as lesson (lesson.id)}
          {@const state = lessonState(lesson.id)}
          {@const open = page.params.id === lesson.id}
          <li>
            <a class="lesson {state}" class:open href="/lesson/{lesson.id}" aria-current={open ? "page" : undefined}>
              <i class="dot"></i>
              <span class="title">{card(lesson).title}</span>
              {#if state === "done"}<small>{tr("пройден", "done")}</small>{:else if state === "started"}<small>{tr("начат", "started")}</small>{:else if state === "known"}<small>{tr("знаю", "known")}</small>{/if}
            </a>
          </li>
        {/each}
      </ul>
    </section>
  {/each}
</div>

<style>
  .seasons {
    display: flex;
    flex-direction: column;
    gap: 1.125rem;
  }

  h2 {
    margin: 0 0 0.25rem;
    font-size: 0.75rem;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .lesson {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    box-sizing: border-box;
    min-height: 3rem;
    padding: 0.375rem 0.625rem;
    border-radius: 0.6875rem;
    color: var(--text);
    font-weight: 600;
    text-decoration: none;
  }

  .title {
    flex: 1;
    min-width: 0;
  }

  small {
    font-size: 0.75rem;
    font-weight: 500;
    color: var(--muted);
  }

  .dot {
    flex: none;
    width: 0.6875rem;
    height: 0.6875rem;
    box-sizing: border-box;
    border-radius: 50%;
    border: 2px solid var(--line);
  }

  .lesson.known .dot { border: 2px solid var(--accent); background: var(--accent-soft); }

  .lesson.done .dot {
    border-color: var(--accent);
    background-color: var(--accent);
  }

  /* Начатый урок: точка закрашена наполовину. */
  .lesson.started .dot {
    border-color: var(--accent);
    background: linear-gradient(to right, var(--accent) 50%, transparent 50%);
  }

  .lesson.now .dot {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }

  .lesson.next {
    color: var(--muted);
  }

  /* Урок, который открыт прямо сейчас. */
  .lesson.open {
    background-color: var(--accent-soft);
    color: var(--text);
  }

  @media (hover: hover) {
    .lesson:hover {
      background-color: var(--panel);
      color: var(--text);
    }
    .compact .lesson:hover {
      background-color: var(--bg);
    }
    .lesson.open:hover {
      background-color: var(--accent-soft);
    }
  }

  /* В боковой панели список мельче и плотнее. */
  .compact h2 {
    padding-left: 0.5rem;
  }

  .compact .lesson {
    min-height: 2.25rem;
    padding: 0.25rem 0.5rem;
    font-size: 0.9375rem;
  }

  .compact small {
    display: none;
  }

  .problem {
    margin: 0;
    color: var(--muted);
    font-size: 0.875rem;
  }
</style>
