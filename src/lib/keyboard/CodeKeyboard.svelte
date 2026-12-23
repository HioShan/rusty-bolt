<script lang="ts">
  import { tr } from "$lib/language";
  // Встроенная клавиатура для кода.
  //
  // На обычной клавиатуре телефона скобки, кавычки и точка с запятой спрятаны
  // на второй и третьей странице, а Tab нет вовсе. Здесь всё, что нужно для кода
  // на Rust, лежит на первой странице: два верхних ряда — значки, под ними буквы.
  //
  // Клавиатура ничего не знает о поле для кода: она берёт его из keyboard.svelte.ts.
  // Чтобы положить клавиатуру на экран, достаточно написать <CodeKeyboard />:
  // она сама появится, когда в поле для кода поставят курсор.
  import { slide } from "svelte/transition";
  import { lessMotion, settings } from "$lib/settings.svelte";
  import { activeTarget, keyboard, keyboardShown } from "./keyboard.svelte";

  /** Страница клавиатуры: латинские буквы, русские буквы, цифры и редкие значки. */
  type Page = "en" | "ru" | "num";

  let page = $state<Page>("en");
  // Заглавные буквы: 0 — выключены, 1 — на одну букву, 2 — включены, пока не выключат.
  let shift = $state<0 | 1 | 2>(0);
  // Какая клавиша сейчас нажата: она рисуется вдавленной.
  let pressed: string | null = $state(null);

  const letters = (row: string) => [...row];

  // Два ряда значков, которые в коде нужны постоянно. Они видны на всех страницах.
  const SYMBOLS = [letters("{}()[]<>\"'"), letters(";:,.!&=_-/")];

  // Три ряда, которые меняются от страницы к странице.
  const ROWS: Record<Page, string[][]> = {
    en: [letters("qwertyuiop"), letters("asdfghjkl"), letters("zxcvbnm")],
    // Русские буквы нужны для текста в кавычках: println!("Привет!");
    ru: [letters("йцукенгшщзхъ"), letters("фывапролджэё"), letters("ячсмитьбю")],
    // В третьем ряду — сочетания, которые в Rust всегда пишутся слитно.
    num: [letters("1234567890"), letters("+*%|#?@$^~"), ["`", "\\", "->", "=>", "::", ".."]],
  };

  const rows = $derived(ROWS[page]);
  const upper = $derived(shift > 0 && page !== "num");

  /** Буква или значок с клавиши уходит в поле для кода. */
  function type(text: string) {
    activeTarget()?.insert(upper ? text.toUpperCase() : text);
    if (shift === 1) shift = 0;
  }

  function nextShift() {
    shift = shift === 0 ? 1 : shift === 1 ? 2 : 0;
  }

  // Клавиши, которые повторяются, пока их держат: стирание и стрелки.
  let repeat: ReturnType<typeof setTimeout> | undefined;

  function hold(action: () => void) {
    action();
    // Сначала пауза, потом быстрый повтор — как на настоящей клавиатуре.
    repeat = setTimeout(function again() {
      action();
      repeat = setTimeout(again, 60);
    }, 400);
  }

  function release() {
    clearTimeout(repeat);
    pressed = null;
  }

  /**
   * Клавиша срабатывает в момент касания, а не когда палец отпустили: так быстрее.
   * preventDefault не даёт курсору уйти из поля для кода на саму клавишу.
   */
  function down(event: PointerEvent, id: string, action: () => void, repeating = false) {
    event.preventDefault();
    clearTimeout(repeat);
    pressed = id;
    if (repeating) hold(action);
    else action();
  }

  /** То же самое для мыши: нажатие на клавишу не забирает курсор из поля для кода. */
  function stay(event: MouseEvent) {
    event.preventDefault();
  }

  /**
   * Программы чтения с экрана нажимают клавиши не пальцем, а командой «нажать».
   * У такого нажатия нет касания, и в `detail` стоит ноль. Обычные нажатия уже
   * обработаны в `down`, второй раз их выполнять нельзя.
   */
  function byCommand(event: MouseEvent, action: () => void) {
    if (event.detail === 0) action();
  }
</script>

<!-- Палец могут отпустить и мимо клавиши, поэтому следим за всем окном. -->
<svelte:window onpointerup={release} onpointercancel={release} />

