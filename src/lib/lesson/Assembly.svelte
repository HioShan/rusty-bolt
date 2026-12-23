<script lang="ts">
  import { tr } from "$lib/language";
  import { fits } from "./workshop";
  let diameter = $state(8);
  let length = $state(25);
  const match = $derived(fits(diameter, length));
</script>

<section>
  <strong>{tr("Сборка болта", "Assemble a bolt")}</strong>
  <p>{tr("Нужен болт диаметром 6 мм и длиной 20 мм. Подбери размеры по пунктирному контуру.", "We need a bolt 6 mm in diameter and 20 mm long. Adjust the dimensions to match the dashed outline.")}</p>
  <svg viewBox="0 0 280 92" aria-hidden="true">
    <g transform="translate(48 46)" stroke="currentColor" stroke-width="2">
      <rect x="0" y={-3 * diameter} width={7 * length} height={6 * diameter}
        rx="4" fill="var(--accent-soft)" />
      {#each Array(Math.floor((7 * length - 10) / 10)) as _, index}
        <path d={`M${index * 10 + 7} ${3 * diameter} l8 ${-6 * diameter}`} opacity=".45" />
      {/each}
      <path d="M0 -34 H-23 L-32 -24 V24 L-23 34 H0 Z" fill="var(--accent)" />
      <path d="M-32 -17 H0 M-32 17 H0" />
      <rect x="0" y="-18" width="140" height="36" rx="4" stroke="var(--accent)"
        stroke-width="3" stroke-dasharray={match ? "none" : "6 4"} fill="none" />
    </g>
  </svg>
  <label>{tr("Диаметр ·", "Diameter ·")} {diameter} {tr("мм", "mm")} <input type="range" min="4" max="10" step="2" bind:value={diameter} /></label>
  <label>{tr("Длина ·", "Length ·")} {length} {tr("мм", "mm")} <input type="range" min="10" max="30" step="5" bind:value={length} /></label>
  <div role="status">
    <code>Bolt &#123; diameter: {diameter}, length: {length} &#125;</code>
    <strong>{match ? tr("Подходит · true", "Fits · true") : tr("Не подходит · false", "Doesn’t fit · false")}</strong>
  </div>
  <p>{tr("Теперь замени ", "Now replace ")}<code>false</code>{tr(" в функции fits. Она получает один болт и должна вернуть true только при совпадении обоих размеров. Для проверки есть четыре отдельных болта.", " in the fits function. It takes one bolt and should return true only when both dimensions match. We’ll test four different bolts.")}</p>
  <details>
    <summary>{tr("Подсказка Rusty", "Rusty’s hint")}</summary>
    <p>{tr("Проверь диаметр через if. Если он равен 6, верни результат сравнения длины с 20. В ветке else верни false.", "Use if to check the diameter. If it equals 6, return the result of comparing the length with 20. Return false in the else branch.")}</p>
    <a href="/lesson/s1-20-struct">{tr("Повторить поля структуры →", "Review struct fields →")}</a>
  </details>
</section>

<style>
  section { border-radius: 1rem; background: var(--panel); padding: 1rem; }
  svg { display: block; width: min(100%, 22rem); margin: auto; }
  label { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: .5rem; }
  input { width: 48%; min-width: 6rem; height: 2.5rem; accent-color: var(--accent); }
  div { display: grid; background: var(--bg); padding: .75rem; border-radius: .6rem; gap: .5rem; }
  code { overflow-wrap: anywhere; }
  summary { cursor: pointer; font-weight: bold; }
  a { color: inherit; }
</style>
