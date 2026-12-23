<script lang="ts">
  import { tr, card } from "$lib/language";
  import { lessonText, localScreen } from "./english";
  import { invoke } from "@tauri-apps/api/core";
  import { goto } from "$app/navigation";
  import { tick } from "svelte";
  import { course, isDone, prerequisites } from "$lib/course.svelte";
  import { progress, today, type ProgressView } from "$lib/progress.svelte";
  import { checkAnswer, type ChoiceScreen as Question } from "./api";
  import { blankProgress } from "./progress";
  import ChoiceScreen from "./ChoiceScreen.svelte";
  import RichText from "./RichText.svelte";


  type Task = [string, number, Question];
  let tasks = $state<Task[]>([]);
  let answers = $state<Record<string, number>>({});
  let feedback = $state<Record<string, string>>({});
  let passed = $state<string[]>([]);
  let attempted = $state<string[]>([]);
  let work = $state(blankProgress());
  let error = $state("");
  let busy = $state(false);

  let top: HTMLElement;

  const pending = $derived(course.lessons.filter(item => item.season === 0 && !item.project && !isDone(item.id)));
  // На пересдаче учитываем только пройденные уроки и ответы текущего теста.
  const available = $derived(tasks.filter(([id]) => {
    const lesson = pending.find(item => item.id === id);
    return lesson && !attempted.includes(id) && prerequisites(lesson).every(p => isDone(p.id) || passed.includes(p.id));
  }));
  const current = $derived.by(() => {
    const task = available[0];
    if (!task) return;
    const question = localScreen(task[0], task[2]);
    if (question.kind === "choice") return [task[0], task[1], question] as Task;
  });

  async function start() {
    busy = true;
    error = "";
    try {
      tasks = await invoke<Task[]>("placement_questions");
      if (!tasks.length) error = tr("Не удалось подобрать вопросы.", "Couldn’t load the questions.");
    } catch (e) { error = String(e); }
    finally { busy = false; }
  }

  async function answer(option: number | null) {
    if (!current || busy) return;
    const [id, index] = current;
    busy = true;
    error = "";
    try {
      if (option !== null) {
        const verdict = await checkAnswer(id, index, { kind: "choice", option });
        answers[id] = option;
        if (verdict.correct) passed.push(id);
        else feedback[id] = verdict.message;
      }
      attempted.push(id);
      work = blankProgress();
      await tick();
      top.scrollIntoView();
    } catch (e) { error = String(e); }
    finally { busy = false; }
  }

  async function save() {
    busy = true;
    error = "";
    try {
      progress.view = await invoke<ProgressView>("placement_finish", { answers: $state.snapshot(answers), today: today() });
      await goto("/lessons?tab=map", { replaceState: true });
    } catch (e) { error = String(e); }
    finally { busy = false; }
  }
</script>

<div class="test" bind:this={top}>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if progress.view.problem}<p role="alert">{progress.view.problem}</p>{/if}
  {#if !course.ready || !progress.ready}
    <p>{tr("Загружаю уроки…", "Loading lessons…")}</p>
  {:else if !tasks.length}
    {#if pending.length}
      <h2>{tr("С чего начать?", "Where should I start?")}</h2>
      <p>{tr("Вопросов максимум", "Maximum questions")} · {pending.length}. {tr("Пройденные уроки пропустим. Если тема пока непонятна, оставим связанные с ней вопросы на потом.", "We’ll skip completed lessons. If you’re unsure about a topic, we’ll save related questions for later.")}</p>
      <p>{tr("Тест меняет рекомендации. Серия, достижения и место в уроке сохранятся.", "The test updates your recommendations. Your streak, achievements and place in each lesson stay the same.")}</p>
      {#if progress.view.known != null}<p>{tr("Когда применишь результат, он заменит прошлый тест на обоих устройствах после синхронизации.", "Applying this result replaces the previous test on both devices after sync.")}</p>{/if}
      <button class="main-button" disabled={busy} onclick={start}>{tr("Начать тест", "Start test")}</button>
      <a href="/lesson/{pending[0].id}">{tr("Перейти к уроку без теста →", "Skip the test and start a lesson →")}</a>
    {:else}
      <p>{tr("Все темы сезона уже пройдены. Для повторения выбери тренировку.", "You’ve completed this season. Use review to practice.")}</p>
      <a href="/lessons?tab=review">{tr("Тренировка →", "Review →")}</a>
    {/if}
  {:else if current}
    {#key current[0]}
      {@const lesson = pending.find(item => item.id === current[0])}
      <small>{tr("Вопрос", "Question")} {attempted.length + 1} · {lesson && card(lesson).title}</small>
      <h2><RichText text={current[2].question} inline /></h2>
      <ChoiceScreen screen={current[2]} bind:progress={work} />
      <button class="main-button" disabled={busy || work.option === null} onclick={() => answer(work.option)}>{tr("Ответить", "Submit")}</button>
      <button class="skip" disabled={busy} onclick={() => answer(null)}>{tr("Пока не знаю", "I’m not sure")}</button>
    {/key}
  {:else}
    <h2>{tr("Верных ответов", "Correct answers")} · {passed.length} {tr("из", "of")} {attempted.length}</h2>
    {#each pending as item}
      <p><strong>{card(item).title}</strong> · {passed.includes(item.id) ? tr("уже знакомо", "familiar") : attempted.includes(item.id) ? tr("стоит изучить", "recommended") : tr("после подготовки", "after the basics")}</p>
      {#if feedback[item.id]}
        <details>
          <summary>{tr("Разобрать ответ", "See explanation")}</summary>
          <RichText text={lessonText(item.id, feedback[item.id])} />
        </details>
      {/if}
    {/each}
    <button class="main-button" disabled={busy} onclick={save}>{tr("Применить результат", "Apply result")}</button>
    <a href="/lessons?tab=map">{tr("Оставить всё как было", "Keep my current recommendations")}</a>
  {/if}
</div>

<style>
  .test { display: flex; flex-direction: column; gap: 1rem; min-width: 0; }
  p, h2 { margin: 0; }
  h2 { font-size: 1.2rem; }
  summary { color: var(--accent); cursor: pointer; }
  small { color: var(--muted); }
  .skip, a { color: var(--text); font-weight: 700; text-underline-offset: .2rem; }
  .skip { background: none; border: 1px solid var(--line); border-radius: 1rem; padding: .8rem; cursor: pointer; font-size: 1rem; }
</style>
