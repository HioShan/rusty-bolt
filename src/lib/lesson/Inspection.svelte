<script lang="ts">
  import { tr } from "$lib/language";
  import { settings } from "$lib/settings.svelte";
  import { inspectionNumbers } from "./workshop";
  let size = $state(9);
  let step = $state(3);
  const picked = $derived(inspectionNumbers(size, step));
</script>

<section>
  <strong>{tr("Контроль партии", "Batch inspection")}</strong>
  <p>
    {#if settings.language === "en"}
      The function <code>inspect</code> takes a batch size <code>size</code> and a step <code>step</code>. Go through the part numbers from 1 through <code>size</code>. Return the count of numbers that divide evenly by <code>step</code>.
    {:else}
      Функция <code>inspect</code> получает размер партии <code>size</code> и шаг <code>step</code>. Перебери номера от 1 до <code>size</code> включительно. Верни количество номеров, которые делятся на шаг без остатка.
    {/if}
  </p>
  <div class="example">
    <strong>{tr("Попробуй на примере", "Try an example")}</strong>
    <label>{tr("Деталей ·", "Parts ·")} {size}
      <input type="range" min="1" max="12" bind:value={size} />
    </label>
    <label>{tr("Шаг ·", "Step ·")} {step}
      <input type="range" min="1" max="5" bind:value={step} />
    </label>
    <div class="parts" aria-hidden="true">
      {#each Array(size) as _, i}
        <span class:picked={picked.includes(i + 1)}>{i + 1}</span>
      {/each}
    </div>
    <div aria-live="polite">
      {#if picked.length}
        {tr("На контроль ·", "Inspect ·")} {picked.join(", ")}<br />{tr("Всего деталей ·", "Total to inspect ·")} <strong>{picked.length}</strong>
      {:else}
        {tr("Подходящих номеров нет. Ответ ·", "No matching numbers. Answer ·")} <strong>0</strong>
      {/if}
    </div>
    <small>{tr("Ползунки меняют только пример. Для проверки кода есть четыре отдельные партии.", "The sliders only change this example. We test your code on four separate batches.")}</small>
  </div>
  <details>
    <summary>{tr("Подсказка Rusty", "Rusty’s hint")}</summary>
    <p>
      {#if settings.language === "en"}
        Loop over <code>1..=size</code>. Each time <code>id % step == 0</code>, add one to <code>count</code>. Return the count after the loop.
      {:else}
        Перебери номера через <code>1..=size</code>. Когда <code>id % step == 0</code>, увеличь count на единицу. Верни счётчик после цикла.
      {/if}
    </p>
    <a href="/lesson/s1-12-for">{tr("Повторить диапазоны →", "Review ranges →")}</a>
  </details>
</section>

<style>
  section { background: var(--accent-soft); padding: .9rem; border-radius: 1rem; }
  p { margin: .55rem 0; }
  .example { display: grid; gap: .55rem; background: var(--bg); border-radius: .8rem; padding: .8rem; font-size: .92rem; }
  label { display: grid; gap: .15rem; }
  input { margin: 0; width: 100%; height: 1.65rem; accent-color: var(--accent); }
  .parts { display: grid; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: .35rem; }
  span { display: grid; place-items: center; border-radius: .55rem; background: var(--panel); min-height: 2rem; }
  .picked { color: var(--on-accent); font-weight: 850; background: var(--accent); }
  small { color: var(--muted); line-height: 1.35; }
  summary { cursor: pointer; margin-top: .8rem; font-weight: 750; }
  a { color: var(--text); }
</style>
