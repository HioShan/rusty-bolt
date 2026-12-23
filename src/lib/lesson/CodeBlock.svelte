<script lang="ts">
  import { tr } from "$lib/language";
  // Блок кода в уроке: строки с номерами и раскраской.
  //
  // Умеет три вещи сверх простого показа:
  //   - подсветить нужные строки, приглушив остальные (highlight);
  //   - нарисовать на месте пропуска `___` то, что передано в gap, —
  //     так устроено упражнение «Заполни пропуск»;
  //   - показать под кодом, что программа напечатала или что ответил компилятор.
  import type { Snippet } from "svelte";
  import { slide } from "svelte/transition";
  import { GAP } from "./api";
  import CodeLine from "./CodeLine.svelte";
  import Terminal from "./Terminal.svelte";

  interface Props {
    code: string;
    /** Номера строк, которые надо подсветить. Счёт с единицы. */
    highlight?: number[];
    /** Что нарисовать на месте пропуска. */
    gap?: Snippet;
    /** Что программа печатает на экране. */
    output?: string | null;
    /** Что отвечает компилятор, если код не компилируется. */
    error?: string | null;
    /** Номера строк в ответе компилятора, которые надо подсветить. */
    errorHighlight?: number[];
  }

  let { code, highlight = [], gap, output = null, error = null, errorHighlight = [] }: Props = $props();

  /** Строка кода, готовая к показу. */
  interface Row {
    number: number;
    /** Подсвечена ли строка. */
    lit: boolean;
    /** Текст строки. Если в строке есть пропуск — то, что стоит до него. */
    before: string;
    hasGap: boolean;
    /** То, что стоит после пропуска. */
    after: string;
  }

  const rows: Row[] = $derived(
    code.split("\n").map((line, index) => {
      const at = gap ? line.indexOf(GAP) : -1;
      const hasGap = at !== -1;
      return {
        number: index + 1,
        lit: highlight.includes(index + 1),
        before: hasGap ? line.slice(0, at) : line,
        hasGap,
        after: hasGap ? line.slice(at + GAP.length) : "",
      };
    }),
  );

  /**
   * Когда панель под кодом полностью выехала, прокручивает экран так, чтобы её было видно.
   * Если панель выше экрана, видно будет её начало: сообщение компилятора читают с первой строки.
   */
  function showWhole(event: Event) {
    (event.currentTarget as HTMLElement).scrollIntoView({ block: "nearest", behavior: "smooth" });
  }

  // Есть ли подсветка. Если да, неподсвеченные строки приглушаются.
  const focused = $derived(highlight.length > 0);
  // Стоит ли что-нибудь под кодом. Тогда нижние углы блока не скругляются.
  const hasBelow = $derived(output !== null || error !== null);
</script>

<div class="example">
  <div class="code" class:focused class:open={hasBelow}>
    <div class="rows">
      {#each rows as row (row.number)}
        <div class="row" class:lit={row.lit}>
          <span class="number" aria-hidden="true">{row.number}</span>
          <!-- Всё в одну строку: внутри кода каждый пробел на счету. -->
          <code class="line"><CodeLine text={row.before} />{#if row.hasGap}{@render gap?.()}<CodeLine text={row.after} />{/if}</code>
        </div>
      {/each}
    </div>
  </div>

  {#if output !== null}
    <div transition:slide={{ duration: 260 }} onintroend={showWhole}>
      <Terminal label={tr("На экране", "Output")} text={output} attached />
    </div>
  {/if}
  {#if error !== null}
    <div transition:slide={{ duration: 260 }} onintroend={showWhole}>
      <Terminal label={tr("Ответ компилятора", "Compiler message")} text={error} highlight={errorHighlight} attached />
    </div>
  {/if}
</div>

<style>
  .code {
    border: 1px solid var(--line);
    border-radius: 0.875rem;
    background-color: var(--panel);
    /* Слишком длинная строка не ломает экран: блок прокручивается вбок. */
    overflow-x: auto;
  }

  .code.open {
    border-radius: 0.875rem 0.875rem 0 0;
    border-bottom: none;
  }

  /* Обёртка растягивается по самой длинной строке, чтобы подсветка шла во всю ширину. */
  .rows {
    display: inline-block;
    min-width: 100%;
    box-sizing: border-box;
    padding: 0.75rem 0;
  }

  .row {
    display: flex;
    align-items: baseline;
    padding-right: 1rem;
    /* Полоска слева у подсвеченной строки. У остальных она прозрачная. */
    border-left: 3px solid transparent;
    transition:
      opacity 200ms,
      background-color 200ms;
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

  .line {
    font-size: calc(0.9375rem * var(--code-scale));
    line-height: 1.75;
    white-space: pre;
  }

  .focused .row:not(.lit) {
    opacity: var(--unlit-opacity, 0.42);
  }

  .row.lit {
    background-color: var(--accent-soft);
    border-left-color: var(--accent);
  }
</style>
