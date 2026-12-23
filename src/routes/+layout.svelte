<script lang="ts">
  import { tr } from "$lib/language";
  import { checkAtStart } from "$lib/updates.svelte";
  // Рамка приложения: то, что остаётся на месте, пока меняются экраны.
  //
  //   - заставка: ржавый Rusty, девиз и кнопка «Начать». По нажатию Rusty
  //     очищается от ржавчины и уезжает на своё место, а вокруг появляется приложение;
  //   - компьютер (широкое окно): слева панель с Rusty, списком сезонов и
  //     уроков, внизу — настройки, тема и язык. Справа — текущий экран;
  //   - телефон (узкое окно): экран занимает всё место, внизу три раздела:
  //     «Главная», «Уроки», «Настройки». В уроке разделов нет: там кнопки урока;
  //   - Rusty. Он один на всё приложение и лежит поверх экранов;
  //   - клавиатура для кода.
  //
  // Сами экраны лежат в соседних папках и рисуются на месте {@render children()}.
  // Общее состояние (заставка, настроение Rusty, гнездо) — в src/lib/shell/shell.svelte.ts.
  import "../app.css";
  import { onMount, tick } from "svelte";
  import { page } from "$app/state";
  import { daysText, loadCourse } from "$lib/course.svelte";
  import CodeKeyboard from "$lib/keyboard/CodeKeyboard.svelte";
  import { keyboardShown } from "$lib/keyboard/keyboard.svelte";
  import type { Mood } from "$lib/mascot/moods";
  import { canWear } from "$lib/mascot/calendar";
  import Mascot from "$lib/mascot/Mascot.svelte";
  import { earnedCount, loadProgress, progress, refreshProgress } from "$lib/progress.svelte";
  import Icon, { type IconName } from "$lib/shell/Icon.svelte";
  import LessonTree from "$lib/shell/LessonTree.svelte";
  import { startSync } from "$lib/sync.svelte";
  import { zoomKey, settings, lessMotion } from "$lib/settings.svelte";
  import { resizeShell, begin, currentNest, nest, react, rustNow, shell } from "$lib/shell/shell.svelte";
  import LanguageMenu from "$lib/ui/LanguageMenu.svelte";
  import ThemeSwitch from "$lib/ui/ThemeSwitch.svelte";

  let { children } = $props();
  $effect(() => {
    void settings.zoom;
    resizeShell();
  });

  // Служебные экраны (адрес начинается с /dev) показываются без рамки.
  const bare = $derived(page.url.pathname.startsWith("/dev"));
  const inLesson = $derived(page.url.pathname.startsWith("/lesson/"));
  const typing = $derived(keyboardShown());
  // Нижняя панель с разделами есть только на телефоне. В уроке и при наборе кода её нет.
  const showTabs = $derived(!shell.wide && !inLesson && !typing);

  // Задание и ответ важнее жестов. Дремать Rusty может только вне урока.
  let resting = $state<Mood>("idle");
  $effect(() => {
    if (bare || inLesson || shell.phase !== "done" || shell.mood !== "idle" || lessMotion()) return;
    let timer: ReturnType<typeof setTimeout>;
    let lastAction = Date.now();

    function play() {
      const elapsed = Date.now() - lastAction;
      if (elapsed < 18000) {
        timer = setTimeout(play, 18000 - elapsed);
      } else if (elapsed < 60000) {
        resting = "adjust";
        timer = setTimeout(() => {
          resting = "idle";
          timer = setTimeout(play, Math.max(0, 60000 - (Date.now() - lastAction)));
        }, 1200);
      } else {
        resting = "yawn";
        timer = setTimeout(() => resting = "sleeping", 1700);
      }
    }

    function wake() {
      clearTimeout(timer);
      resting = "idle";
      lastAction = Date.now();
      if (!document.hidden) timer = setTimeout(play, 18000);
    }

    const events = ["pointerdown", "keydown", "wheel", "pointermove", "visibilitychange"];
    for (const name of events) document.addEventListener(name, wake, { passive: true });
    wake();
    return () => {
      clearTimeout(timer);
      resting = "idle";
      for (const name of events) document.removeEventListener(name, wake);
    };
  });

  const TABS: { href: string; name: string; english: string; icon: IconName }[] = [
    { href: "/", name: "Главная", english: "Home", icon: "home" },
    { href: "/lessons", name: "Уроки", english: "Lessons", icon: "lessons" },
    { href: "/achievements", name: "Успехи", english: "Progress", icon: "awards" },
    { href: "/settings", name: "Настройки", english: "Settings", icon: "settings" },
  ];

  // --- Rusty: один на всё приложение ------------------------------------------

  // Rusty нарисован один раз, крупным, и лежит поверх всего. Его место в
  // раскладке отмечено пустым блоком («гнездо»): мы измеряем, где это гнездо,
  // и уменьшаем Rusty до его размера. На заставке тот же Rusty стоит по центру.
  // Переезд из центра в угол — это плавная смена сдвига и масштаба.

  /**
   * В каком размере Rusty нарисован, в пикселях. Остальные размеры получаются
   * уменьшением: уменьшенный рисунок всегда остаётся чётким.
   */
  const BIG = 360;
  /** Ширина Rusty на заставке, в единицах rem: он растёт вместе с текстом. */
  const WELCOME_REM = 15;

  let app: HTMLDivElement | undefined = $state();
  // Гнездо: где оно стоит и какой ширины. Пока не измерено — null.
  let dock = $state<{ x: number; y: number; w: number } | null>(null);
  // Размеры приложения и размер шрифта страницы (сколько пикселей в одном rem).
  let size = $state({ w: 0, h: 0, rem: 16 });

  function measure() {
    const spot = currentNest();
    if (!app || !spot) {
      dock = null;
      return;
    }
    const whole = app.getBoundingClientRect();
    const box = spot.getBoundingClientRect();
    dock = { x: box.left - whole.left, y: box.top - whole.top, w: box.width };
    size = { w: whole.width, h: whole.height, rem: parseFloat(getComputedStyle(document.documentElement).fontSize) };
  }

  // Rusty на заставке: ширина и левый верхний угол.
  const welcome = $derived.by(() => {
    const w = Math.min(BIG, WELCOME_REM * size.rem, size.w * 0.55, size.h * 0.3);
    return { w, x: size.w / 2 - w / 2, y: Math.max(24, size.h * 0.34 - (w * 1.25) / 2) };
  });

  const onWelcome = $derived(shell.phase === "welcome" || shell.phase === "cleaning");

  // Сдвиг и масштаб Rusty относительно гнезда.
  const flight = $derived.by(() => {
    if (!dock) return "";
    if (onWelcome) {
      return `translate(${welcome.x - dock.x}px, ${welcome.y - dock.y}px) scale(${welcome.w / BIG})`;
    }
    return `scale(${dock.w / BIG})`;
  });

  // Следит за размерами окна и гнезда: изменились — измеряем заново.
  let watcher: ResizeObserver | undefined;

  onMount(() => {
    checkAtStart();
    loadCourse();
    let stopSync = () => {};
    let mounted = true;
    loadProgress().then(() => { if (mounted) stopSync = startSync(); });
    watcher = new ResizeObserver(measure);
    if (app) watcher.observe(app);
    // Приложение могли оставить открытым на ночь. Когда к нему возвращаются,
    // спрашиваем прогресс заново: день мог смениться, а с ним серия и ржавчина.
    const wake = () => {
      if (document.visibilityState === "visible") refreshProgress();
    };
    document.addEventListener("visibilitychange", wake);
    return () => {
      mounted = false;
      stopSync();
      watcher?.disconnect();
      document.removeEventListener("visibilitychange", wake);
    };
  });

  // Rusty выглядит так, как заслужил: ржавчина зависит от того, давно ли были
  // занятия. Только на заставке он всегда совсем ржавый — пока не нажмут «Начать».
  $effect(() => {
    const earned = rustNow();
    if (shell.phase !== "welcome") shell.rust = earned;
  });

  // Гнездо сменилось (открыли другой экран, окно стало широким или узким) —
  // начинаем следить за новым. Размер гнезда меняется, например, от настройки
  // «Размер текста».
  $effect(() => {
    const spot = currentNest();
    if (!spot || !watcher) return;
    watcher.observe(spot);
    return () => watcher?.unobserve(spot);
  });

  // Экран сменился или открылась клавиатура — гнездо могло переехать. Ждём,
  // пока экран перестроится (tick), и измеряем заново.
  $effect(() => {
    void [currentNest(), page.url.pathname, shell.wide, typing, bare];
    tick().then(measure);
  });
