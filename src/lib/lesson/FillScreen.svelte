<script lang="ts">
  import { tr } from "$lib/language";
  // Упражнение «Заполни пропуск»: в коде есть пустое место, под кодом — слова на выбор.
  // Нажал на слово — оно встало в пропуск. Нажал на пропуск — слово вернулось обратно.
  import type { FillScreen } from "./api";
  import CodeBlock from "./CodeBlock.svelte";
  import type { Progress } from "./progress";

  interface Props {
    screen: FillScreen;
    /** Что ученик уже сделал на этом экране. Хранится в экране урока. */
    progress: Progress;
  }

  let { screen, progress = $bindable() }: Props = $props();

  // Что стоит в пустом пропуске: неразрывный пробел. С пустотой внутри рамка
  // пропуска встала бы выше строки, а с пробелом стоит ровно, как обычное слово.
  const NO_WORD = "\u00a0";

  const solved = $derived(progress.verdict?.correct === true);
  // Пока на экране результат проверки, менять выбор нельзя.
  const locked = $derived(progress.verdict !== null);
  // Что напечатала собранная программа. Известно только после верного ответа.
  const output = $derived(solved ? (progress.verdict?.output ?? null) : null);
</script>

<article class="exercise">
  <CodeBlock code={screen.code} {output}>
    <!-- Это рисуется внутри кода на месте значка ___ -->
    {#snippet gap()}
      <button
        type="button"
        class="gap"
        class:filled={progress.word !== null}
        class:right={solved}
        class:wrong={locked && !solved}
        disabled={locked || progress.word === null}
        aria-label={progress.word === null ? tr("Пропуск. Выбери слово ниже", "Gap. Choose a word below") : tr(`В пропуске слово ${progress.word}. Нажми, чтобы убрать`, `Selected word: ${progress.word}. Press to remove`)}
        onclick={() => (progress.word = null)}>{progress.word ?? NO_WORD}</button
      >
    {/snippet}
  </CodeBlock>

  <div class="words" role="group" aria-label={tr("Слова на выбор", "Available words")}>
    {#each screen.options as word (word)}
      <button
        type="button"
        class="word mono"
        class:used={progress.word === word}
        disabled={locked || progress.word === word}
        onclick={() => (progress.word = word)}
      >
        {word}
      </button>
    {/each}
  </div>
</article>

<style>
  .exercise {
    display: flex;
    flex-direction: column;
    gap: 1.25rem;
  }

  /* Пропуск внутри строки кода. Пока он пуст — это пунктирная рамка. */
  .gap {
    display: inline-block;
    box-sizing: border-box;
    min-width: 5.5ch;
    height: 1.55em;
    margin: 0 1px;
    padding: 0 0.4em;
    border: 1.5px dashed var(--muted);
    border-radius: 0.4375rem;
    background-color: var(--bg);
    color: var(--accent);
    font: inherit;
    font-weight: 700;
    line-height: 1.3;
    vertical-align: baseline;
    cursor: pointer;
    transition:
      border-color 140ms,
      background-color 140ms;
  }

  .gap:disabled {
    cursor: default;
  }

  .gap.filled {
    border-style: solid;
    border-color: var(--accent);
    background-color: var(--accent-soft);
  }

  /* Верное слово: залито оранжевым. */
  .gap.right {
    background-color: var(--accent);
    color: var(--on-accent);
  }

  /* Неверное слово: серое и зачёркнутое. */
  .gap.wrong {
    border-color: var(--muted);
    background-color: var(--panel);
    color: var(--muted);
    text-decoration: line-through;
  }

  .words {
    display: flex;
    flex-wrap: wrap;
    gap: 0.625rem;
  }

  .word {
    padding: 0.625rem 1.125rem;
    border: 1.5px solid var(--line);
    border-radius: 0.75rem;
    background-color: var(--bg);
    color: var(--text);
    font-size: calc(1rem * var(--code-scale));
    cursor: pointer;
    transition:
      border-color 140ms,
      opacity 140ms;
  }

  /* Только для мыши. На телефоне «наведение» залипает после нажатия, и кнопка остаётся тёмной. */
  @media (hover: hover) {
    .word:hover:not(:disabled) {
      border-color: var(--muted);
    }
  }

  .word:disabled {
    cursor: default;
  }

  /* Слово, которое уже стоит в пропуске: на его месте остаётся бледный след. */
  .word.used {
    border-style: dashed;
    color: transparent;
    background-color: var(--panel);
  }
</style>
