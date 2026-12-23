<script lang="ts">
  import { tr } from "$lib/language";
  import type { ExecutionFrame } from "./api";
  import CodeBlock from "./CodeBlock.svelte";
  import Terminal from "./Terminal.svelte";

  let { code, output, frames, highlight }: {
    code: string; output: string; frames: ExecutionFrame[]; highlight: number[];
  } = $props();

  let index = $state(-1);
  const frame = $derived(frames[index]);
  const last = $derived(index === frames.length - 1);
  const printed = $derived(frames.slice(0, index + 1).filter(step => step.action === "print").length);
  const lines = $derived(output.split("\n").slice(0, printed).join("\n"));
  const labels = $derived({
    bind: tr("Запоминаем значение.", "Store the value."),
    assign: tr("Заменяем прежнее значение.", "Replace the previous value."),
    shadow: tr("Новое объявление скрывает прежнюю переменную.", "The new binding shadows the previous variable."),
    yes: tr("Условие истинно. Заходим в блок.", "The condition is true. Enter the block."),
    no: tr("Условие ложно. Пропускаем этот блок.", "The condition is false. Skip this block."),
    print: tr("Добавляем строку к выводу.", "Print one more line."),
    break: tr("Выходим из цикла.", "Leave the loop."),
    next: tr("Берём следующее число из диапазона.", "Take the next number in the range."),
    end: tr("Числа в диапазоне закончились. Цикл завершён.", "The range has no more values. The loop ends."),
  });
</script>

<div class="execution">
  <CodeBlock {code} highlight={frame ? [frame.line] : highlight} output={frame ? null : output} />
  {#if frame}
    <section>
      <div class="bar">
        <strong>{tr(`Шаг ${index + 1} из ${frames.length}`, `Step ${index + 1} of ${frames.length}`)}</strong>
        <button class="close" onclick={() => index = -1}>{tr("Весь пример", "Full example")}</button>
      </div>
      <div class="meter" aria-hidden="true">
        {#each frames as _, i}<span class:on={i <= index}></span>{/each}
      </div>
      <div class="controls">
        <button disabled={index === 0} onclick={() => index--}>{tr("← Назад", "← Back")}</button>
        <button class="advance" onclick={() => index = last ? 0 : index + 1}>
          {last ? tr("Сначала ↺", "Restart ↺") : tr("Шаг →", "Step →")}
        </button>
      </div>
      <div class="state" aria-live="polite" aria-atomic="true">
        <p><b>{tr("Строка", "Line")} {frame.line}</b> · {labels[frame.action]}</p>
        {#if frame.values.length}
          <div class="values">
            {#each frame.values as [name, value]}
              {@const before = frames[index - 1]?.values.find(([key]) => key === name)?.[1]}
              <code class:changed={before !== value}>{name} = {#if before != null && before !== value}<s>{before}</s> → {/if}<b>{value}</b></code>
            {/each}
          </div>
        {/if}
        {#if printed}
          <Terminal label={tr("Вывод к этому шагу", "Output so far")} text={lines} />
        {:else}
          <small>{tr("На экране пока пусто.", "No output yet.")}</small>
        {/if}
      </div>
    </section>
  {:else}
    <button class="start" onclick={() => index = 0}>{tr("Разобрать по шагам", "Step through the code")} →</button>
  {/if}
</div>

<style>
  .execution { --unlit-opacity: .75; }
  .execution, section, .state { display: grid; grid-template-columns: minmax(0, 1fr); gap: .65rem; }
  section { padding: .8rem 1rem; border: 1px solid var(--line); background: var(--panel); border-radius: .9rem; }
  .bar, .controls, .values { display: flex; align-items: center; flex-wrap: wrap; gap: .45rem; }
  .bar { justify-content: space-between; font-size: .9rem; }
  .meter { display: flex; gap: .2rem; }
  .meter span { flex: 1; background: var(--line); border-radius: .15rem; height: .3rem; }
  .meter .on { background: var(--accent); }
  button { cursor: pointer; background: var(--bg); color: var(--text); padding: .6rem; font: inherit; font-size: .93rem; font-weight: 750; border: 1px solid var(--line); border-radius: .7rem; }
  .controls button { flex: 1; }
  button:disabled { opacity: .5; cursor: default; }
  .close { border: none; padding: .3rem 0; background: none; }
  .close, .start { color: var(--accent); }
  .advance { color: var(--on-accent); background: var(--accent); border-color: var(--accent); }
  p { font-size: .95rem; line-height: 1.4; margin: 0; }
  code { padding: .35rem .55rem; background: var(--bg); border: 1px solid var(--line); border-radius: .55rem; font: .9rem var(--mono); overflow-wrap: anywhere; }
  small, s { color: var(--muted); }
  .changed { border-color: var(--accent); }
  .changed b { color: var(--accent); }
</style>
