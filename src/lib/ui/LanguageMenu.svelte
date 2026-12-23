<script lang="ts">
  import { tr } from "$lib/language";
  import { fly } from "svelte/transition";
  import { LANGUAGES, settings, setSetting } from "$lib/settings.svelte";

  // up — список раскрывается вверх: нужно, когда кнопка стоит внизу экрана.
  // compact — на кнопке только значок и код языка, без названия.
  let { up = false, compact = false }: { up?: boolean; compact?: boolean } = $props();

  let open = $state(false);
  let root: HTMLDivElement;

  // Язык, который включён сейчас.
  const current = $derived(LANGUAGES.find(item => item.code === settings.language) ?? LANGUAGES[0]);

  // Нажатие мимо списка и клавиша Esc закрывают его.
  function onWindowClick(event: MouseEvent) {
    if (open && !root.contains(event.target as Node)) open = false;
  }
  function onWindowKey(event: KeyboardEvent) {
    if (event.key === "Escape") open = false;
  }
</script>

<svelte:window onclick={onWindowClick} onkeydown={onWindowKey} />

<div class="menu" bind:this={root}>
  <button
    type="button"
    class="current"
    class:compact
    aria-haspopup="listbox"
    aria-expanded={open}
    aria-label={tr("Язык приложения", "App language") + " · " + current.name}
    title={tr("Язык приложения", "App language")}
    onclick={() => (open = !open)}
  >
    <svg class="globe" viewBox="0 0 24 24" style="width: 1.1875rem; height: 1.1875rem" aria-hidden="true">
      <circle cx="12" cy="12" r="9" />
      <path d="M3 12h18M12 3c2.6 2.5 3.9 5.5 3.9 9s-1.3 6.5-3.9 9c-2.6-2.5-3.9-5.5-3.9-9S9.4 5.5 12 3z" />
    </svg>
    <span class="name">{compact ? current.code.toUpperCase() : current.name}</span>
    <!-- В тесном виде стрелки нет: на счету каждый пиксель. -->
    {#if !compact}
      <svg class="arrow" class:open viewBox="0 0 24 24" style="width: 1rem; height: 1rem" aria-hidden="true">
        <path d="M6 9l6 6 6-6" />
      </svg>
    {/if}
  </button>

  {#if open}
    <ul class="list" class:up role="listbox" aria-label={tr("Язык приложения", "App language")} transition:fly={{ y: up ? 6 : -6, duration: 140 }}>
      {#each LANGUAGES as language (language.code)}
        <li role="option" aria-selected={language.code === current.code} aria-disabled={!language.ready}>
          {#if language.ready}
            <button type="button" class="item" onclick={() => { setSetting("language", language.code); open = false; }}>
              <span>{language.name}</span>
              {#if language.code === current.code}<svg viewBox="0 0 24 24" style="width: 1.125rem; height: 1.125rem" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>{/if}
            </button>
          {:else}
            <div class="item off">
              <span>{language.name}</span>
              <span class="soon">Coming soon</span>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .menu {
    position: relative;
    display: inline-block;
  }

  .current {
    display: inline-flex;
    align-items: center;
    gap: 0.4375rem;
    height: 2.6875rem;
    padding: 0 0.625rem 0 0.6875rem;
    border: 1.5px solid var(--line);
    border-radius: 0.75rem;
    background-color: var(--panel);
    color: var(--text);
    font: inherit;
    font-size: 0.9375rem;
    font-weight: 600;
    cursor: pointer;
    transition: border-color 140ms;
  }

  .current.compact {
    padding: 0 0.6875rem;
  }

  @media (hover: hover) {
    .current:hover {
      border-color: var(--accent);
    }
  }

  .current:focus-visible,
  .item:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }

  svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.9;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .globe {
    color: var(--muted);
  }

  .arrow {
    color: var(--muted);
    transition: transform 140ms;
  }
  .arrow.open {
    transform: rotate(180deg);
  }

  .list {
    position: absolute;
    z-index: 20;
    right: 0;
    top: calc(100% + 0.375rem);
    min-width: 13.75rem;
    margin: 0;
    padding: 0.375rem;
    list-style: none;
    border: 1.5px solid var(--line);
    border-radius: 0.875rem;
    background-color: var(--bg);
    box-shadow: 0 0.625rem 1.875rem rgb(0 0 0 / 0.16);
  }

  /* Список вверх: для кнопки, которая стоит у нижнего края. */
  .list.up {
    top: auto;
    bottom: calc(100% + 0.375rem);
    right: auto;
    left: 0;
  }

  .item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    width: 100%;
    box-sizing: border-box;
    min-height: 2.625rem;
    padding: 0 0.625rem;
    border: none;
    border-radius: 0.5625rem;
    background: none;
    color: var(--text);
    font: inherit;
    font-size: 0.9375rem;
    font-weight: 600;
    text-align: left;
  }

  button.item {
    cursor: pointer;
    background-color: var(--accent-soft);
  }
  button.item svg {
    color: var(--accent);
    stroke-width: 2.4;
  }

  /* Языки, которых ещё нет. */
  .item.off {
    color: var(--muted);
    font-weight: 500;
    opacity: 0.75;
    cursor: default;
  }

  .soon {
    font-size: 0.6875rem;
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    white-space: nowrap;
  }
</style>
