<script lang="ts">
  import { tr } from "$lib/language";
  import { layout, readSlice } from "./slices";

  let { value }: { value: string } = $props();
  const row = $derived(layout(value));
  let start = $state(0);
  let end = $state(0);
  // При открытии показываем часть бирки перед дефисом.
  $effect(() => {
    start = 0;
    end = row.cells.find(cell => cell.char === "-")?.start ?? row.length;
  });
  const result = $derived(readSlice(row, start, end));
</script>

<section aria-label={tr("Границы среза", "Slice boundaries")} style:--count={row.length}>
  <div class="ruler" aria-hidden="true">
    {#each row.cells as cell}
      <b style:grid-column={`span ${cell.end - cell.start}`}
         class:selected={!result.error && cell.start >= start && cell.end <= end}>{cell.char}</b>
    {/each}
    {#each Array(row.length + 1) as _, i}
      <span style:left={`${100 * i / row.length}%`} class:edge={i === start || i === end}>{i}</span>
    {/each}
  </div>
  <label>{tr("Начало", "Start")} <input type="range" min="0" max={row.length} bind:value={start} />{start}</label>
  <label>{tr("Конец", "End")} <input type="range" min="0" max={row.length} bind:value={end} />{end}</label>
  <div class="answer" aria-live="polite">
    <code>&amp;tag[{start}..{end}]</code>
    {#if result.error}
      <strong>{tr(result.error, result.englishError)}</strong>
    {:else}
      <b>→ {result.text ? `«${result.text}»` : tr("пустая строка", "empty string")}</b>
    {/if}
  </div>
</section>

<style>
  section { background: var(--panel); border: 1px solid var(--line); border-radius: 1rem; padding: 1rem; }
  .ruler { position: relative; display: grid; grid-template-columns: repeat(var(--count), 1fr); margin: 0 .45rem 1.8rem; }
  .ruler b { text-align: center; padding: .5rem 0; border: 1px solid var(--panel); background: var(--bg); border-radius: .45rem; }
  .ruler b.selected { color: var(--on-accent); background: var(--accent); }
  span { position: absolute; top: 100%; transform: translateX(-50%); font-size: .85rem; color: var(--muted); }
  .edge { font-weight: 900; color: var(--text); }
  label { display: grid; grid-template-columns: 4.5rem 1fr 1rem; align-items: center; gap: .5rem; }
  input { width: 100%; min-width: 0; margin: 0; height: 2.75rem; accent-color: var(--accent); cursor: pointer; }
  .answer { display: flex; flex-wrap: wrap; gap: .5rem; align-items: center; padding: .65rem; background: var(--bg); border-radius: .6rem; }
  strong { border-left: .2rem solid var(--accent); padding-left: .5rem; }
</style>
