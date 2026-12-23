<script lang="ts">
  import { tr } from "$lib/language";
  // Переключатель темы: две кнопки, солнце и луна. Нажатая подсвечена.
  // Пока пользователь ни разу не нажимал, подсвечена та тема, что включена в системе.
  //
  // single — вместо двух кнопок одна: на ней нарисована тема, в которую она
  // переключит. Так переключатель занимает меньше места.
  import { currentTheme, setTheme } from "$lib/settings.svelte";

  let { single = false }: { single?: boolean } = $props();

  const theme = $derived(currentTheme());
</script>

{#if single}
  <button
    type="button"
    class="one"
    aria-label={theme === "dark" ? tr("Включить светлую тему", "Switch to light theme") : tr("Включить тёмную тему", "Switch to dark theme")}
    title={theme === "dark" ? tr("Светлая тема", "Light theme") : tr("Тёмная тема", "Dark theme")}
    onclick={() => setTheme(theme === "dark" ? "light" : "dark")}
  >
    <svg viewBox="0 0 24 24" style="width: 1.25rem; height: 1.25rem" aria-hidden="true">
      {#if theme === "dark"}
        <circle cx="12" cy="12" r="4.2" />
        <path d="M12 2.5v2.6M12 18.9v2.6M2.5 12h2.6M18.9 12h2.6M5.3 5.3l1.8 1.8M16.9 16.9l1.8 1.8M5.3 18.7l1.8-1.8M16.9 7.1l1.8-1.8" />
      {:else}
        <path d="M20 14.2A8.2 8.2 0 0 1 9.8 4a8.2 8.2 0 1 0 10.2 10.2z" />
      {/if}
    </svg>
  </button>
{:else}
<div class="switch" role="group" aria-label={tr("Тема", "Theme")}>
  <button
    type="button"
    class:on={theme === "light"}
    aria-pressed={theme === "light"}
    aria-label={tr("Светлая тема", "Light theme")}
    title={tr("Светлая тема", "Light theme")}
    onclick={() => setTheme("light")}
  >
    <svg viewBox="0 0 24 24" style="width: 1.25rem; height: 1.25rem" aria-hidden="true">
      <circle cx="12" cy="12" r="4.2" />
      <path d="M12 2.5v2.6M12 18.9v2.6M2.5 12h2.6M18.9 12h2.6M5.3 5.3l1.8 1.8M16.9 16.9l1.8 1.8M5.3 18.7l1.8-1.8M16.9 7.1l1.8-1.8" />
    </svg>
  </button>
  <button
    type="button"
    class:on={theme === "dark"}
    aria-pressed={theme === "dark"}
    aria-label={tr("Тёмная тема", "Dark theme")}
    title={tr("Тёмная тема", "Dark theme")}
    onclick={() => setTheme("dark")}
  >
    <svg viewBox="0 0 24 24" style="width: 1.25rem; height: 1.25rem" aria-hidden="true">
      <path d="M20 14.2A8.2 8.2 0 0 1 9.8 4a8.2 8.2 0 1 0 10.2 10.2z" />
    </svg>
  </button>
</div>
{/if}

<style>
  /* Одна кнопка: размером с соседние кнопки-значки. */
  .one {
    display: grid;
    place-items: center;
    width: 2.6875rem;
    height: 2.6875rem;
    padding: 0;
    border: 1.5px solid var(--line);
    border-radius: 0.75rem;
    background-color: var(--panel);
    color: var(--text);
    cursor: pointer;
    transition: border-color 140ms;
  }

  @media (hover: hover) {
    .one:hover {
      border-color: var(--accent);
    }
  }

  .switch {
    display: inline-flex;
    padding: 3px;
    gap: 2px;
    border: 1.5px solid var(--line);
    border-radius: 0.75rem;
    background-color: var(--panel);
  }

  .switch button {
    display: grid;
    place-items: center;
    width: 2.375rem;
    height: 2.125rem;
    padding: 0;
    border: none;
    border-radius: 0.5625rem;
    background: none;
    color: var(--muted);
    cursor: pointer;
    transition:
      background-color 140ms,
      color 140ms;
  }

  .switch button.on {
    background-color: var(--bg);
    color: var(--accent);
    box-shadow: 0 0 0 1.5px var(--line);
  }

  @media (hover: hover) {
    .switch button:not(.on):hover {
      color: var(--text);
    }
  }

  button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }

  svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.9;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
