<script lang="ts">
  import { tr } from "$lib/language";
  // Поле, в котором ученик пишет код сам.
  //
  // Устроено в два слоя. Снизу — раскрашенный код, тот же, что в обычном блоке
  // кода. Сверху — настоящее поле ввода с прозрачными буквами: в нём стоит
  // курсор и происходит набор. Буквы обоих слоёв стоят точно друг над другом,
  // поэтому кажется, что набираешь прямо в раскрашенном коде.
  //
  // Что поле делает за ученика:
  //   - Tab ставит отступ пробелами до ближайшей отметки в 4 пробела;
  //   - Enter начинает новую строку с тем же отступом, а после `{` — на шаг глубже;
  //   - `}` на пустой строке сдвигается на шаг назад.
  // Второе и третье — это «автоотступ», его можно выключить в настройках.
  // Скобки и кавычки само не закрывает: ученик должен набрать их своими руками.
  import { attach, builtinOn, detach, keyboard, keyboardShown, toggleBuiltin, type KeyTarget } from "$lib/keyboard/keyboard.svelte";
  import { settings } from "$lib/settings.svelte";
  import CodeLine from "./CodeLine.svelte";

  interface Props {
    /** Набранный код. */
    value: string;
    /** Заблокировано ли поле: например, пока на экране результат проверки. */
    disabled?: boolean;
    /** Подпись для программ чтения с экрана. */
    label?: string;
    /** Фразы из задания для ученика без русской раскладки. */
    words?: string[];
  }

  let { value = $bindable(), words = [], disabled = false, label = tr("Поле для кода", "Code editor") }: Props = $props();

  /** Один шаг отступа. В Rust принято четыре пробела. */
  const INDENT = 4;

  let area: HTMLTextAreaElement;
  // Рамка всего поля. Нужна, чтобы прокрутить экран к полю.
  let frame: HTMLDivElement;
  const lines = $derived(value.split("\n"));

  // Пока поле само меняет текст, оно не должно перехватывать собственные изменения.
  let busy = false;

  /** Вставляет текст на место курсора. Если что-то выделено, выделенное заменяется. */
  function insert(text: string) {
    area.focus({ preventScroll: true });
    busy = true;
    // execCommand меняет текст так, как это сделал бы человек с клавиатуры:
    // после него работает отмена по Ctrl+Z, а экран сам прокручивается к курсору.
    if (!document.execCommand("insertText", false, text)) {
      // Запасной путь, если такой команды нет.
      area.setRangeText(text, area.selectionStart, area.selectionEnd, "end");
      area.dispatchEvent(new Event("input", { bubbles: true }));
    }
    busy = false;
  }

  /** Текст текущей строки от её начала до курсора. */
  function lineBeforeCursor(): string {
    const before = area.value.slice(0, area.selectionStart);
    return before.slice(before.lastIndexOf("\n") + 1);
  }

  const hasSelection = () => area.selectionStart !== area.selectionEnd;
  const onlySpaces = (text: string) => text.length > 0 && text.trim() === "";

  function tab() {
    const column = hasSelection() ? 0 : lineBeforeCursor().length;
    insert(" ".repeat(INDENT - (column % INDENT)));
  }

  function enter() {
    // Автоотступ выключен: новая строка начинается с самого края.
    if (!settings.autoIndent) return insert("\n");
    const line = lineBeforeCursor();
    let indent = line.length - line.trimStart().length;
    // После открывающей скобки следующая строка — на шаг глубже.
    if (line.trimEnd().endsWith("{")) indent += INDENT;
    insert("\n" + " ".repeat(indent));
  }

  function backspace() {
    area.focus({ preventScroll: true });
    if (!hasSelection()) {
      const start = area.selectionStart;
      if (start === 0) return;
      const line = lineBeforeCursor();
      // В отступе стираем сразу весь шаг, а не по одному пробелу.
      const count = onlySpaces(line) ? ((line.length - 1) % INDENT) + 1 : 1;
      area.setSelectionRange(start - count, start);
    }
    insert("");
  }

  /** Обычный набор. Закрывающая скобка на пустой строке сдвигается на шаг назад. */
  function type(text: string) {
    const line = lineBeforeCursor();
    if (settings.autoIndent && text === "}" && !hasSelection() && onlySpaces(line) && line.length >= INDENT) {
      area.setSelectionRange(area.selectionStart - INDENT, area.selectionStart);
    }
    insert(text);
  }

  function move(step: -1 | 1) {
    area.focus({ preventScroll: true });
    // Если что-то выделено, курсор встаёт на край выделения.
    const from = step < 0 ? area.selectionStart : area.selectionEnd;
    const to = hasSelection() ? from : Math.max(0, Math.min(area.value.length, from + step));
    area.setSelectionRange(to, to);
  }

  /** Это поле получает встроенная клавиатура. */
  const target: KeyTarget = { insert: type, backspace, enter, tab, move };

  // Пока поле на экране и не заблокировано, клавиатура набирает в него.
  $effect(() => {
    if (disabled) return;
    attach(target);
    return () => detach(target);
  });

  // --- Набор с обычной клавиатуры -------------------------------------------

  function onKeyDown(event: KeyboardEvent) {
    if (event.key === "Tab" && !event.shiftKey && !event.ctrlKey && !event.altKey && !event.metaKey) {
      event.preventDefault();
      tab();
    } else if (event.key === "Escape") {
      // Выход из поля: Tab занят отступом, поэтому уйти с клавиатуры можно по Esc.
      area.blur();
    } else if (event.key === "Backspace" && !hasSelection() && onlySpaces(lineBeforeCursor())) {
      event.preventDefault();
      backspace();
    }
  }

  /** Срабатывает перед тем, как набранное попадёт в поле. Здесь подменяем Enter и `}`. */
  function onBeforeInput(event: InputEvent) {
    if (busy) return;
    if (event.inputType === "insertLineBreak" || event.inputType === "insertParagraph") {
      event.preventDefault();
      enter();
    } else if (event.inputType === "insertText" && event.data === "}") {
      event.preventDefault();
      type("}");
    }
  }

  const builtin = $derived(builtinOn());

  // Клавиатура занимает нижнюю половину экрана и может закрыть собой поле.
  // Когда она раскрылась, прокручиваем экран так, чтобы поле было видно целиком.
  $effect(() => {
    if (!keyboardShown()) return;
    const timer = setTimeout(() => frame.scrollIntoView({ block: "nearest", behavior: "smooth" }), 220);
    return () => clearTimeout(timer);
  });
