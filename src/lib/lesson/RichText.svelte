<script lang="ts">
  // Текст урока с абзацами, `кодом` и **важными словами**.
  // Как текст разбирается на кусочки, написано в text.ts.
  import { paragraphs, type Piece } from "./text";

  interface Props {
    text: string;
    /**
     * Показать текст одной строкой, без абзацев. Нужно там, где абзацам
     * не место: внутри заголовка или кнопки.
     */
    inline?: boolean;
  }

  let { text, inline = false }: Props = $props();

  const parts = $derived(paragraphs(text));
</script>

<!-- Кусочки одного абзаца. Всё в одну строку, чтобы между ними не появлялись лишние пробелы. -->
{#snippet pieces(paragraph: Piece[])}{#each paragraph as piece}{#if piece.code}<code class:bold={piece.bold}>{piece.text}</code>{:else if piece.bold}<strong>{piece.text}</strong>{:else}{piece.text}{/if}{/each}{/snippet}

{#if inline}
  <span class="inline"
    >{#each parts as paragraph, index}{#if index > 0}{" "}{/if}{@render pieces(paragraph)}{/each}</span
  >
{:else}
  <div class="rich">
    {#each parts as paragraph}
      <p>{@render pieces(paragraph)}</p>
    {/each}
  </div>
{/if}

<style>
  .rich, .inline { font-size: calc(1em * var(--text-scale)); }

  .rich {
    display: flex;
    flex-direction: column;
    gap: 0.8em;
  }

  p,
  .inline {
    margin: 0;
    /* Длинное слово не должно вылезать за край узкого экрана. */
    overflow-wrap: break-word;
  }

  strong {
    font-weight: 700;
  }

  code {
    font-size: 0.9em;
    padding: 0.08em 0.3em;
    border-radius: 0.36em;
    /* Полупрозрачная подложка цвета текста: видна на любом фоне, светлом и тёмном. */
    background-color: color-mix(in srgb, var(--text) 8%, transparent);
    /* Если код не поместился в строку и перенёсся, подложка есть у каждой части. */
    box-decoration-break: clone;
    -webkit-box-decoration-break: clone;
  }

  code.bold {
    font-weight: 700;
  }
</style>
