<script lang="ts">
  import { recentLessons, weeklySample } from "$lib/lesson/week";
  import { tr, card, statusText } from "$lib/language";
  import { platform, updates } from "$lib/updates.svelte";
  // Главный экран: Rusty здоровается и предлагает урок — брошенный посередине
  // или следующий по порядку. Ниже — серия дней, пройденные уроки и достижения.
  import { greeting } from "$lib/mascot/calendar";
  import { settings } from "$lib/settings.svelte";
  import { course, daysText, doneCount, exercisesText, nextLesson, startedLesson } from "$lib/course.svelte";
  import RichText from "$lib/lesson/RichText.svelte";
  import { earnedCount, progress, today } from "$lib/progress.svelte";
  import Icon from "$lib/shell/Icon.svelte";
  import Screen from "$lib/shell/Screen.svelte";
  import Badge from "$lib/ui/Badge.svelte";
  import DayDots from "$lib/ui/DayDots.svelte";

  // Следующий по порядку урок. Пусто, если пройдены все.
  const due = $derived(course.lessons.filter(({ id }) => progress.view.reviews?.[id]?.remaining <= 0).length);
  const next = $derived(nextLesson());
  // Урок, брошенный посередине. Пусто, если таких нет.
  const started = $derived(startedLesson());
  // Место в брошенном уроке: на каком он экране из скольких.
  const place = $derived(started ? progress.view.places[started.id] : undefined);
  // Урок на главной карточке: брошенный важнее следующего.
  const lesson = $derived(started ?? next);

  const done = $derived(doneCount());
  const total = $derived(course.lessons.length);
  const streak = $derived(progress.view.streak);
  const ready = $derived(course.ready && progress.ready);

  const weekly = $derived(recentLessons(progress.view.lessons, today()).find(id => course.lessons.some(l => l.id === id)));
  const earned = $derived(earnedCount());
  const hello = $derived.by(() => {
    if (!ready || !settings.chatter) return "";
    if (started && place) return greeting("resume", settings.language);
    if (done === 0) return "";
    if (!next) return greeting("perfect", settings.language);
    if (streak.today) return greeting("done", settings.language);
    return greeting(streak.gap !== null && streak.gap >= 7 ? "back" : "start", settings.language);
  });

  // Три последних полученных достижения — для ряда значков. Если полученных
  // меньше трёх, ряд дополняют ближайшие не полученные.
  const showcase = $derived.by(() => {
    const all = progress.view.achievements;
    const got = all.filter((item) => item.day !== null).sort((a, b) => (a.day! < b.day! ? 1 : -1));
    const ahead = all.filter((item) => item.day === null);
    return [...got, ...ahead].slice(0, 3);
  });
</script>

<svelte:head>
  <title>Rusty Bolt</title>
</svelte:head>

