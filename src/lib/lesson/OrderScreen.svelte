<script lang="ts">
  import { tr } from "$lib/language";
  // Упражнение «Собери код»: строки программы перемешаны, их надо поставить по порядку.
  // Нажал на строку внизу — она встала в программу следующей.
  // Нажал на строку в программе — она вернулась вниз.
  // Строку в программе можно ещё и перетащить на другое место: мышью — за
  // любое место строки, пальцем — за «ручку» из точек справа.
  import { flip } from "svelte/animate";
  import { slide } from "svelte/transition";
  import type { OrderScreen } from "./api";
  import CodeLine from "./CodeLine.svelte";
  import type { Progress } from "./progress";
  import Terminal from "./Terminal.svelte";

  interface Props {
    screen: OrderScreen;
    /** Что ученик уже сделал на этом экране. Хранится в экране урока. */
    progress: Progress;
  }

  let { screen, progress = $bindable() }: Props = $props();

  const solved = $derived(progress.verdict?.correct === true);
  // Пока на экране результат проверки, переставлять строки нельзя.
  const locked = $derived(progress.verdict !== null);
  // Что напечатала собранная программа. Известно только после верного ответа.
  const output = $derived(solved ? (progress.verdict?.output ?? null) : null);

  // Строки запоминаются по номерам, а не по тексту: в программе могут быть
  // две одинаковые строки, например две закрывающие скобки.
  // Номера строк, которые ещё не поставлены в программу.
  const rest = $derived(screen.lines.map((_, index) => index).filter((index) => !progress.picked.includes(index)));
  // Сколько мест в программе ещё пусто.
  const emptySlots = $derived(screen.lines.length - progress.picked.length);

  /** Когда панель с выводом полностью выехала, прокручивает экран так, чтобы её было видно. */
  function showWhole(event: Event) {
    (event.currentTarget as HTMLElement).scrollIntoView({ block: "nearest", behavior: "smooth" });
  }

  /** Ставит строку в конец программы. */
  function place(index: number) {
    progress.picked = [...progress.picked, index];
  }

  /** Возвращает строку из программы вниз. */
  function takeBack(index: number) {
    // Строку только что перетащили: это было не нажатие.
    if (justDragged) return;
    progress.picked = progress.picked.filter((picked) => picked !== index);
  }

  // --- Перетаскивание ---------------------------------------------------------

  /** Что известно о строке, которую сейчас тащат. */
  interface Drag {
    /** Номер строки. */
    index: number;
    /** Номер пальца или мыши: чужие движения не слушаем. */
    pointer: number;
    /** Где нажали, по вертикали. */
    startY: number;
    /** На каком месте в программе строка стояла, когда её взяли. */
    from: number;
    /** Высота одной строки программы в пикселях. */
    height: number;
    /** Сдвинули ли строку с места. Пока нет — это ещё может оказаться обычным нажатием. */
    moved: boolean;
  }

  let drag: Drag | null = null;
  // Номер строки, которую тащат. Пусто, если ничего не тащат.
  let dragged = $state<number | null>(null);
  // На сколько пикселей строка сдвинута от своего места: она едет за пальцем.
  let offset = $state(0);
  // Строку только что отпустили после перетаскивания. Браузер следом пришлёт
  // «нажатие» — по этой пометке мы его пропускаем.
  let justDragged = false;

  /** Нажали на строку в программе: запоминаем, откуда начали. */
  function grab(event: PointerEvent, index: number) {
    if (locked || event.button !== 0) return;
    // Пальцем строку тащат только за ручку: иначе экран нельзя было бы прокрутить,
    // проведя по программе.
    if (event.pointerType !== "mouse" && !(event.target as HTMLElement).closest(".grip")) return;
    const row = event.currentTarget as HTMLElement;
    // «Захват»: движения приходят этой строке, даже если палец с неё съехал.
    row.setPointerCapture(event.pointerId);
    drag = {
      index,
      pointer: event.pointerId,
      startY: event.clientY,
      from: progress.picked.indexOf(index),
      height: row.offsetHeight,
      moved: false,
    };
  }

  /** Палец или мышь движется: строка едет следом, а соседние уступают ей место. */
  function pull(event: PointerEvent) {
    if (!drag || event.pointerId !== drag.pointer) return;
    const delta = event.clientY - drag.startY;
    // Дрогнувший палец — ещё не перетаскивание.
    if (!drag.moved && Math.abs(delta) < 6) return;
    drag.moved = true;
    dragged = drag.index;

    // Строка не уезжает за первую и последнюю строки программы.
    const last = progress.picked.length - 1;
    const shift = Math.max(-drag.from * drag.height, Math.min((last - drag.from) * drag.height, delta));
    // На какое место строка встанет, если отпустить её сейчас.
    const target = drag.from + Math.round(shift / drag.height);
    if (target !== progress.picked.indexOf(drag.index)) {
      const index = drag.index;
      const next = progress.picked.filter((picked) => picked !== index);
      next.splice(target, 0, index);
      progress.picked = next;
    }
    // Строка уже стоит на новом месте, поэтому сдвиг считаем от него.
    offset = shift - (target - drag.from) * drag.height;
  }

  /** Строку отпустили: она остаётся там, куда её дотащили. */
  function drop(event: PointerEvent) {
    if (!drag || event.pointerId !== drag.pointer) return;
    if (drag.moved) {
      justDragged = true;
      setTimeout(() => (justDragged = false), 0);
    }
    drag = null;
    dragged = null;
    offset = 0;
  }
