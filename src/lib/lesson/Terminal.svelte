<script lang="ts">
  // «Экран»: тёмная панель, на которой показано то, что печатает программа
  // или что отвечает компилятор. Текст здесь всегда настоящий, скопированный из запуска.

  interface Props {
    /** Подпись над текстом, например «На экране». */
    label: string;
    text: string;
    /** Панель стоит вплотную под блоком кода: верхние углы не скругляются. */
    attached?: boolean;
    /** Номера строк, которые надо подсветить. Счёт с единицы. Остальные строки приглушаются. */
    highlight?: number[];
  }

  let { label, text, attached = false, highlight = [] }: Props = $props();

  const lines = $derived(text.split("\n"));
</script>

<div class="terminal" class:attached>
  <div class="label">{label}</div>
  {#if highlight.length > 0}
    <!-- Каждая строка — отдельный кусок, чтобы приглушить все, кроме нужных.
         Перенос строки стоит внутри куска: так пустые строки не схлопываются. -->
    <pre>{#each lines as line, index}<span class="row" class:dim={!highlight.includes(index + 1)}>{line}{"\n"}</span>{/each}</pre>
  {:else}
    <pre>{text}</pre>
  {/if}
</div>

<style>
  .terminal {
    border: 1px solid var(--term-line);
    border-radius: 0.875rem;
    background-color: var(--term-bg);
    color: var(--term-text);
    overflow: hidden;
  }

  .terminal.attached {
    border-radius: 0 0 0.875rem 0.875rem;
  }

  .label {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.625rem 1rem 0;
    font-size: 0.6875rem;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--term-muted);
  }

  /* Оранжевая точка перед подписью — как огонёк включённого экрана. */
  .label::before {
    content: "";
    width: 0.4375rem;
    height: 0.4375rem;
    border-radius: 50%;
    background-color: #e0672c;
  }

  pre {
    margin: 0;
    padding: 0.5rem 1rem 0.875rem;
    font-size: calc(0.875rem * var(--code-scale));
    line-height: 1.55;
    /* Длинные строки не переносим: в сообщениях компилятора важны отступы. Вместо этого панель прокручивается. */
    overflow-x: auto;
  }

  .row {
    display: block;
    transition: opacity 200ms;
  }

  .row.dim {
    opacity: 0.38;
  }
</style>
