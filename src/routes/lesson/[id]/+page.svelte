<script lang="ts">
  import { localLesson, switchExamples, verdictText } from "$lib/lesson/english";
  import { lessMotion, settings } from "$lib/settings.svelte";
  import { tr, statusText } from "$lib/language";
  // Экран урока. Показывает экраны урока по одному и водит ученика от первого до итога.
  //
  // Сверху — крестик «закрыть» и полоска, сколько уже пройдено.
  // Под ними — Rusty и окно с его словами: заголовок шага или вопрос упражнения,
  // а после проверки — результат и объяснение.
  // Посередине — содержимое шага: код, варианты ответа, поле для кода.
  // Снизу — главная кнопка («Дальше», «Проверить», «Попробовать ещё раз») и
  // вторая, поменьше: «Назад» или, в упражнении «Напиши код», «Пропустить».
  //
  // Ограничений нет: ошибаться можно сколько угодно, возвращаться назад тоже.
  //
  // Урок помнит место: после каждого шага оно записывается в файл прогресса.
  // Закрыл урок посередине — в следующий раз Rusty спросит, продолжить или
  // начать сначала. Дошёл до итога — урок записывается пройденным.
  import { onDestroy, untrack } from "svelte";
  import { fly } from "svelte/transition";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { daysText } from "$lib/course.svelte";
  import { keyboardShown } from "$lib/keyboard/keyboard.svelte";
  import { checkAnswer, openLesson, type LessonView } from "$lib/lesson/api";
  import Exercise from "$lib/lesson/Exercise.svelte";
  import { recordAttempt, taskId } from "$lib/lesson/review.svelte";
  import PageScreen from "$lib/lesson/PageScreen.svelte";
  import NoteSheet from "$lib/lesson/NoteSheet.svelte";
  import { answerOf, blankProgress, carryOver, isExercise, restoreProgress, retry, type Progress } from "$lib/lesson/progress";
  import RichText from "$lib/lesson/RichText.svelte";
  import RubricScreen from "$lib/lesson/RubricScreen.svelte";
  import SummaryScreen from "$lib/lesson/SummaryScreen.svelte";
  import { splitLead } from "$lib/lesson/text";
  import { finishLesson, loadProgress, progress as saved, savePlace, type Done, type PlaceMark } from "$lib/progress.svelte";
  import Icon from "$lib/shell/Icon.svelte";
  import Screen from "$lib/shell/Screen.svelte";
  import { react, setMood, sparkle } from "$lib/shell/shell.svelte";

  // Урок. Пусто, пока Rust его не прислал.
  let lesson = $state<LessonView | null>(null);
  // Текст ошибки, если урок открыть не получилось.
  let problem = $state("");
  // Номер экрана, который сейчас показан. Счёт с нуля.
  let index = $state(0);
  // Что ученик сделал на каждом экране. Столько же записей, сколько экранов.
  let progress: Progress[] = $state([]);
  // Идёт ли прямо сейчас проверка ответа.
  let checking = $state(false);
  // В какую сторону листаем: 1 — вперёд, −1 — назад. От этого зависит, откуда выезжает экран.
  let direction = $state(1);
  // Область с содержимым экрана. Нужна, чтобы прокручивать её из кода.
  let scroller: HTMLElement | undefined = $state();
  // Место, на котором урок бросили в прошлый раз. Не пусто, пока Rusty
  // спрашивает, продолжить с него или начать сначала.
  let asking = $state<PlaceMark | null>(null);
  // Что изменилось от того, что урок пройден: достижения, серия дней.
  // Пусто, пока урок не дошёл до итога.
  let reward = $state<Done | null>(null);
  // Записан ли урок пройденным в этот заход. После этого место в уроке не запоминаем.
  let finished = false;
  // Не получилось записать, что урок пройден.
  let saveProblem = $state("");
  // Открыто ли окно «Тут ошибка или непонятно».
  let noting = $state(false);

  /**
   * Готовит урок с именем `id`. Если в прошлый раз его бросили посередине,
   * сначала спрашивает, продолжить или начать сначала. Иначе открывает сразу.
   */
  async function load(id: string) {
    // В боковой панели выбрали другой урок: запоминаем место в прежнем.
    remember();
    lesson = null;
    problem = "";
    index = 0;
    progress = [];
    asking = null;
    reward = null;
    finished = false;
    saveProblem = "";
    // Места в брошенных уроках лежат в прогрессе: ждём, пока он загрузится.
    await loadProgress();
    if (page.params.id !== id) return;
    const place = saved.view.places[id];
    if (place && place.index > 0) {
      asking = place;
    } else {
      await start(id, false);
    }
  }

  /** Открывает урок: просит его у Rust. `resume` — продолжить с брошенного места. */
  async function start(id: string, resume: boolean) {
    asking = null;
    try {
      const opened = await openLesson(id, resume);
      // Пока урок открывался, в боковой панели могли выбрать другой.
      if (page.params.id !== id) return;
      const screens = opened.lesson.screens;
      // Ответы, сохранённые в прошлый раз. Если их нет или они не подходят
      // к уроку, начинаем с чистого листа и с первого экрана.
      const restored = opened.place ? restoreProgress(opened.place.state, screens.length) : null;
      progress = restored ?? screens.map((item) => blankProgress(item));
      index = restored && opened.place ? Math.min(opened.place.index, screens.length - 1) : 0;
      lesson = opened.lesson;
    } catch (error) {
      problem = String(error);
    }
  }

  /** Запоминает место в уроке: номер экрана и ответы. */
  function remember() {
    // После итога запоминать нечего: урок пройден.
    if (!lesson || finished) return;
    // $state.snapshot делает из ответов обычную копию, которую можно отправить в Rust.
    savePlace(lesson.id, index, lesson.screens.length, $state.snapshot(progress));
  }

  /** Урок дошёл до итога: записывает его пройденным и узнаёт, что от этого изменилось. */
  async function finish() {
    if (!lesson || finished) return;
    finished = true;
    // Сколько программ написано своими руками: «Напиши код» без пропуска.
    const written = lesson.screens.filter(
      (item, at) => item.kind === "write" && progress[at].verdict?.correct === true && !progress[at].verdict?.skipped,
    ).length;
    try {
      const done = await finishLesson({ lesson: lesson.id, exercises, first_try: firstTry, written });
      reward = done;
      // С Rusty сошла заметная ржавчина — вокруг него вспыхивают блёстки.
      if (done.rust_before >= 0.5) sparkle();
    } catch (error) {
      saveProblem = String(error);
    }
  }

  // Имя урока стоит в адресе страницы. Адрес сменился (выбрали другой урок в
  // боковой панели) — открываем новый урок.
  $effect(() => {
    const id = page.params.id ?? "";
    // untrack: следим только за адресом, а не за тем, что меняет сама загрузка.
    untrack(() => load(id));
  });

  const displayed = $derived(lesson && localLesson(lesson));
  $effect.pre(() => {
    const view = displayed;
    const english = settings.language === "en";
    if (view) untrack(() => view.screens.forEach((item, at) =>
      switchExamples(view.id, item, progress[at], english)));
  });
  const screen = $derived(displayed?.screens[index] ?? null);
  const verdict = $derived(progress[index]?.verdict ?? null);
  // Готовый ответ для проверки. Пусто, пока ученик не закончил.
  const answer = $derived(screen ? answerOf(screen, progress[index]) : null);

  // Какая часть урока уже позади, от 0 до 1.
  const done = $derived(lesson ? index / (lesson.screens.length - 1) : 0);

  // Счёт для итога: сколько упражнений в уроке и сколько из них решено с первой попытки.
  const exercises = $derived(lesson ? lesson.screens.filter(isExercise).length : 0);
  const firstTry = $derived(progress.filter((item) => item.verdict?.correct === true && item.tries === 1).length);

  // Как назвать этот экран в замечании: заголовок шага или вопрос упражнения.
  const heading = $derived.by(() => {
    if (!screen) return "";
    if (screen.kind === "page" || screen.kind === "rubric") return screen.title;
    if (screen.kind === "summary") return tr("Итог урока", "Lesson summary");
    return `${screen.label}: ${screen.question}`;
  });

  // Первый абзац текста: его говорит Rusty. Остальное рисует PageScreen.
  const lead = $derived(screen?.kind === "page" ? splitLead(screen.text).lead : "");

  // Заголовок результата проверки.
  const verdictTitle = $derived(verdict === null ? "" : verdict.skipped ? tr("Пропущено", "Skipped") : verdict.correct ? tr("Верно!", "Correct!") : tr("Пока не то", "Not quite"));

  /** Что делает главная кнопка внизу. */
  interface Action {
    label: string;
    enabled: boolean;
    run: () => void;
  }

  const action: Action | null = $derived.by(() => {
    if (!screen) return null;
    if (screen.kind === "summary") return { label: tr("Готово", "Done"), enabled: true, run: close };
    if (!isExercise(screen)) return { label: tr("Дальше", "Next"), enabled: true, run: next };
    // Дальше — только упражнения.
    if (verdict === null) return { label: tr("Проверить", "Check"), enabled: answer !== null && !checking, run: check };
    // Пропущенное упражнение повторять не предлагаем: образец уже на экране.
    if (verdict.correct || verdict.skipped) return { label: tr("Дальше", "Next"), enabled: true, run: next };
    return { label: tr("Попробовать ещё раз", "Try again"), enabled: true, run: again };
  });

  // Пропустить можно только «Напиши код» и только пока ответ не проверен.
  const canSkip = $derived(screen?.kind === "write" && verdict === null);
  // Раскрыта ли клавиатура для кода. Тогда нижняя панель становится ниже: место нужно полю для кода.
  const typing = $derived(keyboardShown());

  // Настроение Rusty зависит от экрана. На экранах с текстом оно записано в
  // уроке, на итоге Rusty радуется. В упражнениях он спокоен, пока не ответят.
  $effect(() => {
    if (!lesson || !screen) {
      setMood(problem ? "sad" : "idle");
      return;
    }
    if (screen.kind === "page") {
      setMood(screen.mood);
    } else if (screen.kind === "summary") {
      // Сначала спокойное настроение, через мгновение — радость: так Rusty
      // успевает подпрыгнуть. Прыжок случается именно при смене настроения.
      setMood("idle");
      const timer = setTimeout(() => setMood(firstTry === exercises ? "proud" : "happy"), 120);
      return () => clearTimeout(timer);
    } else {
      setMood(screen.kind === "write" ? "curious" : "idle");
    }
  });

  // Урок закрыли: Rusty снова спокоен, а место в уроке записано.
  onDestroy(() => {
    remember();
    setMood("idle");
  });

  /** Переходит на экран с номером `to`. */
  function show(to: number) {
    direction = to > index ? 1 : -1;
    // В мини-проекте новый шаг начинается с программы, написанной на прошлом.
    if (displayed) carryOver(displayed.screens, progress, to);
    index = to;
    scroller?.scrollTo({ top: 0 });
    if (lesson?.screens[to].kind === "summary") {
      finish();
    } else {
      remember();
    }
  }

  function next() {
    if (lesson && index < lesson.screens.length - 1) show(index + 1);
  }

  function back() {
    if (index > 0) show(index - 1);
  }

  /** Закрывает урок и возвращает на главный экран. */
  function close() {
    goto("/");
  }

  /** Отправляет ответ на проверку в Rust. */
  async function check() {
    if (!lesson || !screen || !isExercise(screen) || answer === null || checking) return;
    // Для журнала ошибок используем один и тот же вопрос на обоих языках.
    const original = lesson.screens[index];
    if (!isExercise(original)) return;
    const task = taskId(lesson.id, index, original);
    const previous = progress[index];
    checking = true;
    try {
      const result = await checkAnswer(lesson.id, index, answer);
      if (progress[index] !== previous) return;
      progress[index].verdict = result;
      progress[index].tries += 1;
      recordAttempt(task, result.correct, progress[index].tries);
      const retry = progress[index].tries > 1;
      if (result.correct) react(retry ? "wink" : "happy");
      else react(retry ? "support" : "sad");
      remember();
    } catch (error) {
      problem = String(error);
    } finally {
      checking = false;
    }
  }

  /** Пропускает «Напиши код»: Rust присылает образец, и он появляется на экране. */
  async function skip() {
    if (!lesson) return;
    checking = true;
    try {
      // Счётчик попыток не трогаем: пропуск — это не попытка.
      // Rusty не грустит: пропущенное упражнение — не ошибка.
      progress[index].verdict = await checkAnswer(lesson.id, index, { kind: "skip" });
      remember();
    } catch (error) {
      problem = String(error);
    } finally {
      checking = false;
    }
  }

  /** Убирает результат неверной проверки: можно пробовать снова. */
  function again() {
    if (!screen) return;
    retry(screen, progress[index]);
    remember();
  }

  // Что Rusty говорит на итоге про серию дней. Пусто, если сказать нечего.
  const streakLine = $derived.by(() => {
    if (!reward) return "";
    const now = reward.progress.streak.current;
    // Сегодня уже занимались: серия от этого урока не выросла.
    if (reward.streak_before.today) return "";
    if (now <= 1) return tr("Сегодняшний день засчитан.", "Today counts toward your streak.");
    return daysText(now) + tr(" подряд.", " in a row.");
  });