</script>

<article class="exercise">
  {#if progress.verdict?.misplaced}
    {@const line = progress.verdict.misplaced}
    <p role="status">{line === 1
      ? tr("Начни с первой строки. Что должно идти до остальных команд?", "Start with line 1. What needs to come before the other lines?")
      : tr(`До строки ${line} порядок верный. Найди, что должно идти сразу после строки ${line - 1}.`, `The order is correct up to line ${line - 1}. Which line should come next?`)}</p>
  {/if}
  <!-- Программа, которую собирает ученик. -->
  <div class="program" class:open={output !== null} class:wrong={locked && !solved}>
    <ol>
      {#each progress.picked as index, position (index)}
        <!-- Соседние строки плавно уступают место. Сама перетаскиваемая строка
             едет за пальцем, поэтому ей плавность не нужна. -->
        <li animate:flip={{ duration: dragged === index ? 0 : 180 }}>
          <button
            type="button"
            class="row placed"
            class:misplaced={progress.verdict?.misplaced === position + 1}
            class:dragged={dragged === index}
            style:transform={dragged === index ? `translateY(${offset}px)` : undefined}
            disabled={locked}
            aria-label={tr(`Строка ${position + 1}: ${screen.lines[index].trim()}. Нажми, чтобы убрать, или перетащи на другое место`, `Line ${position + 1}: ${screen.lines[index].trim()}. Press to remove or drag to reorder`)}
            onclick={() => takeBack(index)}
            onpointerdown={(event) => grab(event, index)}
            onpointermove={pull}
            onpointerup={drop}
            onpointercancel={drop}
          >
            <span class="number" aria-hidden="true">{position + 1}</span>
            <code class="line"><CodeLine text={screen.lines[index]} /></code>
            {#if !locked}
              <!-- Ручка: за неё строку тащат пальцем. -->
              <span class="grip" aria-hidden="true">
                <svg viewBox="0 0 16 24"><path d="M5 6h.01M11 6h.01M5 12h.01M11 12h.01M5 18h.01M11 18h.01" /></svg>
              </span>
            {/if}
          </button>
        </li>
      {/each}
      <!-- Пустые места показывают, сколько строк ещё надо поставить. -->
      {#each { length: emptySlots } as _, slot}
        <li class="row empty" aria-hidden="true">
          <span class="number">{progress.picked.length + slot + 1}</span>
          <span class="slot"></span>
        </li>
      {/each}
    </ol>
  </div>

  {#if output !== null}
    <div class="below" transition:slide={{ duration: 260 }} onintroend={showWhole}>
      <Terminal label={tr("На экране", "Output")} text={output} attached />
    </div>
  {/if}

  <!-- Строки, которые ещё не поставлены. -->
  {#if rest.length > 0}
    <div class="pool" role="group" aria-label={tr("Строки на выбор", "Available lines")}>
      {#each rest as index (index)}
        <button type="button" class="chip" disabled={locked} onclick={() => place(index)}>
          <code><CodeLine text={screen.lines[index].trim()} /></code>
        </button>
      {/each}
    </div>
  {/if}
</article>

<style>
  p { font-size: .95rem; margin: 0; }
  .program .row.misplaced {
    box-shadow: inset .24rem 0 var(--accent);
    background-color: color-mix(in srgb, var(--accent) 15%, transparent);
  }
  .exercise {
    display: flex;
    flex-direction: column;
    gap: 1.25rem;
  }

  .program {
    border: 1px solid var(--line);
    border-radius: 0.875rem;
    background-color: var(--panel);
    overflow-x: auto;
  }

  .program.open {
    border-radius: 0.875rem 0.875rem 0 0;
    border-bottom: none;
  }

  /* Панель с выводом стоит вплотную под программой. */
  .below {
    margin-top: -1.25rem;
  }

  ol {
    list-style: none;
    margin: 0;
    padding: 0.5rem 0;
    display: inline-block;
    min-width: 100%;
    box-sizing: border-box;
  }

  .row {
    display: flex;
    align-items: center;
    box-sizing: border-box;
    width: 100%;
    min-height: 2.75rem;
    padding: 0 1rem 0 3px;
  }

  button.row {
    border: none;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background-color 140ms;
  }

  /* Только для мыши. На телефоне «наведение» залипает после нажатия, и кнопка остаётся тёмной. */
  @media (hover: hover) {
    button.row:hover:not(:disabled) {
      background-color: var(--accent-soft);
    }
  }

  button.row:disabled {
    cursor: default;
  }

  /* Строка, которую тащат: приподнята над остальными. */
  button.row.dragged {
    position: relative;
    z-index: 1;
    background-color: var(--accent-soft);
    box-shadow: 0 0.25rem 0.75rem rgb(0 0 0 / 0.18);
    cursor: grabbing;
    transition: none;
  }

  .line {
    flex: 1;
  }

  /* Ручка для перетаскивания: шесть точек у правого края строки. */
  .grip {
    flex: none;
    display: grid;
    place-items: center;
    width: 2.25rem;
    height: 2.75rem;
    margin: 0 -0.625rem 0 0.5rem;
    color: var(--muted);
    cursor: grab;
    /* Палец на ручке тащит строку, а не прокручивает экран. */
    touch-action: none;
  }

  .grip svg {
    width: 0.875rem;
    height: 1.3125rem;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
    opacity: 0.7;
  }

  .number {
    flex: none;
    width: 2.4em;
    padding-right: 0.9em;
    text-align: right;
    font-family: var(--mono);
    font-size: calc(0.75rem * var(--code-scale));
    color: var(--muted);
    opacity: 0.7;
    user-select: none;
  }

  .line,
  .chip code {
    font-size: calc(0.9375rem * var(--code-scale));
    white-space: pre;
  }

  /* Пустое место в программе: пунктирная полоска. */
  .slot {
    flex: 1;
    height: 1.75rem;
    border: 1.5px dashed color-mix(in srgb, var(--muted) 45%, transparent);
    border-radius: 0.5rem;
  }

  /* Неверный порядок: строки бледнеют. */
  .program.wrong .line {
    opacity: 0.5;
  }

  .pool {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.625rem;
  }

  .chip {
    max-width: 100%;
    min-height: 2.75rem;
    padding: 0.5rem 1rem;
    border: 1.5px solid var(--line);
    border-radius: 0.75rem;
    background-color: var(--bg);
    color: var(--text);
    cursor: pointer;
    overflow-x: auto;
    transition: border-color 140ms;
  }

  @media (hover: hover) {
    .chip:hover:not(:disabled) {
      border-color: var(--muted);
    }
  }

  .chip:disabled {
    cursor: default;
  }
</style>