</script>

<svelte:window onkeydown={zoomKey} />

{#if bare}
  {@render children()}
{:else}
  <div class="app" class:wide={shell.wide} class:shown={shell.phase === "moving" || shell.phase === "done"} bind:this={app}>
    {#if shell.wide}
      <!-- Компьютер: боковая панель. -->
      <aside class="side reveal">
        <button type="button" class="nest" use:nest aria-label={tr("Rusty. Нажми, чтобы он обрадовался", "Tap to cheer Rusty up")} onclick={() => react("happy")}></button>
        <a class="brand" href="/">Rusty Bolt</a>
        <!-- Серия дней и достижения одной строкой. Ведёт на экран «Успехи». -->
        <a class="stats" class:on={page.url.pathname === "/achievements"} href="/achievements" aria-label={tr("Успехи", "Progress")}>
          <span class="stat">
            <Icon name="awards" size="1.125rem" />
            <!-- Пока серии нет, вместо «0 дней подряд» стоит просто название экрана. -->
            {progress.view.streak.current > 0 ? daysText(progress.view.streak.current) + tr(" подряд", " in a row") : tr("Успехи", "Progress")}
          </span>
          <span class="stat muted">{earnedCount()} {tr("из", "of")} {progress.view.achievements.length}</span>
        </a>
        <nav class="side-scroll" aria-label={tr("Уроки", "Lessons")}>
          <a class="map-link" href="/lessons?tab=map">{tr("Карта тем →", "Topic map →")}</a>
          <LessonTree compact />
        </nav>
        <a class="sync-link" href="/settings?tab=sync"><Icon name="sync" size="1.1rem" />{tr("Синхронизация", "Sync")}</a>
        <div class="side-tools">
          <a class="tool" class:on={page.url.pathname === "/settings"} href="/settings">
            <Icon name="settings" />
            <span>{tr("Настройки", "Settings")}</span>
          </a>
          <ThemeSwitch single />
          <LanguageMenu up compact />
        </div>
      </aside>
    {/if}

    <div class="stage">
      {@render children()}

      <!-- Клавиатура для кода. Сама появляется, когда в поле для кода ставят курсор. -->
      <CodeKeyboard />

      {#if showTabs}
        <nav class="tabs reveal" style="--i: 4" aria-label={tr("Разделы", "Sections")}>
          {#each TABS as tab (tab.href)}
            {@const on = page.url.pathname === tab.href}
            <a href={tab.href} class:on aria-current={on ? "page" : undefined}>
              <Icon name={tab.icon} />
              <span>{tr(tab.name, tab.english)}</span>
            </a>
          {/each}
        </nav>
      {/if}
    </div>

    <!-- Заставка. Лежит поверх приложения и растворяется, когда Rusty уезжает в угол. -->
    {#if shell.phase !== "done"}
      <div class="welcome" class:leaving={shell.phase === "moving"}>
        <div class="welcome-text" style="top: {welcome.y + welcome.w * 1.25 + 4}px">
          <h1>Rusty Bolt</h1>
          <p>{tr("Перепиши свою жизнь на Rust", "Rewrite your life in Rust")}</p>
          <button type="button" class="main-button" disabled={shell.phase !== "welcome"} onclick={begin}>{tr("Начать", "Start")}</button>
        </div>
      </div>
    {/if}

    <!-- Rusty. Стоит в «гнезде», а на заставке сдвинут в центр и увеличен. -->
    {#if dock}
      <div
        class="rusty"
        class:flying={shell.phase === "moving"}
        style="left: {dock.x}px; top: {dock.y}px; width: {dock.w}px; height: {dock.w * 1.25}px"
      >
        <div class="fly" style:transform={flight}>
          <Mascot everyday={canWear(settings.outfit, progress.view.achievements) ? settings.outfit : "none"} mood={shell.mood === "idle" ? resting : shell.mood} rust={shell.rust} size={BIG} />
          {#if shell.glints}
            <!-- Блёстки: вспыхивают вокруг Rusty, пока с него сходит ржавчина. -->
            <!-- Места блёсток заданы в долях от ширины и высоты рисунка. -->
            {#each [[0.08, 0.22], [0.89, 0.16], [0.14, 0.69], [0.93, 0.62], [0.49, 0.03], [0.68, 0.86]] as [x, y], index (index)}
              <svg class="glint" viewBox="-12 -12 24 24" style="left: {x * 100}%; top: {y * 100}%; animation-delay: {index * 110}ms" aria-hidden="true">
                <path d="M0,-11 Q1.8,-1.8 11,0 Q1.8,1.8 0,11 Q-1.8,1.8 -11,0 Q-1.8,-1.8 0,-11 Z" />
              </svg>
            {/each}
          {/if}
        </div>
      </div>
    {/if}
  </div>
{/if}

<style>
  /* Приложение занимает всё окно. Прокручивается не окно, а середина экрана. */
  .app {
    position: fixed;
    inset: 0;
    /* Когда открыта клавиатура телефона, приложение заканчивается над ней. */
    bottom: var(--keyboard-height);
    display: flex;
    flex-direction: column;
    background-color: var(--bg);
    /* Отступы под системные полосы телефона. Нижний делает тот, кто стоит последним:
       панель разделов, кнопки урока или клавиатура. */
    padding: var(--safe-top) var(--safe-right) 0 var(--safe-left);
    overflow: hidden;
  }

  .app.wide {
    flex-direction: row;
  }

  /* --- Rusty --------------------------------------------------------------- */

  .rusty {
    position: absolute;
    z-index: 40;
    /* Нажатия проходят сквозь рисунок к гнезду под ним: гнездо — это кнопка. */
    pointer-events: none;
    /* Если гнездо переехало (например, открыли урок), Rusty переезжает плавно. */
    transition:
      left 260ms ease,
      top 260ms ease;
  }

  :global([data-calm="yes"]) .rusty {
    transition: none;
  }

  .fly {
    position: absolute;
    left: 0;
    top: 0;
    /* Размер рисунка до уменьшения: ширина BIG, высота в 1,25 раза больше. */
    width: 360px;
    height: 450px;
    transform-origin: 0 0;
  }

  /* Переезд из центра в угол. */
  .rusty.flying .fly {
    transition: transform 900ms cubic-bezier(0.65, 0, 0.2, 1);
  }

  .glint {
    position: absolute;
    width: 42px;
    height: 42px;
    margin: -21px 0 0 -21px;
    fill: var(--accent);
    stroke: none;
    opacity: 0;
    animation: glint 760ms ease-out both;
  }

  @keyframes glint {
    0% {
      opacity: 0;
      transform: scale(0.2) rotate(-30deg);
    }
    40% {
      opacity: 1;
      transform: scale(1.15) rotate(0deg);
    }
    100% {
      opacity: 0;
      transform: scale(0.5) rotate(25deg);
    }
  }

  /* --- Заставка ------------------------------------------------------------ */

  .welcome {
    position: absolute;
    inset: 0;
    z-index: 30;
    background-color: var(--bg);
    transition: opacity 500ms ease;
  }

  .welcome.leaving {
    opacity: 0;
    pointer-events: none;
  }

  .welcome-text {
    position: absolute;
    left: 0;
    right: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 0 1.5rem;
    text-align: center;
    transition:
      opacity 260ms ease,
      transform 260ms ease;
  }

  .welcome.leaving .welcome-text {
    opacity: 0;
    transform: translateY(10px);
  }

  .welcome h1 {
    margin: 0;
    font-size: 2.125rem;
    letter-spacing: -0.01em;
  }

  .welcome p {
    margin: 0.25rem 0 0;
    color: var(--muted);
    font-size: 1.0625rem;
  }

  .welcome .main-button {
    flex: none;
    width: min(100%, 17.5rem);
    margin-top: 1.75rem;
  }

  /* Пока Rusty очищается, кнопка уже не нажимается, но серой не становится. */
  .welcome .main-button:disabled {
    background-color: var(--accent);
    color: var(--on-accent);
  }

  /* --- Боковая панель компьютера ------------------------------------------- */

  .side {
    flex: none;
    box-sizing: border-box;
    width: 17.5rem;
    display: flex;
    flex-direction: column;
    padding: 1.125rem 0.75rem 0.75rem;
    border-right: 1px solid var(--line);
    background-color: var(--panel);
  }

  /* Пустое место, куда встаёт Rusty. Это кнопка: нажмёшь — он обрадуется. */
  .nest {
    flex: none;
    align-self: center;
    width: 8.5rem;
    /* Часть свободного места под тенью оставляем сверху для прыжка в шапке. */
    margin-top: 1.25rem;
    height: 9.375rem;
    padding: 0;
    border: none;
    background: none;
    cursor: pointer;
  }

  .brand {
    align-self: center;
    margin: 0.375rem 0 0.625rem;
    padding: 0.125rem 0.5rem;
    color: var(--text);
    font-size: 1.0625rem;
    font-weight: 800;
    text-decoration: none;
  }

  /* Серия дней и достижения под названием. */
  .stats {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    margin: 0 0.125rem 0.625rem;
    padding: 0.4375rem 0.625rem;
    border: 1.5px solid var(--line);
    border-radius: 0.75rem;
    background-color: var(--bg);
    color: var(--text);
    font-size: 0.875rem;
    font-weight: 700;
    text-decoration: none;
    transition: border-color 140ms;
  }

  .stats.on {
    border-color: var(--accent);
  }

  .stat {
    display: flex;
    align-items: center;
    gap: 0.375rem;
  }

  .stat :global(svg) {
    color: var(--accent);
  }

  .stat.muted {
    font-weight: 600;
    color: var(--muted);
  }

  @media (hover: hover) {
    .stats:hover {
      border-color: var(--muted);
    }
    .stats.on:hover {
      border-color: var(--accent);
    }
  }

  .side-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 0.875rem 0.125rem;
    border-top: 1px solid var(--line);
    border-bottom: 1px solid var(--line);
  }

  .map-link { margin-bottom: .6rem; }
  .map-link, .sync-link {
    display: flex;
    align-items: center;
    gap: .55rem;
    padding: .65rem .625rem 0;
    color: var(--text);
    font-size: .9rem;
    text-decoration: none;
    font-weight: 600;
  }
  .map-link:hover, .sync-link:hover { color: var(--accent); }

  .side-tools {
    flex: none;
    display: flex;
    align-items: center;
    gap: 0.375rem;
    padding-top: 0.75rem;
  }

  .tool {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 0.5rem;
    box-sizing: border-box;
    height: 2.6875rem;
    padding: 0 0.625rem;
    border: 1.5px solid transparent;
    border-radius: 0.75rem;
    color: var(--text);
    font-size: 0.9375rem;
    font-weight: 600;
    text-decoration: none;
  }

  .tool.on {
    border-color: var(--line);
    background-color: var(--bg);
    color: var(--accent);
  }

  @media (hover: hover) {
    .tool:hover {
      background-color: var(--bg);
    }
  }

  /* --- Правая часть: всё, кроме боковой панели ----------------------------- */

  .stage {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }

  /* --- Нижняя панель телефона ---------------------------------------------- */

  .tabs {
    flex: none;
    display: flex;
    padding: 0.25rem 0.5rem calc(0.25rem + var(--safe-bottom));
    border-top: 1px solid var(--line);
    background-color: var(--bg);
  }

  .tabs a {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.125rem;
    min-height: 3.25rem;
    box-sizing: border-box;
    padding: 0.375rem 0 0.25rem;
    border-radius: 0.75rem;
    color: var(--muted);
    font-size: 0.6875rem;
    font-weight: 700;
    text-decoration: none;
    transition: color 140ms;
    -webkit-tap-highlight-color: transparent;
  }

  .tabs a.on {
    color: var(--accent);
  }
</style>
