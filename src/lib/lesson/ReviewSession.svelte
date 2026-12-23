<script lang="ts">
  import { settings } from "$lib/settings.svelte";
  import { localLesson, switchExamples, verdictText } from "./english";
  import { recentLessons, weeklyTasks } from "./week";
  import { statusText, tr } from "$lib/language";
  import { onMount, untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { daysText } from "$lib/course.svelte";
  import { progress, today, type ProgressView } from "$lib/progress.svelte";
  import { react } from "$lib/shell/shell.svelte";
  import { checkAnswer, type ExerciseScreen, type LessonView } from "./api";
  import { answerOf, blankProgress, isExercise, retry } from "./progress";
  import { review, recordAttempt, taskId } from "./review.svelte";
  import Exercise from "./Exercise.svelte";
  import RichText from "./RichText.svelte";

  type Task = { source: LessonView; id: string; lesson: string; title: string; index: number; screen: ExerciseScreen };
  let tasks = $state<Task[]>([]);
  let round = $state<Task[]>([]);
  let position = $state(0);
  let first = $state(0);
  let solved = $state(0);
  let work = $state(blankProgress());
  let scheduled = $state(false);
  let loading = $state(true);
  let busy = $state(false);
  let problem = $state("");
  let top: HTMLElement;
  const current = $derived.by(() => {
    const task = round[position];
    if (!task) return;
    const source = localLesson(task.source);
    const screen = source.screens[task.index];
    return isExercise(screen) ? { ...task, source, title: source.title, screen } : undefined;
  });
  $effect.pre(() => {
    const item = current;
    const english = settings.language === "en";
    if (item) untrack(() => switchExamples(item.lesson, item.screen, work, english));
  });
  const answer = $derived(current ? answerOf(current.screen, work) : null);
  const mistakes = $derived(tasks.filter((task) => review.missed.includes(task.id)));
  const quick = $derived(tasks.filter((task) => progress.view.lessons[task.lesson] && task.screen.kind !== "write"));

  const weekly = $derived(weeklyTasks(recentLessons(progress.view.lessons, today()), tasks));
  const schedule = $derived(Object.entries(progress.view.reviews ?? {})
    .filter(([id]) => tasks.some(task => task.lesson === id))
    .sort((a, b) => a[1].remaining - b[1].remaining));
  const due = $derived(schedule.filter(([, mark]) => mark.remaining <= 0));

  function startScheduled() {
    const pool = due.slice(0, 3).map(([id]) => {
      const short = quick.filter(task => task.lesson === id);
      const choices = short.length ? short : tasks.filter(task => task.lesson === id);
      return choices[Math.floor(Math.random() * choices.length)];
    });
    start(pool, true);
  }

  async function load() {
    loading = true;
    try {
      const lessons = await invoke<LessonView[]>("lesson_practice");
      tasks = lessons.flatMap((lesson) => lesson.screens.flatMap((screen, index) =>
        isExercise(screen) ? [{ source: lesson, id: taskId(lesson.id, index, screen), lesson: lesson.id, title: lesson.title, index, screen }] : []));
    } catch (error) {
      problem = String(error);
    } finally {
      loading = false;
    }
  }
  onMount(() => { void load(); });

  function start(pool: Task[], byDate = false) {
    scheduled = byDate;
    if (!pool.length) return;
    const shuffled = [...pool];
    for (let i = shuffled.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [shuffled[i], shuffled[j]] = [shuffled[j], shuffled[i]];
    }
    round = shuffled.slice(0, 3);
    position = first = solved = 0;
    work = blankProgress(round[0].screen);
    problem = "";
    top.scrollIntoView();
  }

  async function check() {
    if (!current || !answer || busy || work.verdict) return;
    busy = true;
    problem = "";
    try {
      const result = await checkAnswer(current.lesson, current.index, answer);
      if (scheduled && work.tries === 0) {
        progress.view = await invoke<ProgressView>("review_answer", {
          lesson: current.lesson, correct: result.correct, today: today(),
        });
      }
      work.verdict = result;
      work.tries++;
      recordAttempt(current.id, result.correct, work.tries);
      if (result.correct) {
        solved++;
        if (work.tries === 1) first++;
      }
      react(result.correct ? "happy" : "support");
    } catch (error) {
      problem = String(error);
    } finally {
      busy = false;
    }
  }

  function next() {
    position++;
    work = blankProgress(round[position]?.screen);
    problem = "";
    top.scrollIntoView();
  }

  function finish() {
    round = [];
    problem = "";
    void load();
  }
</script>

<div class="review" bind:this={top}>
  {#if review.warning}<p>{statusText(review.warning)}</p>{/if}
  {#if problem}<p role="alert">{statusText(problem)}</p>{/if}
  {#if loading || !progress.ready}
    <p>{tr("Подбираю задания…", "Choosing exercises…")}</p>
  {:else if !round.length}
    {#if weekly.length}
      <section>
        <h2>{tr("Практика недели", "Weekly practice")}</h2>
        <p>{tr("До трёх заданий за последние семь дней. Попробуй написать код или найти ошибку. На ПК можно продолжить в лаборатории.", "Up to three challenges from the last seven days. Try writing code or finding a bug. Continue in the lab on your computer.")}</p>
        <button class="main-button" onclick={() => start(weekly)}>{tr("Решить задания", "Start weekly practice")}</button>
      </section>
    {/if}
    {#if schedule.length}
      <section>
        <h2>{tr("По расписанию", "Scheduled review")}</h2>
        {#if due.length}
          <p>{tr(`Уроков к повторению · ${due.length}. За один раз возьмём до трёх, по заданию из каждого. После ошибки вернёмся к теме завтра.`, `Lessons due · ${due.length}. You’ll get one exercise per lesson, up to three at a time. Miss one and we’ll revisit it tomorrow.`)}</p>
          <button class="main-button" onclick={startScheduled}>{tr("Повторить сегодня", "Review today")}</button>
        {:else}
          <p>{tr("На сегодня всё. Следующее повторение", "All done for today. Next review")} {schedule[0][1].remaining === 1 ? tr("завтра", "tomorrow") : tr("через ", "in ") + daysText(schedule[0][1].remaining)}.</p>
        {/if}
      </section>
    {/if}
    <section>
      <h2>{tr("Работа над ошибками", "Review mistakes")} · {mistakes.length}</h2>
      <p>{tr("Ошибки запоминаются на этом устройстве. Реши задание с первой попытки при повторении, и оно исчезнет из списка.", "Mistakes are saved on this device. Get an exercise right on the first try during review to remove it from this list.")}</p>
      {#each [...new Set(mistakes.map((task) => localLesson(task.source).title))] as title}
        <p>{title} · {mistakes.filter((task) => localLesson(task.source).title === title).length}</p>
      {/each}
      <button class="main-button" disabled={!mistakes.length} onclick={() => start(mistakes)}>
        {mistakes.length ? tr("Разобрать ошибки", "Review mistakes") : tr("Пока нет ошибок", "No mistakes yet")}
      </button>
    </section>
    <section>
      <h2>{tr("Быстрое повторение", "Quick review")}</h2>
      <p>{tr("До трёх коротких заданий из пройденных уроков. Варианты ответов перемешиваются.", "Up to three short exercises from completed lessons, with shuffled answers.")}</p>
      <button class="main-button" disabled={!quick.length} onclick={() => start(quick)}>
        {quick.length ? tr("Начать тренировку", "Start review") : tr("Сначала пройди урок", "Complete a lesson first")}
      </button>
    </section>
  {:else if current}
    {#key position}
      <small>{position + 1} {tr("из", "of")} {round.length} · {current.title}</small>
      <h2><RichText text={current.screen.question} inline /></h2>
      <Exercise lesson={current.source} index={current.index} screen={current.screen} bind:progress={work} />
      {#if work.verdict}
        <section role="status">
          <strong>{work.verdict.correct ? tr("Верно!", "Correct!") : tr("Попробуем ещё?", "Try again?")}</strong>
          <RichText text={verdictText(current.lesson, work.verdict)} />
        </section>
      {/if}
      {#if work.verdict?.correct}
        <button class="main-button" onclick={next}>{tr("Дальше", "Next")}</button>
      {:else}
        {#if work.verdict}
          <button class="main-button" onclick={() => retry(current.screen, work)}>{tr("Попробовать ещё раз", "Try again")}</button>
        {:else}
          <button class="main-button" disabled={!answer || busy} onclick={check}>{tr("Проверить", "Check")}</button>
        {/if}
        <button class="second-button" disabled={busy} onclick={next}>{tr("Оставить на потом", "Save for later")}</button>
      {/if}
    {/key}
  {:else}
    <section>
      <h2>{tr("Тренировка завершена", "Review complete")}</h2>
      <p>{tr("Решено", "Solved")} {solved} {tr("из", "of")} {round.length}. {tr("С первой попытки", "On the first try")} · {first}.</p>
      <button class="main-button" onclick={finish}>{tr("К тренировкам", "Back to review")}</button>
    </section>
  {/if}
</div>

<style>
  .review, section { display: flex; flex-direction: column; gap: .9rem; min-width: 0; }
  section { border: 1px solid var(--line); padding: 1rem; border-radius: 1rem; }
  h2, p { margin: 0; }
  h2 { font-size: 1.1rem; }
  small, p { color: var(--muted); font-size: .9rem; }
  .second-button { font: inherit; background: none; color: var(--text); border: none; padding: .5rem; cursor: pointer; }
</style>
