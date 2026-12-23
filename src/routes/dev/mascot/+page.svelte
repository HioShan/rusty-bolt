<script lang="ts">
  // Витрина маскота. Это служебный экран для автора и разработчиков:
  // здесь видно Rusty во всех настроениях, со всеми уровнями ржавчины и анимациями,
  // а ниже — значки достижений. Открывается из настроек, раздел «О приложении».
  import { progress } from "$lib/progress.svelte";
  import { awardText, tr, hatName, moodName } from "$lib/language";
  import { onMount } from "svelte";
  import Mascot from "$lib/mascot/Mascot.svelte";
  import { HATS, type Hat } from "$lib/mascot/calendar";
  import { MOOD_LIST, type Mood } from "$lib/mascot/moods";
  import Badge from "$lib/ui/Badge.svelte";

  // --- Большой Rusty, которым можно управлять вручную ---
  const hats = Object.keys(HATS) as Hat[];
  let hat = $state<Hat>("none");
  let mood: Mood = $state("idle");
  let rust = $state(0);
  let animated = $state(true);

  // Уровень считает Rust по числу дней с последнего занятия (src-tauri/src/progress.rs).
  const RUST_LEVELS = $derived([
    { level: 0, name: tr("Блестит", "Shiny"), text: tr("Сегодня занятие было", "You studied today.") },
    { level: 1, name: tr("Обычный", "Regular"), text: tr("Последнее занятие было вчера. Таким же Rusty встречает новичка", "You studied yesterday. This is also how Rusty greets beginners.") },
    { level: 2, name: tr("Ржавеет", "Rusting"), text: tr("Последнее занятие было четыре дня назад", "You last studied four days ago.") },
    { level: 3, name: tr("Совсем ржавый", "Very rusty"), text: tr("Занятий не было неделю и дольше", "You last studied a week ago or longer.") },
  ]);

  const BADGES = $derived(progress.view.achievements.map(item => ({ id: item.id, title: awardText(item).title })));
  // На телефоне показываем одну группу кадров за раз. Новые шапки и
  // настроения попадают в сравнение сразу после добавления в списки.
  const poses = $derived(RUST_LEVELS.flatMap(({ level, name }) =>
    MOOD_LIST.map(mood => ({ level, mood, label: moodName(mood) + " · " + name }))));
  let poseIndex = $state(0);
  const pose = $derived(poses[poseIndex]);
  let compare = $state(false);
  const BADGE_SIZES = [20, 28, 40, 56, 80, 120];

  const SIZES = [28, 40, 64, 96, 140];

  // --- Превью анимаций ---
  // Каждое превью — короткая сценка из шагов. Шаги идут по кругу.
  interface Step {
    mood: Mood;
    rust: number;
    /** Сколько миллисекунд длится шаг. */
    ms: number;
    /** Моргнуть в начале шага. */
    blink?: boolean;
  }

  interface Demo {
    title: string;
    text: string;
    steps: Step[];
  }

  const DEMOS: Demo[] = [
    {
      title: tr("Дышит и моргает", "Breathing and blinking"),
      text: tr("Спокойное состояние. Тело едва заметно оседает и расправляется, глаза иногда моргают.", "Rusty gently bobs up and down and blinks now and then."),
      steps: [{ mood: "idle", rust: 1, ms: 2600, blink: true }],
    },
    {
      title: tr("Радуется", "Celebrating"),
      text: tr("Правильный ответ. Приседает, подпрыгивает, гайка взлетает к головке и раскручивается.", "A correct answer makes Rusty jump and the nut spin up to his head."),
      steps: [
        { mood: "idle", rust: 1, ms: 1500 },
        { mood: "happy", rust: 1, ms: 2800 },
      ],
    },
    {
      title: tr("Удивляется", "Surprised"),
      text: tr("Неожиданный факт в уроке. Короткий подскок, глаза распахнуты, зрачки сужаются.", "A surprising fact makes Rusty jump and open his eyes wide."),
      steps: [
        { mood: "idle", rust: 1, ms: 1500 },
        { mood: "surprised", rust: 1, ms: 2000 },
      ],
    },
    {
      title: tr("Грустит", "Sad"),
      text: tr("Ошибка или пропущенный день. Голова клонится, веки домиком, гайка сползает вниз.", "After a mistake or a missed day, Rusty lowers his head and the nut slips down."),
      steps: [
        { mood: "idle", rust: 1, ms: 1500 },
        { mood: "sad", rust: 1, ms: 2800 },
      ],
    },
    {
      title: tr("Думает", "Thinking"),
      text: tr("Идёт проверка кода. Смотрит вверх, гайка медленно крутится, появляются точки-мысли.", "While checking code, Rusty looks up. His nut slowly turns as thought bubbles appear."),
      steps: [
        { mood: "idle", rust: 1, ms: 1300 },
        { mood: "thinking", rust: 1, ms: 4600 },
      ],
    },
    {
      title: tr("Засыпает", "Falling asleep"),
      text: tr("Поздний вечер или долгое бездействие. Глаза закрыты, голова набок, над ним плывут буквы z.", "Late at night or after a long pause, Rusty nods off."),
      steps: [
        { mood: "idle", rust: 1, ms: 1300 },
        { mood: "sleeping", rust: 1, ms: 5000 },
      ],
    },
    {
      title: tr("Блестит", "Shining"),
      text: tr("Серия дней без пропусков. Сталь отполирована, вокруг мерцают блёстки.", "Rusty shines and sparkles during a study streak."),
      steps: [{ mood: "idle", rust: 0, ms: 4000, blink: true }],
    },
    {
      title: tr("Ржавеет и очищается", "Rusting and cleaning up"),
      text: tr("Чем дольше пропуск, тем больше ржавчины. После занятия ржавчина сходит.", "Rust builds up between sessions and disappears after a lesson."),
      steps: [
        { mood: "idle", rust: 0, ms: 1500 },
        { mood: "idle", rust: 1, ms: 1100 },
        { mood: "idle", rust: 2, ms: 1100 },
        { mood: "sad", rust: 3, ms: 2400 },
        { mood: "happy", rust: 0, ms: 2600 },
      ],
    },
  ];

  // На каком шаге сейчас каждое превью.
  let stepIndex = $state(DEMOS.map(() => 0));
  // Сами маскоты из превью: нужны, чтобы попросить их моргнуть.
  let mascots: (Mascot | undefined)[] = $state([]);
  const timers: ReturnType<typeof setTimeout>[] = [];

  /** Запускает шаг k сценки i и назначает время следующего шага. */
  function run(i: number, k: number) {
    clearTimeout(timers[i]);
    stepIndex[i] = k;
    const step = DEMOS[i].steps[k];
    if (step.blink) mascots[i]?.blinkNow();
    timers[i] = setTimeout(() => run(i, (k + 1) % DEMOS[i].steps.length), step.ms);
  }

  /** Показывает сценку заново: короткая пауза в начальном состоянии, потом действие. */
  function replay(i: number) {
    clearTimeout(timers[i]);
    stepIndex[i] = 0;
    timers[i] = setTimeout(() => run(i, 1 % DEMOS[i].steps.length), 450);
  }

  onMount(() => {
    DEMOS.forEach((_, i) => run(i, 0));
    return () => timers.forEach(clearTimeout);
  });
