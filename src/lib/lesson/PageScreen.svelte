<script lang="ts">
  import { tr } from "$lib/language";
  // Экран с текстом: крючок в начале урока или один шаг объяснения.
  //
  // Заголовок и первый абзац говорит Rusty: они стоят в окне с его словами,
  // его рисует экран урока. Здесь — всё остальное: продолжение текста, пример
  // кода, окно терминала, схема и пояснение под кодом.
  import type { PageScreen } from "./api";
  import CodeBlock from "./CodeBlock.svelte";
  import Execution from "./Execution.svelte";
  import Ownership from "./Ownership.svelte";
  import SliceDemo from "./SliceDemo.svelte";
  import Flow from "./Flow.svelte";
  import CompilerGuide from "./CompilerGuide.svelte";
  import RichText from "./RichText.svelte";
  import Terminal from "./Terminal.svelte";
  import { splitLead } from "./text";

  let { screen, full = false }: { screen: PageScreen; full?: boolean } = $props();

  // В справочнике нет отдельного окна для первого абзаца.
  const rest = $derived(full ? screen.text : splitLead(screen.text).rest);
</script>

<article class="page">
  {#if rest !== ""}
    <div class="text"><RichText text={rest} /></div>
  {/if}

  {#if screen.code && screen.frames?.length}
    {#key screen.code}
      <Ownership code={screen.code} frames={screen.frames} output={screen.output} />
    {/key}
  {:else if screen.code && screen.output && screen.execution?.length}
    {#key screen.code}
      <Execution code={screen.code} output={screen.output} frames={screen.execution} highlight={screen.highlight} />
    {/key}
  {:else if screen.code !== null}
    <CodeBlock
      code={screen.code}
      highlight={screen.highlight}
      output={screen.output}
      error={screen.error}
      errorHighlight={screen.error_highlight}
    />
  {/if}

  {#if screen.error}<CompilerGuide message={screen.error} />{/if}

  {#if screen.slice_demo}
    {#key screen.code}
      <SliceDemo value={screen.slice_demo} />
    {/key}
  {/if}

  {#if screen.terminal !== null}
    <Terminal label={tr("Терминал", "Terminal")} text={screen.terminal} />
  {/if}

  {#if screen.steps.length > 0}
    <Flow steps={screen.steps} />
  {/if}

  {#if screen.note !== null}
    <div class="text"><RichText text={screen.note} /></div>
  {/if}
</article>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 1.125rem;
  }

  .text {
    font-size: 1.0625rem;
    line-height: 1.6;
  }
</style>
