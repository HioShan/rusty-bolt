<script lang="ts">
  import { settings } from "$lib/settings.svelte";
  import { tr } from "$lib/language";
  // Упражнение «Напиши код»: ученик набирает программу сам — с пустого листа
  // или, в мини-проекте, продолжая заготовку: программу с прошлого шага.
  //
  // Проверяет ответ Rust: он сравнивает набранное с образцом. Пробелы и переносы
  // строк могут быть любыми. Упражнение можно пропустить кнопкой внизу экрана —
  // тогда вместо поля для ввода появляется образец.
  import type { WriteScreen } from "./api";
  import CodeBlock from "./CodeBlock.svelte";
  import CodeEditor from "./CodeEditor.svelte";
  import type { Progress } from "./progress";

  interface Props {
    screen: WriteScreen;
    /** Что ученик уже сделал на этом экране. Хранится в экране урока. */
    progress: Progress;
  }

  let { screen, progress = $bindable() }: Props = $props();

  // Берём только русские слова из фрагментов в обратных кавычках.
  // Так ученик может сам написать код и без русской раскладки.
  const words = $derived(settings.language === "en"
    ? [...new Set((screen.question.match(/`[^`]+`/g) ?? [])
        .flatMap(part => part.match(/[А-Яа-яЁё]+(?: +[А-Яа-яЁё]+)*/g) ?? []))]
    : []);

  const verdict = $derived(progress.verdict);
  const solved = $derived(verdict?.correct === true);
  const skipped = $derived(verdict?.skipped === true);
  // Заготовку можно вернуть, если ученик её уже поменял.
  const changed = $derived(progress.given !== null && progress.code !== progress.given);
</script>

<article class="exercise">
  {#if solved}
    <!-- Верно: программа ученика и то, что она печатает. -->
    <CodeBlock code={progress.code} output={verdict?.output ?? null} />
  {:else if skipped}
    <!-- Пропущено: показываем образец. -->
    <p class="caption">{tr("Вот как могла выглядеть программа", "One possible solution")}</p>
    <CodeBlock code={verdict?.sample ?? ""} output={verdict?.output ?? null} />
  {:else}
    <!-- Пока на экране результат неверной проверки, поле заблокировано. -->
    <CodeEditor {words} bind:value={progress.code} disabled={verdict !== null} label={tr("Поле для кода. ", "Code editor. ") + screen.question} />
    <p class="about">
      {#if screen.start !== null}{tr("В поле уже стоит программа с прошлого шага — допиши её.", "Continue the program from the previous step.")} {/if}
      {tr("Проверка сравнивает твой код с образцом. Пробелы и переносы строк могут быть любыми. Если не получается, нажми «Пропустить» — образец появится на экране.", "Your code is compared with a sample solution. Spacing and line breaks can vary. Choose Skip to see the sample.")}
    </p>
    {#if changed && verdict === null}
      <button type="button" class="reset" onclick={() => (progress.code = progress.given ?? "")}>{tr("Вернуть программу с прошлого шага", "Restore the previous step’s code")}</button>
    {/if}
  {/if}
</article>

<style>
  .exercise {
    display: flex;
    flex-direction: column;
    gap: 1.25rem;
  }

  .caption {
    margin: 0 0 -0.5rem;
    font-weight: 700;
  }

  .about {
    margin: -0.375rem 0 0;
    font-size: 0.875rem;
    line-height: 1.5;
    color: var(--muted);
  }

  /* Кнопка-ссылка: возвращает заготовку, если ученик запутался в своих правках. */
  .reset {
    align-self: flex-start;
    margin-top: -0.625rem;
    padding: 0.25rem 0;
    border: 0;
    background: none;
    font: inherit;
    font-size: 0.875rem;
    font-weight: 700;
    color: var(--accent);
    cursor: pointer;
  }

  .reset:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
    border-radius: 0.25rem;
  }
</style>