</script>

<svelte:head>
  <title>{tr("Rusty — витрина маскота", "Rusty — mascot gallery")}</title>
</svelte:head>

<main>
  <header>
    <a class="back" href="/">{tr("← На главный экран", "← Home")}</a>
    <h1>Rusty</h1>
    <p class="lead">
      {tr("Маскот Rusty Bolt: стальной болт с гайкой. Он нарисован кодом, поэтому одинаково чётко выглядит в любом размере и умеет менять настроение и ржаветь.", "Meet Rusty, a steel bolt with a nut. Drawn with code, he stays sharp at any size, changes mood and gets rusty.")}
    </p>
  </header>

  <!-- Большой Rusty с ручным управлением -->
  <section class="stage">
    <div class="stage-figure">
      <Mascot {hat} {mood} {rust} {animated} size={270} />
    </div>

    <div class="controls">
      <h2>{tr("Настроение", "Mood")}</h2>
      <div class="chips">
        {#each MOOD_LIST as m (m)}
          <button type="button" class="chip" class:active={mood === m} onclick={() => (mood = m)}>
            {moodName(m)}
          </button>
        {/each}
      </div>

      <h2>{tr("Головной убор", "Hat")}</h2>
      <div class="chips">
        {#each hats as id}
          <button type="button" class="chip" class:active={hat === id} onclick={() => (hat = id)}>{hatName(id)}</button>
        {/each}
      </div>
      <h2>{tr("Ржавчина", "Rust")} · {rust.toFixed(1)}</h2>
      <input type="range" min="0" max="3" step="0.05" bind:value={rust} aria-label={tr("Уровень ржавчины", "Rust level")} />
      <div class="scale">
        <span>{tr("блестит", "shiny")}</span>
        <span>{tr("совсем ржавый", "very rusty")}</span>
      </div>

      <label class="check">
        <input type="checkbox" bind:checked={animated} />
        {tr("Анимация включена", "Animations on")}
      </label>
    </div>
  </section>

  <section>
    <button class="chip" type="button" aria-expanded={compare} onclick={() => compare = !compare}>
      {tr("Сравнить шапки", "Compare hats")} · {hats.length * poses.length} {tr("кадров", "frames")}
    </button>
    {#if compare}
      <div class="pose-controls">
        <button class="chip" type="button" aria-label={tr("Назад", "Previous")} onclick={() => poseIndex = (poseIndex + poses.length - 1) % poses.length}>←</button>
        <select bind:value={poseIndex} aria-label={tr("Настроение и ржавчина", "Mood and rust")}>
          {#each poses as item, i}
            <option value={i}>{i + 1}. {item.label}</option>
          {/each}
        </select>
        <button class="chip" type="button" aria-label={tr("Вперёд", "Next")} onclick={() => poseIndex = (poseIndex + 1) % poses.length}>→</button>
      </div>
      <div class="grid hats">
        {#each hats as id (id)}
          <button type="button" class="card" aria-pressed={hat === id} onclick={() => hat = id}>
            <Mascot hat={id} mood={pose.mood} rust={pose.level} animated={false} size={112} />
            <span>{hatName(id)}</span>
          </button>
        {/each}
      </div>
    {/if}
  </section>

  <!-- Все анимации -->
  <section>
    <h2>{tr("Анимации", "Animations")}</h2>
    <p class="hint">{hatName(hat)} · {tr("Выбери головной убор выше и нажми на карточку, чтобы повторить сценку.", "Pick a hat above and select a card to replay the scene.")}</p>
    <div class="grid demos">
      {#each DEMOS as demo, i (demo.title)}
        {@const step = demo.steps[stepIndex[i]]}
        <button type="button" class="card demo" onclick={() => replay(i)}>
          <span class="figure">
            <Mascot {hat} bind:this={mascots[i]} mood={step.mood} rust={step.rust} size={150} />
          </span>
          <span class="card-title">{demo.title}</span>
          <span class="card-text">{demo.text}</span>
        </button>
      {/each}
    </div>
  </section>

  <!-- Настроения -->
  <section>
    <h2>{tr("Настроения", "Moods")}</h2>
    <div class="grid moods">
      {#each MOOD_LIST as m (m)}
        <div class="card">
          <span class="figure"><Mascot {hat} mood={m} rust={1} size={132} /></span>
          <span class="card-title">{moodName(m)}</span>
        </div>
      {/each}
    </div>
  </section>

  <!-- Уровни ржавчины -->
  <section>
    <h2>{tr("Ржавчина", "Rust")}</h2>
    <p class="hint">{tr("Ржавчина показывает, как давно ученик занимался. Это напоминание, а не наказание: учиться она не мешает.", "Rust shows how long it has been since your last lesson. You can always keep learning.")}</p>
    <div class="grid rusts">
      {#each RUST_LEVELS as item (item.level)}
        <div class="card">
          <span class="figure"><Mascot {hat} mood={item.level === 3 ? "sad" : "idle"} rust={item.level} size={150} /></span>
          <span class="card-title">{item.level} · {item.name}</span>
          <span class="card-text">{item.text}</span>
        </div>
      {/each}
    </div>
  </section>

  <!-- Размеры -->
  <section>
    <h2>{tr("Размеры", "Sizes")}</h2>
    <div class="sizes">
      {#each SIZES as s (s)}
        <div class="size">
          <Mascot {hat} rust={1} size={s} animated={false} />
          <span class="card-text">{s} px</span>
        </div>
      {/each}
    </div>
  </section>

  <!-- Светлая и тёмная тема рядом -->
  <section>
    <h2>{tr("Светлая и тёмная тема", "Light and dark themes")}</h2>
    <div class="themes">
      {#each ["light", "dark"] as theme (theme)}
        <div class="theme" data-theme={theme}>
          <Mascot {hat} mood="happy" rust={0} size={120} />
          <Mascot {hat} mood="idle" rust={1} size={120} />
          <Mascot {hat} mood="sad" rust={3} size={120} />
        </div>
      {/each}
    </div>
  </section>

  <!-- Значки достижений -->
  <section>
    <h2>{tr("Значки достижений", "Achievement badges")}</h2>
    <p class="hint">
      {tr("Значок — головка болта, вид сверху, с клеймом достижения. Полученный — стальной с оранжевой эмалью, не полученный — плоский и серый.", "Each bolt head carries a different stamp. Earned badges are steel and orange, locked badges are gray.")}
    </p>
    <div class="grid badges">
      {#each BADGES as badge (badge.id)}
        <div class="card">
          <span class="pair">
            <Badge id={badge.id} size="5.5rem" />
            <Badge id={badge.id} earned={false} size="5.5rem" />
          </span>
          <span class="card-title">{badge.title}</span>
          <span class="card-text">{badge.id}</span>
        </div>
      {/each}
    </div>
  </section>

  <section>
    <h2>{tr("Значки: размеры и темы", "Badge sizes and themes")}</h2>
    <div class="themes">
      {#each ["light", "dark"] as theme (theme)}
        <div class="theme badge-theme" data-theme={theme}>
          {#each BADGE_SIZES as size (size)}
            <Badge id="first-lesson" size="{size}px" />
          {/each}
          {#each BADGE_SIZES as size (size)}
            <Badge id="streak-30" earned={false} size="{size}px" />
          {/each}
          <span class="row-of-badges">
            {#each BADGES as badge (badge.id)}
              <Badge id={badge.id} size="40px" />
            {/each}
          </span>
        </div>
      {/each}
    </div>
  </section>
</main>

<style>
  main {
    width: 100%;
    max-width: 1080px;
    /* На Android прокручиваем витрину между системными полосами. */
    max-height: calc(100dvh - var(--safe-top) - var(--safe-bottom) - var(--keyboard-height));
    overflow-y: auto;
    margin: 0 auto;
    padding: 28px 20px 72px;
    box-sizing: border-box;
  }

  header {
    margin-bottom: 24px;
  }

  .back {
    font-size: 0.875rem;
    color: var(--muted);
    text-decoration: none;
  }
  .back:hover {
    color: var(--accent);
  }

  h1 {
    margin: 12px 0 4px;
    font-size: 2.25rem;
    line-height: 1.15;
    letter-spacing: -0.02em;
  }

  .lead {
    margin: 0;
    max-width: 62ch;
    color: var(--muted);
  }

  section {
    margin-top: 44px;
  }

  h2 {
    margin: 0 0 12px;
    font-size: 1.125rem;
  }

  .hint {
    margin: -6px 0 16px;
    font-size: 0.9375rem;
    color: var(--muted);
  }

  /* Большой Rusty и пульт управления */
  .stage {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 24px;
    align-items: center;
    margin-top: 0;
    padding: 28px;
    border: 1px solid var(--line);
    border-radius: 24px;
    background: var(--panel);
  }

  .stage-figure {
    display: flex;
    justify-content: center;
    padding: 60px 0 4px;
  }

  .stage-figure :global(svg) { max-width: 100%; height: auto; }
  .pose-controls { display: flex; gap: 6px; margin: 16px 0; }
  .pose-controls select {
    min-width: 0;
    padding: 6px;
    border: 1px solid var(--line);
    border-radius: 12px;
    color: var(--text);
    background: var(--panel);
    font: inherit;
  }
  .hats { grid-template-columns: repeat(auto-fit, minmax(min(128px, 100%), 1fr)); }
  @media (min-width: 760px) {
    .hats { grid-template-columns: repeat(5, minmax(0, 1fr)); }
  }
  .hats .card { cursor: pointer; padding: 32px 6px 12px; font-size: .875rem; overflow-wrap: anywhere; }
  .hats .card[aria-pressed="true"] { border-color: var(--accent); background: var(--accent-soft); }

  .controls h2 {
    margin-top: 20px;
    font-size: 0.8125rem;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--muted);
  }
  .controls h2:first-child {
    margin-top: 0;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .chip {
    padding: 8px 14px;
    border: 1px solid var(--line);
    border-radius: 999px;
    background: var(--bg);
    color: var(--text);
    font: inherit;
    font-size: 0.9375rem;
    cursor: pointer;
  }
  .chip:hover {
    border-color: var(--accent);
  }
  .chip.active {
    border-color: var(--accent);
    background: var(--accent);
    color: #ffffff;
  }

  input[type="range"] {
    width: 100%;
    accent-color: var(--accent);
  }

  .scale {
    display: flex;
    justify-content: space-between;
    font-size: 0.8125rem;
    color: var(--muted);
  }

  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 20px;
    font-size: 0.9375rem;
  }
  .check input {
    accent-color: var(--accent);
  }

  /* Значки достижений */
  .badges {
    grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
  }

  .pair {
    display: flex;
    gap: 14px;
    margin-bottom: 8px;
  }

  .badge-theme {
    flex-wrap: wrap;
    align-items: center;
    gap: 14px;
  }

  .row-of-badges {
    flex-basis: 100%;
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 8px;
  }

  /* Сетки карточек */
  .grid {
    display: grid;
    gap: 14px;
  }
  .demos,
  .rusts {
    grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
  }
  .moods {
    grid-template-columns: repeat(auto-fill, minmax(176px, 1fr));
  }

  .card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 22px 16px 18px;
    border: 1px solid var(--line);
    border-radius: 18px;
    background: var(--bg);
    color: var(--text);
    font: inherit;
    text-align: center;
  }

  .demo {
    cursor: pointer;
    transition: border-color 0.15s;
  }
  .demo:hover {
    border-color: var(--accent);
  }

  .figure {
    display: block;
    padding-top: 24px;
  }

  .card-title {
    margin-top: 6px;
    font-weight: 600;
  }

  .card-text {
    font-size: 0.875rem;
    line-height: 1.4;
    color: var(--muted);
  }

  /* Размеры */
  .sizes {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 32px;
    padding: 24px;
    border: 1px solid var(--line);
    border-radius: 18px;
  }

  .size {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
  }

  /* Две темы рядом */
  .themes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
    gap: 14px;
  }

  .theme {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-evenly;
    padding: 36px 12px 24px;
    border: 1px solid var(--line);
    border-radius: 18px;
  }

  /* На узком экране пульт уходит под маскота. */
  @media (max-width: 640px) {
    .stage {
      grid-template-columns: minmax(0, 1fr);
      padding: 20px;
    }
  }
</style>
