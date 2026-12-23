<script lang="ts" generics="Id extends string">
  // Выбор одного из нескольких: ряд кнопок, нажатая подсвечена.
  //
  // Пример:
  //   <Choice label="Тема" options={[{ id: "light", name: "Светлая" }, { id: "dark", name: "Тёмная" }]}
  //           value={theme} onpick={(id) => (theme = id)} />
  //
  // Слово generics в первой строке значит: компонент работает с любым набором
  // названий вариантов, а TypeScript проверяет, что value и onpick — из этого же набора.

  interface Option {
    id: Id;
    name: string;
    /** Шрифт, которым написать название: так выбор шрифта сразу показывает сам шрифт. */
    font?: string;
  }

  interface Props {
    /** Подпись для программ чтения с экрана. */
    label: string;
    options: Option[];
    /** Какой вариант выбран сейчас. */
    value: Id;
    onpick: (id: Id) => void;
  }

  let { label, options, value, onpick }: Props = $props();
</script>

<div class="choice" role="group" aria-label={label}>
  {#each options as option (option.id)}
    <button
      type="button"
      class:on={value === option.id}
      aria-pressed={value === option.id}
      style:font-family={option.font}
      onclick={() => onpick(option.id)}
    >
      {option.name}
    </button>
  {/each}
</div>

<style>
  .choice {
    display: flex;
    padding: 3px;
    gap: 2px;
    border: 1.5px solid var(--line);
    border-radius: 0.75rem;
    background-color: var(--panel);
  }

  button {
    flex: 1 1 0;
    min-width: 0;
    min-height: 2.25rem;
    padding: 0.25rem 0.5rem;
    border: none;
    border-radius: 0.5625rem;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: 0.875rem;
    font-weight: 600;
    cursor: pointer;
    transition:
      background-color 140ms,
      color 140ms;
  }

  button.on {
    background-color: var(--bg);
    color: var(--accent);
    box-shadow: 0 0 0 1.5px var(--line);
  }

  @media (hover: hover) {
    button:not(.on):hover {
      color: var(--text);
    }
  }
</style>
