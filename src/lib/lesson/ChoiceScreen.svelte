<script lang="ts">
  import { tr } from "$lib/language";
  // Упражнение «выбери один вариант». На нём построены «Выбор ответа»,
  // «Что выведет программа», «Побудь компилятором» и «Переведи компилятор».
  //
  // Верный ответ этот экран не знает. Он только запоминает, что выбрал ученик,
  // а проверяет ответ Rust — по кнопке «Проверить» на экране урока.
  import type { ChoiceScreen } from "./api";
  import CodeBlock from "./CodeBlock.svelte";
  import type { Progress } from "./progress";
  import RichText from "./RichText.svelte";

  interface Props {
    screen: ChoiceScreen;
    /** Что ученик уже сделал на этом экране. Хранится в экране урока. */
    progress: Progress;
  }

  let { screen, progress = $bindable() }: Props = $props();

  // Ответ проверен и верен.
  const solved = $derived(progress.verdict?.correct === true);
  // Пока на экране результат проверки, менять выбор нельзя.
  const locked = $derived(progress.verdict !== null);

  // Настоящий вывод программы и настоящий ответ компилятора показываем только после верного ответа.
  // Исключение — «Переведи компилятор»: там ответ компилятора и есть вопрос, он виден сразу.
  const output = $derived(solved ? (progress.verdict?.output ?? null) : null);
  const error = $derived(screen.error ?? (solved ? (progress.verdict?.error ?? null) : null));
</script>

<article class="exercise">
  {#if screen.code !== null}
    <CodeBlock code={screen.code} {output} {error} />
  {/if}

  <div class="options" role="radiogroup" aria-label={tr("Варианты ответа", "Possible answers")}>
    {#each screen.options as option (option.id)}
      {@const picked = progress.option === option.id}
      {@const rejected = progress.rejected.includes(option.id)}
      <button
        type="button"
        role="radio"
        aria-checked={picked}
        class="option"
        class:picked
        class:right={picked && solved}
        class:wrong={picked && locked && !solved}
        class:rejected
        disabled={locked || rejected}
        onclick={() => (progress.option = option.id)}
      >
        <!-- Кружок слева: пустой, с точкой, с галочкой или с крестиком. -->
        <span class="mark" aria-hidden="true">
          <svg viewBox="0 0 24 24" style="width: 1.5rem; height: 1.5rem">
            <circle class="ring" cx="12" cy="12" r="10" />
            {#if picked && solved}
              <path class="sign" d="M7.5 12.4l3 3 6-6.4" />
            {:else if rejected || (picked && locked)}
              <path class="sign" d="M8.5 8.5l7 7M15.5 8.5l-7 7" />
            {:else if picked}
              <circle class="dot" cx="12" cy="12" r="4.5" />
            {/if}
          </svg>
        </span>
        <!-- Вывод программы показываем буква в букву. В обычных вариантах работает оформление: `код`. -->
        <span class="text" class:mono={screen.printed}>
          {#if screen.printed}{option.text}{:else}<RichText text={option.text} inline />{/if}
        </span>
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

  .options {
    display: flex;
    flex-direction: column;
    gap: 0.625rem;
  }

  .option {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    width: 100%;
    padding: 0.875rem 1rem;
    border: 1.5px solid var(--line);
    border-radius: 0.875rem;
    background-color: var(--bg);
    color: var(--text);
    font: inherit;
    font-size: 1.0625rem;
    line-height: 1.35;
    text-align: left;
    cursor: pointer;
    transition:
      border-color 140ms,
      background-color 140ms,
      opacity 140ms;
  }

  /* Только для мыши. На телефоне «наведение» залипает после нажатия, и кнопка остаётся тёмной. */
  @media (hover: hover) {
    .option:hover:not(:disabled) {
      border-color: var(--muted);
    }
  }

  .option:disabled {
    cursor: default;
  }

  /* Варианты-«вывод программы» пишутся тем же шрифтом, что и код, и с сохранением пробелов. */
  .text.mono {
    font-size: 0.9375rem;
    white-space: pre-wrap;
  }

  .text {
    /* Длинный вариант переносится, а не раздвигает экран. */
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .mark {
    flex: none;
    display: flex;
    color: var(--muted);
  }

  .ring {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
  }

  .dot {
    fill: currentColor;
  }

  .sign {
    fill: none;
    stroke: currentColor;
    stroke-width: 2.2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  /* Выбранный вариант. */
  .option.picked {
    border-color: var(--accent);
    background-color: var(--accent-soft);
  }

  .option.picked .mark {
    color: var(--accent);
  }

  /* Верный ответ: кружок залит оранжевым, внутри белая галочка. */
  .option.right .ring {
    fill: var(--accent);
    stroke: var(--accent);
  }

  .option.right .sign {
    stroke: var(--on-accent);
  }

  /* Неверный ответ — и только что проверенный, и отвергнутый раньше — серый и зачёркнутый. */
  .option.wrong,
  .option.rejected {
    border-color: var(--line);
    background-color: var(--panel);
    color: var(--muted);
  }

  .option.wrong .mark,
  .option.rejected .mark {
    color: var(--muted);
  }

  .option.wrong .text,
  .option.rejected .text {
    text-decoration: line-through;
    text-decoration-thickness: 1.5px;
  }

  .option.rejected {
    opacity: 0.6;
  }
</style>
