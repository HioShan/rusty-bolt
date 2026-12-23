<script lang="ts">
  import { tr } from "$lib/language";
  import PageScreen from "./PageScreen.svelte";
  import CompilerGuide from "./CompilerGuide.svelte";
  import RichText from "./RichText.svelte";
  import type { ExerciseScreen, LessonView, PageScreen as Page } from "./api";
  import type { Progress } from "./progress";
  import ChoiceScreen from "./ChoiceScreen.svelte";
  import OrderScreen from "./OrderScreen.svelte";
  import FillScreen from "./FillScreen.svelte";
  import WriteScreen from "./WriteScreen.svelte";
  import SpotScreen from "./SpotScreen.svelte";

  let { lesson, index, screen, progress = $bindable() }: {
    lesson: LessonView; index: number; screen: ExerciseScreen; progress: Progress;
  } = $props();

  // Только уже показанные объяснения. Задания и ответы в подсказки не попадают.
  const pages = $derived(lesson.screens.slice(0, index)
    .filter((item): item is Page => item.kind === "page" && item.role === "explain"));
  const summary = $derived(lesson.screens.find(item => item.kind === "summary"));
  const tips = $derived({
    choice: tr("Прочитай вопрос ещё раз и попробуй объяснить, почему один из вариантов не подходит.", "Try to rule out one answer and explain why."),
    fill: tr("Прочитай строку целиком вместе с тем, что уже стоит по краям пропуска.", "Read the whole line, including both sides of the gap."),
    order: tr("Найди начало и конец. Затем расставь оставшиеся строки между ними.", "Find the first and last lines, then fill in the middle."),
    spot: tr("Сравни похожие строки по символам. Проверь скобки и знаки в конце строк.", "Check each symbol, especially brackets and line endings."),
    write: tr("Раздели задание на маленькие шаги. Проверь, что уже есть в заготовке.", "Break the task into smaller steps. Start with one line."),
  });
</script>

{#if screen.kind === "choice"}
  <ChoiceScreen {screen} bind:progress />
{:else if screen.kind === "order"}
  <OrderScreen {screen} bind:progress />
{:else if screen.kind === "fill"}
  <FillScreen {screen} bind:progress />
{:else if screen.kind === "write"}
  <WriteScreen {screen} bind:progress />
{:else if screen.kind === "spot"}
  <SpotScreen {screen} bind:progress />
{/if}

{#if progress.verdict?.correct && progress.verdict.error}
  <CompilerGuide message={progress.verdict.error} />
{/if}

{#if !progress.verdict?.correct}
  <details class="hint">
    <summary>{tr("Подсказка Rusty", "Rusty’s hint")}</summary>
    <p>{tips[screen.kind]}</p>
    {#if summary}
      <details>
        <summary>{tr("Вспомнить главное", "Review the key idea")}</summary>
        <RichText text={summary.idea} />
        {#each pages as page}
          <details>
            <summary>{page.title}</summary>
            <PageScreen screen={page} full />
          </details>
        {/each}
      </details>
    {/if}
  </details>
{/if}

<style>
  .hint { margin-top: .8rem; font-size: .92rem; }
  details { background: var(--panel); border: 1px solid var(--line); border-radius: .8rem; padding: 0 .8rem; min-width: 0; }
  details[open] { padding-bottom: .8rem; }
  details details { margin-top: .6rem; padding: 0 .55rem; }
  summary { cursor: pointer; font-weight: 750; padding: .7rem 0; }
  p { margin: 0; }
</style>