<Screen>
  {#snippet speech()}
    {#if course.problem}
      <p class="ask">{tr("Что-то сломалось", "Something went wrong")}</p>
      <p>{tr("Не получилось загрузить уроки", "Couldn’t load lessons")} · {statusText(course.problem)}</p>
    {:else if !ready}
      <p class="ask">{tr("Привет!", "Hi!")}</p>
    {:else if started && place}
      <p class="ask">{hello || tr("Продолжим?", "Ready to continue?")}</p>
      <p>{card(started).title} · {tr("шаг", "step")} {place.index + 1} {tr("из", "of")} {place.screens}.</p>
    {:else if !next && done < total}
      <p class="ask">{tr("Основы уже знакомы!", "You know the basics!")}</p>
      <p>{tr("Доступные темы разобраны. Для практики можно вернуться к мини-проекту или открыть лабораторию.", "You’ve covered the available topics. Revisit the mini project or practice in the lab.")}</p>
    {:else if streak.gap === null && done === 0}
      <!-- Занятий ещё не было. -->
      <p class="ask">{tr("Привет! Я Rusty", "Hi! I’m Rusty")}</p>
      {#if next}<p>{tr("Предлагаю начать с урока", "Let’s start with")} «{card(next).title}».</p>{/if}
    {:else if next === null}
      <p class="ask">{hello || tr("Все уроки пройдены!", "You finished every lesson!")}</p>
      <p>{tr("Новые появятся в следующих версиях. А пока любой урок можно пройти ещё раз.", "More lessons are coming. You can revisit any lesson now.")}</p>
    {:else if streak.today}
      <p class="ask">{hello || tr("На сегодня есть!", "You did it today!")}</p>
      <p>{tr("Сегодняшнее занятие засчитано. Дальше", "Today’s lesson counts. Up next")} · {card(next).title}</p>
    {:else if streak.gap === 1}
      <p class="ask">{hello || tr("С возвращением!", "Welcome back!")}</p>
      <p>
        {#if streak.current > 1}{daysText(streak.current)} {tr("подряд", "in a row")}.{/if}
        {tr("Сегодня", "Today")} · {card(next).title}
      </p>
    {:else if streak.gap !== null && streak.gap >= 7}
      <p class="ask">{hello || tr("Давно не виделись", "Long time no see!")}</p>
      <p>{tr("Я совсем заржавел, пока тебя не было. Ничего страшного: один урок — и ржавчина сойдёт.", "I’ve gotten a little rusty. One lesson will shine me right up.")}</p>
    {:else}
      <p class="ask">{hello || tr("С возвращением!", "Welcome back!")}</p>
      <p>{tr("Я немного заржавел, пока тебя не было. Один урок — и снова заблещу.", "One lesson and I’ll be shiny again.")}</p>
    {/if}
  {/snippet}

  {#if ready && !done && !started && progress.view.known == null}
    <a class="card link" href="/lessons?tab=test">
      <h2>{tr("Уже знаком с Rust? →", "Know some Rust already? →")}</h2>
      <p class="small">{tr("Вступительный тест подберёт первый урок. Можно сразу начать учиться.", "Take a placement test or start learning right away.")}</p>
    </a>
  {/if}
  {#if lesson}
    <section class="card">
      <p class="eyebrow">{tr("Сезон", "Season")} {lesson.season} · {tr("урок", "lesson")} {lesson.number}</p>
      <h2 class="big">{card(lesson).title}</h2>
      <!-- В главной мысли урока бывает код в обратных кавычках: его оформляет RichText. -->
      <p class="about"><RichText text={card(lesson).idea} inline /></p>
      <p class="small">
        {#if started && place}{tr("Пройдено шагов", "Steps completed")} · {place.index} {tr("из", "of")} {place.screens}{:else}{exercisesText(lesson.exercises)}{/if}
      </p>
      <a class="main-button" href="/lesson/{lesson.id}">
        {started ? tr("Продолжить урок", "Resume lesson") : done === 0 ? tr("Начать урок", "Start lesson") : tr("Следующий урок", "Next lesson")}
        <Icon name="arrow" />
      </a>
    </section>
  {/if}

  {#if ready && total > 0}
    <a class="card link" href="/lessons?tab=map">
      <h2>{tr("Карта тем →", "Topic map →")}</h2>
      <p class="small">{tr("Что уже знакомо, что изучить дальше и вступительный тест", "Explore your progress, next steps and placement test")}</p>
    </a>
    <!-- Серия дней. Вся карточка — ссылка на экран «Успехи». -->
    <a class="card link streak" href="/achievements" aria-label={tr("Серия дней", "Streak") + " · " + daysText(streak.current)}>
      <div class="streak-count">
        <p class="count">{streak.current}</p>
        <div>
          <h2>{daysText(streak.current).replace(/^\d+ /, "")} {tr("подряд", "in a row")}</h2>
          <p class="small">
            {#if streak.today}
              {tr("Сегодня занятие было", "You practiced today")}
            {:else if streak.current > 0}
              {tr("Сегодня занятия ещё не было", "No lesson yet today")}
            {:else if progress.view.days.length > 0}
              {tr("Новая серия начнётся с сегодняшнего урока", "Start a new streak today")}
            {:else}
              {tr("Серия начнётся с первого урока", "Finish your first lesson to start a streak")}
            {/if}
          </p>
        </div>
      </div>
      <DayDots days={progress.view.days} />
    </a>

    <div class="pair">
      <a class="card link" href="/lessons">
        <h2>{tr("Уроки", "Lessons")}</h2>
        <p class="count">{done} <small>{tr("из", "of")} {total}</small></p>
        <div class="track" role="progressbar" aria-label={tr("Пройдено уроков", "Completed lessons")} aria-valuemin={0} aria-valuemax={total} aria-valuenow={done}>
          <div class="fill" style="transform: scaleX({done / total})"></div>
        </div>
      </a>

      <a class="card link" href="/achievements">
        <h2>{tr("Достижения", "Achievements")}</h2>
        <p class="count">{earned} <small>{tr("из", "of")} {progress.view.achievements.length}</small></p>
        <div class="badges" aria-hidden="true">
          {#each showcase as item (item.id)}
            <Badge id={item.id} earned={item.day !== null} size="2rem" />
          {/each}
        </div>
      </a>
    </div>
  {/if}

  {#if updates.release?.available && !updates.error}
    <a class="card link" href="/settings?tab=updates">{tr("Доступна версия", "Update available")} {updates.release.version} →</a>
  {/if}
  {#if ready && weekly}
    <a class="card link" href={platform === "android" ? "/lessons?tab=review" : "/lessons?tab=lab&sample=" + weeklySample(weekly)}>
      <h2>{tr("Практика недели →", "Weekly practice →")}</h2>
      <p class="small">{platform === "android"
        ? tr("Задания посложнее за последние семь дней. На компьютере тебя ждёт лаборатория.", "Tackle harder exercises from the last seven days. Try the lab on your computer, too.")
        : tr("Открой задание по недавнему уроку и проверь решение компилятором Rust.", "Try a recent lesson’s coding challenge and check your solution with the Rust compiler.")}</p>
    </a>
  {/if}
  <a class="card link" href="/lessons?tab=review">
    <h2>{tr("Тренировка →", "Practice →")}</h2>
    <p class="small">{due ? tr("Пора повторить уроков · ", "Lessons due · ") + due : tr("Три коротких задания или работа над ошибками", "Three quick tasks or a review of your mistakes")}</p>
  </a>
  <a class="card link" href="/lessons?tab=lab">
    <h2>{tr("Лаборатория Rust →", "Rust lab →")}</h2>
    <p class="small">{tr("Измени пример из урока или напиши свою программу", "Edit an example or write your own program")}</p>
  </a>
  <a class="card link" href="/lessons?tab=book">
    <h2>{tr("Мой справочник →", "My handbook →")}</h2>
    <p class="small">{tr("Объяснения, примеры кода и закладки", "Explanations, code examples and bookmarks")}</p>
  </a>

  {#if progress.problem || progress.view.problem}
    <!-- Прогресс не удаётся прочитать или записать: говорим об этом прямо. -->
    <p class="warning" role="status">{tr("Прогресс сейчас не сохраняется", "Progress isn’t being saved")} · {statusText(progress.problem || progress.view.problem || "")}</p>
  {/if}
</Screen>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    padding: 1rem 1.125rem 1.125rem;
    border: 1.5px solid var(--line);
    border-radius: 1.125rem;
  }

  /* Карточка-ссылка: выглядит как карточка, нажимается целиком. */
  .card.link {
    color: var(--text);
    text-decoration: none;
    transition: border-color 140ms;
    -webkit-tap-highlight-color: transparent;
  }

  @media (hover: hover) {
    .card.link:hover {
      border-color: var(--muted);
    }
  }

  h2,
  p {
    margin: 0;
  }

  h2 {
    font-size: 1.125rem;
    font-weight: 700;
    line-height: 1.25;
  }

  h2.big {
    font-size: 1.375rem;
  }

  .about {
    font-size: 0.9375rem;
    color: var(--muted);
  }

  .small {
    margin-top: 0.25rem;
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--muted);
  }

  .card :global(.main-button) {
    flex: none;
    margin-top: 0.75rem;
  }

  /* В широком окне кнопка не тянется на всю карточку. */
  :global(.app.wide) .card :global(.main-button) {
    align-self: flex-start;
    min-width: 12.5rem;
  }

  .count {
    font-size: 1.75rem;
    font-weight: 800;
    line-height: 1.1;
    color: var(--accent);
  }

  .count small {
    font-size: 0.9375rem;
    font-weight: 600;
    color: var(--muted);
  }

  /* --- Серия дней ---------------------------------------------------------- */

  .streak {
    gap: 0.875rem;
  }

  .streak-count {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .streak-count .count {
    min-width: 1.25em;
    font-size: 2.5rem;
    line-height: 1;
    text-align: center;
  }

  .streak-count .small {
    margin-top: 0.0625rem;
  }

  /* В широком окне число и дни стоят в одну строку. */
  :global(.app.wide) .streak {
    flex-direction: row;
    align-items: center;
    justify-content: space-between;
    gap: 1.5rem;
  }

  :global(.app.wide) .streak :global(.days) {
    flex: none;
    width: 17.5rem;
  }

  /* --- Уроки и достижения: две карточки рядом ------------------------------ */

  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.875rem;
  }

  :global(.app.wide) .pair {
    gap: 1.125rem;
  }

  .pair .card {
    padding: 0.875rem 1rem 1rem;
  }

  .pair h2 {
    font-size: 0.9375rem;
  }

  .track {
    height: 0.5rem;
    /* Полоска и ряд значков стоят у нижнего края карточек: карточки одной высоты. */
    margin-top: auto;
    border-radius: 0.25rem;
    background-color: var(--line);
    overflow: hidden;
  }

  .fill {
    width: 100%;
    height: 100%;
    border-radius: 0.25rem;
    background-color: var(--accent);
    transform-origin: left;
    transition: transform 320ms cubic-bezier(0.2, 0.8, 0.3, 1);
  }

  .badges {
    display: flex;
    gap: 0.375rem;
    margin-top: 0.375rem;
  }

  .pair .count {
    margin-bottom: 0.5rem;
  }

  .warning {
    font-size: 0.875rem;
    color: var(--muted);
  }
</style>