</script>

<svelte:head>
  <title>{lesson ? `${displayed?.title} — Rusty Bolt` : "Rusty Bolt"}</title>
</svelte:head>

<header class="top reveal">
  <button type="button" class="close" aria-label={tr("Закрыть урок", "Close lesson")} onclick={close}><Icon name="close" /></button>
  {#if lesson}
    <div
      class="track"
      role="progressbar"
      aria-label={tr("Пройдено экранов", "Lesson progress")}
      aria-valuemin={1}
      aria-valuemax={lesson.screens.length}
      aria-valuenow={index + 1}
      aria-valuetext={tr(`Экран ${index + 1} из ${lesson.screens.length}`, `Step ${index + 1} of ${lesson.screens.length}`)}
    >
      <div class="fill" style="transform: scaleX({done})"></div>
    </div>
    <!-- Флажок: замечание к этому экрану. -->
    <button type="button" class="close flag" aria-label={tr("Тут ошибка или непонятно", "Report a problem")} title={tr("Тут ошибка или непонятно", "Report a problem")} onclick={() => (noting = true)}>
      <Icon name="flag" />
    </button>
  {/if}
</header>

{#if lesson && screen}
  <NoteSheet bind:open={noting} lesson={lesson.id} title={displayed?.title ?? lesson.title} screen={index + 1} screens={lesson.screens.length} {heading} />
{/if}

<Screen good={verdict?.correct === true} bind:scroller>
  {#snippet speech()}
    {#if problem}
      <!-- Что-то пошло не так: говорим об этом прямо и даём вернуться. -->
      <p class="ask">{tr("Не получилось открыть урок", "Couldn’t open this lesson")}</p>
      <p>{statusText(problem)}</p>
    {:else if asking}
      <p class="ask">{tr("Продолжим?", "Ready to continue?")}</p>
      <p>{tr("Ты остановился на шаге", "You stopped at step")} {asking.index + 1} {tr("из", "of")} {asking.screens}.</p>
    {:else if !lesson || !screen}
      <p class="ask">{tr("Открываю урок…", "Opening lesson…")}</p>
    {:else if screen.kind === "page"}
      {#if screen.role === "hook"}
        <p class="eyebrow">{tr("Урок", "Lesson")} {lesson.number} · {displayed?.title}</p>
      {/if}
      <p class="ask">{screen.title}</p>
      <RichText text={lead} />
    {:else if screen.kind === "rubric"}
      <p class="eyebrow">{tr("Рубрика", "Questions")}</p>
      <p class="ask">{screen.title}</p>
    {:else if screen.kind === "summary"}
      <p class="ask">{tr("Урок пройден", "Lesson complete")}</p>
      {#if exercises > 0}
        <p>{tr("С первой попытки", "First try")} · <strong>{firstTry} {tr("из", "of")} {exercises}</strong></p>
      {/if}
      {#if streakLine}<p>{streakLine}</p>{/if}
      {#if saveProblem}<p>{tr("Не получилось сохранить результат", "Couldn’t save your result")} · {statusText(saveProblem)}</p>{/if}
    {:else}
      <p class="eyebrow">{screen.label}</p>
      <p class="ask"><RichText text={screen.question} inline /></p>
      {#if verdict}
        <!-- Результат проверки. role="status" нужен программам чтения с экрана:
             они сразу прочитают результат вслух. Цветов «верно — зелёный, неверно —
             красный» в приложении нет: верный ответ — оранжевый, неверный — серый. -->
        <div class="verdict" class:good={verdict.correct} role="status">
          <p class="verdict-title">{verdictTitle}</p>
          <RichText text={verdictText(lesson.id, verdict)} />
        </div>
      {/if}
    {/if}
  {/snippet}

  {#if problem}
    <a class="second-button home" href="/">{tr("На главный экран", "Home")}</a>
  {:else if asking}
    <!-- Урок бросили посередине: выбор, с чего начать. -->
    <div class="resume">
      <button type="button" class="main-button" onclick={() => start(page.params.id ?? "", true)}>{tr("Продолжить", "Continue")}</button>
      <button type="button" class="second-button" onclick={() => start(page.params.id ?? "", false)}>{tr("Начать сначала", "Start over")}</button>
    </div>
  {:else if lesson && screen}
    <!-- Блок {#key} пересоздаёт содержимое при смене экрана: новый экран выезжает сбоку. -->
    {#key index}
      <div class="column" in:fly={{ x: 28 * direction, duration: lessMotion() ? 0 : 220 }}>
        {#if screen.kind === "page"}
          <PageScreen {screen} />
        {:else if screen.kind === "rubric"}
          <RubricScreen {screen} />
        {:else if isExercise(screen)}
          <Exercise lesson={displayed ?? lesson} {index} {screen} bind:progress={progress[index]} />
        {:else if screen.kind === "summary"}
          {#if lesson.id === "s1-21-fields"}
            <a class="second-button home" href="/lessons?tab=lab&sample=workshop-assembly">{tr("Собрать болт →", "Assemble a bolt →")}</a>
          {:else if lesson.id === "s1-17-mutable"}
            <a class="second-button home" href="/lessons?tab=lab&sample=workshop-stamp">{tr("Поставить штамп на бирках →", "Stamp the tags →")}</a>
          {:else if lesson.id === "s1-12-for"}
            <a class="second-button home" href="/lessons?tab=lab&sample=workshop-inspection">{tr("Проверить партии деталей →", "Inspect batches of parts →")}</a>
          {:else if lesson.id === "s1-07-return"}
            <a class="second-button home" href="/lessons?tab=lab&sample=workshop-orders">{tr("Рассчитать заказы мастерской →", "Calculate workshop orders →")}</a>
          {:else if lesson.season === 1}
            <a class="second-button home" href="/lessons?tab=lab&sample={lesson.id}">{tr("Практика в лаборатории →", "Practice in Rust lab →")}</a>
          {/if}
          <SummaryScreen {screen} checked={lesson.checked} earned={reward?.earned ?? []} onnote={() => (noting = true)} />
        {/if}
      </div>
    {/key}
  {/if}
</Screen>

{#if lesson && screen && action && !problem}
  <footer class="actions reveal" class:typing style="--i: 3">
    <div class="inner">
      <!-- Левая кнопка: «Пропустить», когда можно, иначе «Назад». На первом экране её нет. -->
      {#if canSkip}
        <button type="button" class="second-button" disabled={checking} onclick={skip}>{tr("Пропустить", "Skip")}</button>
      {:else if index > 0}
        <button type="button" class="second-button" onclick={back}>{tr("Назад", "Back")}</button>
      {/if}
      <button type="button" class="main-button" disabled={!action.enabled} onclick={action.run}>{action.label}</button>
    </div>
  </footer>
{/if}

<style>
  .top {
    flex: none;
    display: flex;
    align-items: center;
    gap: 0.375rem;
    min-height: 2.75rem;
    padding: 0.375rem 1rem 0 0.5rem;
  }

  .close {
    flex: none;
    display: grid;
    place-items: center;
    width: 2.75rem;
    height: 2.75rem;
    padding: 0;
    border: none;
    border-radius: 50%;
    background: none;
    color: var(--muted);
    cursor: pointer;
    transition:
      background-color 140ms,
      color 140ms;
  }

  /* Только для мыши. На телефоне «наведение» залипает после нажатия. */
  @media (hover: hover) {
    .close:hover {
      background-color: var(--panel);
      color: var(--text);
    }
  }

  .track {
    flex: 1;
    height: 0.5rem;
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

  /* Результат проверки в окне со словами Rusty: под вопросом, за чертой. */
  .verdict {
    margin-top: 0.25rem;
    padding-top: 0.5rem;
    border-top: 1.5px solid var(--line);
  }

  .verdict.good {
    border-top-color: color-mix(in srgb, var(--accent) 35%, transparent);
  }

  .verdict-title {
    font-weight: 800;
  }

  .verdict.good .verdict-title {
    color: var(--accent);
  }

  .home {
    align-self: flex-start;
  }

  /* Выбор «продолжить или начать сначала»: две кнопки столбиком. */
  .resume {
    display: flex;
    flex-direction: column;
    gap: 0.625rem;
    max-width: 22rem;
  }

  .resume :global(.main-button),
  .resume :global(.second-button) {
    flex: none;
  }

  .actions {
    flex: none;
    /* Нижний отступ — под системную полоску внизу телефона. */
    padding: 0.625rem 1rem calc(0.625rem + var(--safe-bottom));
    border-top: 1px solid var(--line);
  }

  /* Клавиатура раскрыта: кнопки ниже, а отступ под системную полоску делает клавиатура. */
  .actions.typing {
    padding: 0.375rem 0.75rem;
  }
  .actions.typing :global(.main-button),
  .actions.typing :global(.second-button) {
    min-height: 2.75rem;
  }

  .inner {
    display: flex;
    align-items: center;
    gap: 0.625rem;
  }

  /* Широкое окно: всё стоит по левому краю окна со словами Rusty,
     кнопки — у правого края той же колонки. */
  :global(.app.wide) .top {
    padding: 0.875rem 2rem 0 1rem;
  }

  /* На телефоне флажок стоит у самого края: отступ шапки справа ему не нужен. */
  .flag {
    margin-right: -0.5rem;
  }

  :global(.app.wide) .flag {
    margin-right: 0;
  }

  :global(.app.wide) .track {
    max-width: 38.5rem;
  }

  :global(.app.wide) .actions {
    padding: 0.875rem 2rem 0.875rem 1.375rem;
  }

  :global(.app.wide) .inner {
    max-width: 41.25rem;
    justify-content: flex-end;
  }

  :global(.app.wide) .inner :global(.main-button) {
    flex: none;
    min-width: 12.5rem;
  }
</style>