</script>

<div class="editor" class:disabled bind:this={frame}>
  <!-- Номера строк. Стоят отдельно, чтобы не уезжать при прокрутке длинной строки вбок. -->
  <div class="numbers" aria-hidden="true">
    {#each lines as _, index (index)}
      <span>{index + 1}</span>
    {/each}
  </div>

  <div class="scroll">
    <div class="stack">
      <!-- Нижний слой: раскрашенный код. -->
      <div class="paint" aria-hidden="true">
        {#each lines as line, index (index)}
          <div class="line"><CodeLine text={line} /></div>
        {/each}
      </div>

      {#if value === ""}
        <span class="placeholder" aria-hidden="true">{tr("Пиши код здесь", "Write your code here")}</span>
      {/if}

      <!-- Верхний слой: поле ввода. inputmode="none" просит телефон не показывать
           свою клавиатуру, когда включена встроенная.
           Встроенная раскрывается по нажатию (click), а не по касанию: иначе она
           выскакивала бы, когда экран просто листают пальцем через это поле. -->
      <textarea
        bind:this={area}
        bind:value
        {disabled}
        aria-label={label}
        inputmode={builtin ? "none" : "text"}
        spellcheck="false"
        autocapitalize="off"
        autocomplete="off"
        wrap="off"
        onkeydown={onKeyDown}
        onbeforeinput={onBeforeInput}
        onfocus={() => (keyboard.open = true)}
        onclick={() => (keyboard.open = true)}
      ></textarea>
    </div>
  </div>

  {#if !disabled}
    <button
      type="button"
      class="toggle"
      class:on={builtin}
      aria-pressed={builtin}
      aria-label={tr("Клавиатура приложения", "In-app keyboard")}
      title={builtin ? tr("Клавиатура приложения включена", "In-app keyboard enabled") : tr("Включить клавиатуру приложения", "Enable the in-app keyboard")}
      onclick={toggleBuiltin}
    >
      <svg viewBox="0 0 24 24" style="width: 1.25rem; height: 1.25rem" aria-hidden="true">
        <rect x="2.5" y="6" style="width: 1.1875rem; height: 0.75rem" rx="2.5" />
        <path d="M6.5 10h.01M10 10h.01M14 10h.01M17.5 10h.01M6.5 13.5h.01M17.5 13.5h.01M9.5 14h5" />
      </svg>
    </button>
  {/if}
</div>

{#if words.length && !disabled}
  <div class="insert">
    {tr("Вставить в позицию курсора", "Insert at cursor")}
    {#each words as word}
      <button type="button" onmousedown={event => event.preventDefault()} onclick={() => insert(word)}>{word}</button>
    {/each}
  </div>
{/if}

<style>
  .insert {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: .6rem;
    color: var(--muted);
    font-size: .9rem;
  }
  .insert button {
    min-height: 2.75rem;
    border: 0;
    background: none;
    color: var(--accent);
    font: inherit;
    font-weight: 700;
    cursor: pointer;
    overflow-wrap: anywhere;
  }
  .editor {
    position: relative;
    display: flex;
    border: 1.5px solid var(--line);
    border-radius: 0.875rem;
    background-color: var(--panel);
    /* Размер и высота строки — как в обычном блоке кода. */
    font-family: var(--mono);
    font-variant-ligatures: none;
    font-size: calc(0.9375rem * var(--code-scale));
    line-height: 1.75;
    transition: border-color 140ms;
    /* Высота поля: не меньше шести строк. */
    --rows: 6;
  }

  .editor:focus-within {
    border-color: var(--accent);
  }

  .editor.disabled {
    opacity: 0.75;
  }

  .numbers {
    flex: none;
    display: flex;
    flex-direction: column;
    width: 2.4em;
    padding: 0.75rem 0.9em 0.75rem 3px;
    box-sizing: content-box;
    text-align: right;
    color: var(--muted);
    opacity: 0.7;
    user-select: none;
  }

  /* Номер набран мельче (0.8 от размера кода), но занимает строку той же высоты:
     1.75 / 0.8 = 2.1875. */
  .numbers span {
    display: block;
    font-size: 0.8em;
    line-height: 2.1875;
  }

  .scroll {
    flex: 1;
    min-width: 0;
    /* Слишком длинная строка не ломает экран: поле прокручивается вбок. */
    overflow-x: auto;
    border-radius: 0 0.875rem 0.875rem 0;
  }

  /* Оба слоя лежат в одной рамке. Её размер задаёт нижний слой. */
  .stack {
    position: relative;
    width: max-content;
    min-width: 100%;
    box-sizing: border-box;
  }

  .paint,
  textarea {
    box-sizing: border-box;
    margin: 0;
    /* Справа — место под кнопку клавиатуры. */
    padding: 0.75rem 3rem 0.75rem 0;
    font: inherit;
    letter-spacing: 0;
    white-space: pre;
    tab-size: 4;
  }

  .paint {
    min-height: calc(var(--rows) * 1.75em + 1.5rem);
  }

  .line {
    height: 1.75em;
  }

  /* В поле ввода ширина букв должна совпадать со слоем ввода до точки.
     Жирный и наклонный шрифт могут её менять, поэтому здесь они выключены. */
  .paint :global(span) {
    font-weight: inherit;
    font-style: normal;
  }

  textarea {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: none;
    outline: none;
    border-radius: 0;
    background: transparent;
    resize: none;
    overflow: hidden;
    /* Буквы прозрачные: видно раскрашенный слой под ними. Курсор — обычный. */
    color: transparent;
    caret-color: var(--text);
  }

  textarea::selection {
    background-color: color-mix(in srgb, var(--accent) 30%, transparent);
  }

  .placeholder {
    position: absolute;
    top: 0.75rem;
    left: 0;
    font-family: var(--font-text);
    color: var(--muted);
    opacity: 0.75;
    pointer-events: none;
  }

  /* Кнопка в углу: включает и выключает клавиатуру приложения. */
  .toggle {
    position: absolute;
    top: 0.4375rem;
    right: 0.4375rem;
    display: grid;
    place-items: center;
    width: 2.25rem;
    height: 2.125rem;
    padding: 0;
    border: 1.5px solid var(--line);
    border-radius: 0.5625rem;
    background-color: var(--bg);
    color: var(--muted);
    cursor: pointer;
    transition:
      color 140ms,
      border-color 140ms;
  }

  .toggle.on {
    color: var(--accent);
    border-color: var(--accent);
  }

  .toggle:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }

  .toggle svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