<!-- Одна клавиша. wide — во сколько раз она шире обычной. -->
{#snippet key(id: string, label: string, kind: string, action: () => void, repeating = false, wide = 1, name = label)}
  <button
    type="button"
    tabindex="-1"
    onmousedown={stay}
    class="key {kind}"
    class:pressed={pressed === id}
    style:flex-grow={wide}
    aria-label={name}
    data-label={label}
    onpointerdown={(event) => down(event, id, action, repeating)}
    onclick={(event) => byCommand(event, action)}
  >
    {label}
  </button>
{/snippet}

{#if keyboardShown()}
  <div
    class="keyboard look-{settings.keyboardLook}"
    class:big={settings.bigKeys}
    role="group"
    aria-label={tr("Клавиатура для кода", "Code keyboard")}
    transition:slide={{ duration: lessMotion() ? 0 : 180 }}
  >
    <button
      type="button"
      tabindex="-1"
      onmousedown={stay}
      class="hide"
      aria-label={tr("Спрятать клавиатуру", "Hide keyboard")}
      onpointerdown={(event) => down(event, "hide", () => (keyboard.open = false))}
      onclick={(event) => byCommand(event, () => (keyboard.open = false))}
    >
      <svg viewBox="0 0 24 24" style="width: 1.375rem; height: 0.875rem" aria-hidden="true"><path d="M5 9l7 6 7-6" /></svg>
    </button>

    {#each SYMBOLS as row, r (r)}
      <div class="row">
        {#each row as symbol (symbol)}
          {@render key(`s${r}${symbol}`, symbol, "symbol pop", () => activeTarget()?.insert(symbol))}
        {/each}
      </div>
    {/each}

    <div class="row">
      {#each rows[0] as letter (letter)}
        {@render key(`a${letter}`, upper ? letter.toUpperCase() : letter, "letter pop", () => type(letter))}
      {/each}
    </div>

    <!-- У латинских букв второй ряд короче: по краям остаётся место. -->
    <div class="row" class:inset={page === "en"}>
      {#each rows[1] as letter (letter)}
        {@render key(`b${letter}`, upper ? letter.toUpperCase() : letter, "letter pop", () => type(letter))}
      {/each}
    </div>

    <div class="row">
      {#if page !== "num"}
        <button
          type="button"
          tabindex="-1"
          onmousedown={stay}
          class="key control shift"
          class:pressed={pressed === "shift"}
          class:once={shift === 1}
          class:locked={shift === 2}
          style:flex-grow="1.5"
          aria-label={tr("Заглавные буквы", "Shift")}
          aria-pressed={shift > 0}
          onpointerdown={(event) => down(event, "shift", nextShift)}
          onclick={(event) => byCommand(event, nextShift)}
        >
          <svg viewBox="0 0 24 24" style="width: 1.25rem; height: 1.25rem" aria-hidden="true"><path d="M12 4l7.5 8.5h-4.5V20h-6v-7.5H4.5z" /></svg>
        </button>
      {/if}
      {#each rows[2] as letter (letter)}
        {@render key(`c${letter}`, upper ? letter.toUpperCase() : letter, letter.length > 1 ? "letter" : "letter pop", () => type(letter))}
      {/each}
      <button
        type="button"
        tabindex="-1"
        onmousedown={stay}
        class="key control"
        class:pressed={pressed === "back"}
        style:flex-grow="1.5"
        aria-label={tr("Стереть", "Backspace")}
        onpointerdown={(event) => down(event, "back", () => activeTarget()?.backspace(), true)}
        onclick={(event) => byCommand(event, () => activeTarget()?.backspace())}
      >
        <svg viewBox="0 0 24 24" style="width: 1.375rem; height: 1.25rem" aria-hidden="true">
          <path d="M9 5h10.5a1.5 1.5 0 0 1 1.5 1.5v11a1.5 1.5 0 0 1-1.5 1.5H9l-6-7z" />
          <path d="M12 9.5l5 5M17 9.5l-5 5" />
        </svg>
      </button>
    </div>

    <div class="row">
      {#if page === "num"}
        {@render key("abc", "ABC", "control", () => (page = "en"), false, 1.4, "Латинские буквы")}
      {:else}
        {@render key("num", "123", "control", () => (page = "num"), false, 1.4, "Цифры и значки")}
      {/if}
      {@render key("tab", "Tab", "control", () => activeTarget()?.tab(), false, 1.4, "Отступ")}
      {#if page === "ru"}
        {@render key("en", "ABC", "control", () => (page = "en"), false, 1.4, "Латинские буквы")}
      {:else}
        {@render key("ru", "АБВ", "control", () => (page = "ru"), false, 1.4, "Русские буквы")}
      {/if}
      {@render key("space", "", "letter space", () => activeTarget()?.insert(" "), true, 4, "Пробел")}
      {@render key("left", "←", "control", () => activeTarget()?.move(-1), true, 1.1, "Курсор влево")}
      {@render key("right", "→", "control", () => activeTarget()?.move(1), true, 1.1, "Курсор вправо")}
      <button
        type="button"
        tabindex="-1"
        onmousedown={stay}
        class="key enter"
        class:pressed={pressed === "enter"}
        style:flex-grow="1.6"
        aria-label={tr("Новая строка", "New line")}
        onpointerdown={(event) => down(event, "enter", () => activeTarget()?.enter())}
        onclick={(event) => byCommand(event, () => activeTarget()?.enter())}
      >
        <svg viewBox="0 0 24 24" style="width: 1.375rem; height: 1.25rem" aria-hidden="true"><path d="M19 5v7a2 2 0 0 1-2 2H6M10 9.5L5.5 14l4.5 4.5" /></svg>
      </button>
    </div>
  </div>
{/if}

<style>
  /* Цвета клавиатуры собраны в переменные: оформление меняется заменой этих значений. */
  .keyboard {
    --kb-bg: var(--panel);
    --kb-line: var(--line);
    --key-bg: var(--bg);
    --key-text: var(--text);
    --key-edge: var(--line);
    --sym-bg: var(--accent-soft);
    --sym-text: var(--accent-dark);
    --ctl-bg: var(--line);
    --ctl-text: var(--text);
    --key-h: 2.625rem;

    flex: none;
    box-sizing: border-box;
    width: 100%;
    /* Снизу — отступ под системную полоску телефона. */
    padding: 0 0.25rem calc(0.375rem + var(--safe-bottom));
    display: flex;
    flex-direction: column;
    gap: 0.3125rem;
    border-top: 1px solid var(--kb-line);
    background-color: var(--kb-bg);
    /* Жесты прокрутки и увеличения на клавиатуре не нужны: каждое касание — нажатие. */
    touch-action: none;
    user-select: none;
    -webkit-user-select: none;
  }

  /* В тёмной теме значки на клавишах светлее: тёмно-оранжевый на тёмном читается плохо. */
  :global([data-theme="dark"]) .keyboard {
    --sym-text: var(--code-macro);
  }

  /* Оформление «Терминал»: тёмная в обеих темах. */
  .keyboard.look-terminal {
    --kb-bg: #0c0d0e;
    --kb-line: #303030;
    --key-bg: #22262b;
    --key-text: #eef1f4;
    --key-edge: #0c0d0e;
    --sym-bg: #2e1f17;
    --sym-text: #f3a676;
    --ctl-bg: #17191c;
    --ctl-text: #93a0ae;
  }

  /* Оформление «Ржавая»: значки для кода на оранжевых клавишах. */
  .keyboard.look-rust {
    --sym-bg: var(--accent);
    --sym-text: var(--on-accent);
  }

  /* Полоска сверху: нажатие прячет клавиатуру. */
  .hide {
    display: grid;
    place-items: center;
    height: 1.25rem;
    margin: 0 -0.25rem -0.1875rem;
    padding: 0;
    border: none;
    background: none;
    color: var(--ctl-text);
    opacity: 0.55;
    cursor: pointer;
  }

  .row {
    display: flex;
    gap: 0.25rem;
  }

  .row.inset {
    padding: 0 5%;
  }

  .key {
    position: relative;
    flex: 1 1 0;
    min-width: 0;
    height: var(--key-h);
    padding: 0;
    display: grid;
    place-items: center;
    border: none;
    border-radius: 0.4375rem;
    background-color: var(--key-bg);
    color: var(--key-text);
    /* Тонкая кромка снизу: клавиша выглядит выпуклой. */
    box-shadow: 0 1px 0 var(--key-edge);
    font-family: var(--mono);
    font-variant-ligatures: none;
    font-size: 1.0625rem;
    line-height: 1;
    cursor: pointer;
    -webkit-tap-highlight-color: transparent;
  }

  .key.letter {
    font-family: inherit;
    font-size: 1.125rem;
  }

  .key.symbol {
    background-color: var(--sym-bg);
    color: var(--sym-text);
    font-weight: 600;
  }

  .key.control {
    background-color: var(--ctl-bg);
    color: var(--ctl-text);
    font-family: inherit;
    font-size: 0.8125rem;
    font-weight: 700;
  }

  .key.enter {
    background-color: var(--accent);
    color: var(--on-accent);
  }

  .key.pressed {
    filter: brightness(0.86);
    transform: translateY(1px);
    box-shadow: none;
  }

  /* Нажатая буква всплывает над пальцем: иначе её не видно под ним. */
  .key.pop.pressed::after {
    content: attr(data-label);
    position: absolute;
    z-index: 5;
    left: 50%;
    bottom: calc(100% + 0.375rem);
    transform: translateX(-50%);
    min-width: 2.75rem;
    height: 3.125rem;
    box-sizing: border-box;
    padding: 0 0.625rem;
    display: grid;
    place-items: center;
    border-radius: 0.625rem;
    background-color: var(--key-bg);
    color: var(--key-text);
    box-shadow:
      0 0 0 1px var(--kb-line),
      0 0.375rem 1rem rgb(0 0 0 / 0.28);
    font-size: 1.625rem;
    font-weight: 500;
    /* Сама клавиша затемнена фильтром, а всплывающая буква должна остаться яркой. */
    filter: brightness(1.163);
    pointer-events: none;
  }

  /* Заглавные на одну букву — оранжевая стрелка, включены надолго — оранжевая клавиша. */
  .shift.once {
    color: var(--accent);
  }
  .shift.locked {
    background-color: var(--accent);
    color: var(--on-accent);
  }

  .key svg,
  .hide svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.9;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  /* В широком окне клавиатура не растягивается на весь экран. */
  @media (min-width: 720px) {
    .keyboard {
      padding-left: calc(50% - 20rem);
      padding-right: calc(50% - 20rem);
    }
  }

  /* Настройка «Крупные клавиши»: клавиши выше. Стоит в конце файла, чтобы
     действовать при любой ширине экрана. */
  .keyboard.big {
    --key-h: 3.125rem;
  }
</style>
