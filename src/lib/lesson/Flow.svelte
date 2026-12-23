<script lang="ts">
  // Схема из нескольких шагов со стрелками между ними.
  // На широком экране шаги стоят в ряд, на узком — столбиком.
  // Если шагов больше трёх, в ряд они не помещаются: тогда столбик всегда.
  import type { Step } from "./api";

  let { steps }: { steps: Step[] } = $props();
</script>

<ol class="flow" class:long={steps.length > 3}>
  {#each steps as step, index}
    <li class="step">
      <span class="name mono">{step.title}</span>
      <span class="about">{step.text}</span>
    </li>
    {#if index < steps.length - 1}
      <!-- Стрелка — только украшение, поэтому для программ чтения с экрана она скрыта. -->
      <li class="arrow" aria-hidden="true">
        <svg viewBox="0 0 24 24" style="width: 1.375rem; height: 1.375rem">
          <path d="M4 12h15M13 6l6 6-6 6" />
        </svg>
      </li>
    {/if}
  {/each}
</ol>

<style>
  .flow {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 0.375rem;
  }

  .step {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    padding: 0.875rem 1rem;
    border: 1px solid var(--line);
    border-radius: 0.875rem;
    background-color: var(--panel);
  }

  .name {
    font-weight: 700;
    font-size: 1rem;
  }

  .about {
    font-size: 0.875rem;
    line-height: 1.4;
    color: var(--muted);
  }

  .arrow {
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--accent);
  }

  .arrow svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 2.2;
    stroke-linecap: round;
    stroke-linejoin: round;
    /* В столбике стрелка смотрит вниз. */
    transform: rotate(90deg);
  }

  /* На широком экране шаги стоят в ряд, стрелки смотрят вправо. */
  @media (min-width: 600px) {
    .flow:not(.long) {
      flex-direction: row;
    }

    .flow:not(.long) .arrow svg {
      transform: none;
    }
  }

  /* В длинной схеме шаги ниже: так пять шагов помещаются на экран телефона. */
  .long .step {
    padding: 0.625rem 1rem;
  }

  .long {
    gap: 0.125rem;
  }
</style>
