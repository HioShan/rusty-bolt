<script lang="ts">
  import { tr } from "$lib/language";
  import type { MemoryFrame } from "./api";
  import CodeBlock from "./CodeBlock.svelte";
  import CodeLine from "./CodeLine.svelte";
  import Terminal from "./Terminal.svelte";

  let { code, frames, output }: { code: string; frames: MemoryFrame[]; output: string | null } = $props();
  let index = $state(0);
  const frame = $derived(frames[index]);
  const last = $derived(index === frames.length - 1);
</script>

<CodeBlock {code} highlight={[frame.line]} />
<section class="trace" aria-label={tr("Схема владения строкой", "String ownership diagram")}>
  <div class="top">
    <strong>{tr("Владение строкой", "String ownership")}</strong>
    <small>{tr(`Шаг ${index + 1} из ${frames.length}`, `Step ${index + 1} of ${frames.length}`)}</small>
  </div>
  <div class="meter" aria-hidden="true">
    {#each frames as _, i}<span class:filled={i <= index}></span>{/each}
  </div>
  <div class="controls">
    <button disabled={index === 0} onclick={() => index--}>{tr("← Назад", "← Back")}</button>
    <button class="advance" onclick={() => index = last ? 0 : index + 1}>{last ? tr("Сначала ↺", "Restart ↺") : tr("Шаг →", "Step →")}</button>
  </div>
  <div class="state" aria-live="polite" aria-atomic="true">
    <div class="source"><small>{frame.line}</small><code><CodeLine text={frame.source} /></code></div>
    <div class="diagram" class:empty={!frame.owner}>
      <div class="node">
        <small>{tr("Владелец", "Owner")}</small>
        <code>{frame.owner ?? "—"}</code>
      </div>
      <svg viewBox="0 0 42 20" aria-hidden="true">
        <path d="M1 10H39 M32 3L39 10L32 17" />
      </svg>
      <div class="node data">
        <small>{tr("Текст в куче", "Text on the heap")}</small>
        <code>{frame.owner ? '“' + frame.value + '”' : tr("Освобождён", "Freed")}</code>
      </div>
    </div>
    {#if frame.moved}
      <div class="access"><s>{frame.moved}</s> {tr("Владение передано", "Ownership transferred")}</div>
    {:else if frame.writer}
      <div class="access"><code>&amp;mut</code> {tr("Правка через", "Editing through")} {frame.writer}</div>
    {:else if frame.readers.length}
      <div class="access"><code>&amp;</code> {tr("Чтение через", "Reading through")} {frame.readers.join(", ")}</div>
    {:else}
      <div class="access">{frame.owner ? tr("Доступ у владельца", "Owner has access") : tr("Область видимости закончилась", "Out of scope")}</div>
    {/if}
    <p>{frame.caption}</p>
  </div>
</section>
{#if output !== null}
  <Terminal label={tr("Вывод всей программы", "Full program output")} text={output} />
{/if}

<style>
  .trace { display: grid; grid-template-columns: minmax(0, 1fr); gap: .75rem; background: var(--panel); padding: .95rem; border: 1px solid var(--line); border-radius: 1rem; }
  .top, .controls, .access, .meter, .source { display: flex; align-items: center; gap: .55rem; }
  .top { justify-content: space-between; flex-wrap: wrap; }
  .meter { gap: .3rem; }
  .meter span { height: .3rem; background: var(--line); border-radius: 1rem; flex: 1; }
  .meter .filled { background: var(--accent); }
  small, .access { font-size: .82rem; color: var(--muted); }
  .controls button { flex: 1; min-height: 2.8rem; cursor: pointer; border: 1px solid var(--line); border-radius: .75rem; color: var(--text); background: var(--bg); font: inherit; font-weight: 750; }
  .controls .advance { color: var(--on-accent); background: var(--accent); border-color: var(--accent); }
  button:disabled { opacity: .5; cursor: default; }
  .state { display: grid; gap: .65rem; min-width: 0; grid-template-columns: minmax(0, 1fr); }
  .source { font-size: .87rem; min-height: 2.6rem; overflow-wrap: anywhere; }
  .diagram { display: grid; grid-template-columns: minmax(0, 1fr) 12% minmax(0, 1.25fr); align-items: center; }
  .node { display: grid; text-align: center; gap: .35rem; padding: .65rem .15rem; border-radius: .8rem; border: 1px solid var(--line); background: var(--bg); overflow-wrap: anywhere; }
  .node code { font-weight: 750; }
  .data { border: 1px solid var(--accent); background: var(--accent-soft); }
  svg { width: 100%; color: var(--accent); stroke: currentColor; fill: none; stroke-width: 2.5; }
  .empty svg { visibility: hidden; }
  .empty .node { background: transparent; border: 1px dashed var(--muted); color: var(--muted); font-size: .82rem; }
  .access { min-height: 1.8rem; flex-wrap: wrap; }
  .access code, s { color: var(--text); font-weight: 750; }
  .access code { padding: .15rem .4rem; border-radius: .4rem; background: var(--bg); }
  p { margin: 0; line-height: 1.45; }
</style>
