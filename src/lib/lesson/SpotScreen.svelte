<script lang="ts">
  import { tr } from "$lib/language";
  // Упражнение «Найди ошибку». На экране программа, в которой одна ошибка.
  // Ученик нажимает на строку, на которую, по его мнению, укажет компилятор.
  //
  // Какая строка верная, этот экран не знает: ответ проверяет Rust по кнопке
  // «Проверить» на экране урока. После верного ответа под кодом появляется
  // настоящий ответ компилятора.
  import { slide } from "svelte/transition";
  import type { SpotScreen } from "./api";
  import CodeLine from "./CodeLine.svelte";
  import type { Progress } from "./progress";
  import Terminal from "./Terminal.svelte";

  interface Props {
    screen: SpotScreen;
    /** Что ученик уже сделал на этом экране. Хранится в экране урока. */
    progress: Progress;
  }

  let { screen, progress = $bindable() }: Props = $props();

  const lines = $derived(screen.code.split("\n"));
  // Ответ проверен и верен.
  const solved = $derived(progress.verdict?.correct === true);
  // Пока на экране результат проверки, менять выбор нельзя.
  const locked = $derived(progress.verdict !== null);
  // Настоящий ответ компилятора приходит только с верным ответом.
  const error = $derived(solved ? (progress.verdict?.error ?? null) : null);

  /** Когда ответ компилятора выехал, прокручивает экран так, чтобы его было видно. */
  function showWhole(event: Event) {
    (event.currentTarget as HTMLElement).scrollIntoView({ block: "nearest", behavior: "smooth" });
  }
</script>

<article class="exercise">
  <div class="code" class:open={error !== null} role="radiogroup" aria-label={tr("Строки программы", "Program lines")}>
    {#each lines as line, index (index)}
      {@const number = index + 1}
      {@const picked = progress.option === number}
      {@const rejected = progress.rejected.includes(number)}
      <button
        type="button"
        role="radio"
        aria-checked={picked}
        aria-label={`${tr("Строка", "Line")} ${number}: ${line.trim() || tr("пустая", "blank")}`}
        class="row"
        class:picked
        class:right={picked && solved}
        class:wrong={picked && locked && !solved}
        class:rejected
        disabled={locked || rejected}
        onclick={() => (progress.option = number)}
      >
        <span class="number" aria-hidden="true">{number}</span>
        <!-- Всё в одну строку: внутри кода каждый пробел на счету. -->
        <code class="line"><CodeLine text={line} /></code>
        <!-- Значок справа: галочка у верной строки, крестик у неверной. -->
        <span class="sign" aria-hidden="true">
          {#if picked && solved}
            <svg viewBox="0 0 24 24"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>
          {:else if rejected || (picked && locked)}
            <svg viewBox="0 0 24 24"><path d="M7 7l10 10M17 7L7 17" /></svg>
          {/if}
        </span>
      </button>
    {/each}
  </div>

  {#if error !== null}
    <div transition:slide={{ duration: 260 }} onintroend={showWhole}>
      <Terminal label={tr("Ответ компилятора", "Compiler output")} text={error} attached />
    </div>
  {/if}

  {#if !locked}
    <p class="tip">{tr("Нажми на строку, а потом — «Проверить».", "Select a line, then choose Check.")}</p>
  {/if}
</article>

<style>
  .exercise {
    display: flex;
    flex-direction: column;
  }

  .code {
    display: flex;
    flex-direction: column;
    padding: 0.5rem 0;
    border: 1px solid var(--line);
    border-radius: 0.875rem;
    background-color: var(--panel);
    /* Слишком длинная строка не ломает экран: блок прокручивается вбок. */
    overflow-x: auto;
  }

  /* Под кодом стоит ответ компилятора: нижние углы не скругляются. */
  .code.open {
    border-radius: 0.875rem 0.875rem 0 0;
    border-bottom: none;
  }

  /* Строка программы — кнопка во всю ширину блока. */
  .row {
    display: flex;
    align-items: center;
    min-width: max-content;
    min-height: 2.75rem;
    padding: 0 0.75rem 0 0;
    border: none;
    /* Полоска слева у выбранной строки. У остальных она прозрачная. */
    border-left: 3px solid transparent;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition:
      background-color 140ms,
      opacity 140ms;
    -webkit-tap-highlight-color: transparent;
  }

  .row:disabled {
    cursor: default;
  }

  /* Только для мыши. На телефоне «наведение» залипает после нажатия. */
  @media (hover: hover) {
    .row:hover:not(:disabled) {
      background-color: color-mix(in srgb, var(--muted) 12%, transparent);
    }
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
  }

  .line {
    flex: 1;
    font-size: calc(0.9375rem * var(--code-scale));
    line-height: 1.75;
    white-space: pre;
  }

  .sign {
    flex: none;
    display: flex;
    width: 1.375rem;
    height: 1.375rem;
    margin-left: 0.75rem;
  }

  .sign svg {
    width: 100%;
    height: 100%;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  /* Выбранная строка: оранжевая полоска и фон, как у подсвеченной строки в объяснении. */
  .row.picked {
    background-color: var(--accent-soft);
    border-left-color: var(--accent);
  }

  .row.right .sign {
    color: var(--accent);
  }

  /* Неверная строка — и только что проверенная, и отвергнутая раньше — серая. */
  .row.wrong,
  .row.rejected {
    background: none;
    border-left-color: var(--muted);
  }

  .row.wrong .sign,
  .row.rejected .sign {
    color: var(--muted);
  }

  .row.rejected {
    opacity: 0.55;
  }

  .tip {
    margin: 0.625rem 0 0;
    font-size: 0.8125rem;
    color: var(--muted);
  }
</style>
