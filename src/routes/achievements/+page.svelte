<script lang="ts">
  import { tr, awardText, hatName, card } from "$lib/language";
  // Экран «Успехи»: серия дней с календарём занятий и все достижения —
  // и полученные, и те, что ещё впереди.
  import { course, daysText } from "$lib/course.svelte";
  import { earnedCount, progress } from "$lib/progress.svelte";
  import Screen from "$lib/shell/Screen.svelte";
  import { rewardFor } from "$lib/mascot/calendar";
  import Badge from "$lib/ui/Badge.svelte";
  import DayDots from "$lib/ui/DayDots.svelte";

  const MONTHS = ["января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря"];

  /** Превращает «2026-12-08» в «8 декабря 2026». */
  function longDay(day: string): string {
    const [year, month, date] = day.split("-").map(Number);
    return tr(`${date} ${MONTHS[month - 1]} ${year}`, new Date(year, month - 1, date).toLocaleDateString("en-GB", { dateStyle: "long" }));
  }

  const streak = $derived(progress.view.streak);
  const achievements = $derived(progress.view.achievements);
  const earned = $derived(earnedCount());
</script>

<svelte:head>
  <title>{tr("Успехи", "Progress")} — Rusty Bolt</title>
</svelte:head>

<Screen>
  {#snippet speech()}
    <p class="ask">{tr("Успехи", "Progress")}</p>
    {#if !progress.ready}
      <p>{tr("Считаю…", "Counting…")}</p>
    {:else if progress.view.days.length === 0}
      <p>{tr("Здесь будут твои дни с занятиями и достижения. Первое дают за первый же урок.", "Your study days and achievements will appear here. Finish your first lesson to earn a badge.")}</p>
    {:else if streak.current > 1}
      <p>{tr(`Ты занимаешься ${daysText(streak.current)} подряд.`, `You’ve studied for ${daysText(streak.current)} in a row.`)} {tr("Достижений:", "Achievements:")} {earned} {tr("из", "of")} {achievements.length}.</p>
    {:else}
      <p>{tr("Дней с занятиями:", "Study days:")} {progress.view.days.length}. {tr("Достижений:", "Achievements:")} {earned} {tr("из", "of")} {achievements.length}.</p>
    {/if}
  {/snippet}

  <section class="card streak">
    <div class="facts">
      <h2>{tr("Серия дней", "Streak")}</h2>
      <div class="numbers">
        <p class="number"><strong>{streak.current}</strong><span>{tr("сейчас подряд", "current streak")}</span></p>
        <p class="number"><strong>{streak.best}</strong><span>{tr("лучшая серия", "best streak")}</span></p>
        <p class="number"><strong>{progress.view.days.length}</strong><span>{tr("всего дней", "total study days")}</span></p>
      </div>
      <p class="hint">
        {tr("День засчитан, если в этот день пройден хотя бы один урок. Пропуск ничего не отнимает: Rusty немного ржавеет, а один урок его очищает.", "Complete a lesson to make today count. Miss a day and Rusty gets a little rusty. One lesson brings back the shine.")}
      </p>
    </div>
    <!-- Календарь: последние пять недель. -->
    <div class="calendar">
      <DayDots days={progress.view.days} weeks={5} />
    </div>
  </section>

  {#if Object.keys(progress.view.lessons).length}
    <section class="card">
      <h2>{tr("По урокам", "Lesson results")}</h2>
      <p>{tr("Лучший результат за одно прохождение. Считаем задания, решённые с первой попытки.", "Your best score in a single run counts exercises solved on the first try.")}</p>
      {#each course.lessons as lesson}
        {@const record = progress.view.lessons[lesson.id]}
        {@const review = progress.view.reviews?.[lesson.id]}
        {#if record}
          <div class="lesson-stat">
            <strong>{card(lesson).title}</strong>
            <span>{tr("Прохождений", "Completions")} · {record.times} {#if record.exercises} · {tr("Лучший результат ·", "Best score ·")} {record.best} {tr("из", "of")} {record.exercises}{/if}</span>
            {#if review}
              <a href="/lessons?tab=review">{review.remaining <= 0 ? tr("Пора повторить", "Time to review") : review.remaining === 1 ? tr("Повторение завтра", "Review tomorrow") : tr("Повторение через ", "Review in ") + daysText(review.remaining)} →</a>
            {/if}
          </div>
        {/if}
      {/each}
    </section>
  {/if}

  <section>
    <h2 class="outside">{tr("Достижения ·", "Achievements ·")} {earned} {tr("из", "of")} {achievements.length}</h2>
    <ul class="list">
      {#each achievements as item (item.id)}
        {@const prize = rewardFor(item.id)}
        <li class="item" class:got={item.day !== null}>
          <Badge id={item.id} earned={item.day !== null} size="3.5rem" />
          <span class="text">
            <strong>{awardText(item).title}</strong>
            <span>{awardText(item).about}</span>
            {#if prize}<a href="/settings?tab=rusty">{tr("Гардероб", "Wardrobe")} · {hatName(prize)}</a>{/if}
            {#if item.day}
              <small>{tr("Получено", "Earned")} {longDay(item.day)}</small>
            {/if}
          </span>
        </li>
      {/each}
    </ul>
  </section>
</Screen>

<style>
  .lesson-stat { display: grid; gap: .3rem; padding: .8rem 0; border-top: 1px solid var(--line); }
  .lesson-stat span, .lesson-stat a { font-size: .9rem; }
  .lesson-stat a { color: var(--accent); }
  h2,
  p {
    margin: 0;
  }

  h2 {
    font-size: 0.75rem;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--accent);
  }

  h2.outside {
    margin-bottom: 0.625rem;
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    padding: 1rem 1.125rem 1.125rem;
    border: 1.5px solid var(--line);
    border-radius: 1.125rem;
  }

  .facts {
    display: flex;
    flex-direction: column;
    gap: 0.875rem;
  }

  /* В широком окне числа стоят слева, календарь — справа. */
  :global(.app.wide) .streak {
    flex-direction: row;
    align-items: center;
    gap: 2rem;
  }

  :global(.app.wide) .facts {
    flex: 1;
    min-width: 0;
  }

  :global(.app.wide) .calendar {
    flex: none;
    width: 15rem;
  }

  /* Три числа в ряд: серия сейчас, лучшая серия, всего дней. */
  .numbers {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 0.5rem;
  }

  .number {
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
  }

  .number strong {
    font-size: 1.75rem;
    font-weight: 800;
    line-height: 1;
  }

  /* Главное число — текущая серия — оранжевое. */
  .number:first-child strong {
    color: var(--accent);
  }

  .number span {
    font-size: 0.8125rem;
    line-height: 1.3;
    color: var(--muted);
  }

  /* На телефоне календарь стоит по центру карточки. */
  .calendar {
    align-self: center;
    width: 100%;
    max-width: 19rem;
  }

  .hint {
    font-size: 0.8125rem;
    line-height: 1.5;
    color: var(--muted);
  }

  /* --- Достижения ---------------------------------------------------------- */

  .list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: 1fr;
    gap: 0.5rem;
  }

  /* В широком окне достижения стоят в два столбца. */
  :global(.app.wide) .list {
    grid-template-columns: 1fr 1fr;
    gap: 0.625rem;
  }

  .item {
    display: flex;
    align-items: center;
    gap: 0.875rem;
    padding: 0.625rem 0.875rem;
    border: 1.5px solid var(--line);
    border-radius: 0.875rem;
  }

  .text {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.0625rem;
    line-height: 1.35;
  }

  .text > a { color: var(--text); font-size: .8rem; text-underline-offset: .15rem; }

  .text > span {
    font-size: 0.875rem;
    color: var(--muted);
  }

  /* Не полученное достижение: название серое. Как его получить, написано тем же текстом. */
  .item:not(.got) strong {
    color: var(--muted);
  }

  small {
    margin-top: 0.125rem;
    font-size: 0.75rem;
    font-weight: 700;
    color: var(--accent);
  }
</style>
