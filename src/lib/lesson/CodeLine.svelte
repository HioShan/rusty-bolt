<script lang="ts">
  // Одна раскрашенная строка кода (или её часть).
  // Здесь в одном месте записано, каким цветом показывать ключевые слова,
  // макросы, текст в кавычках и комментарии. Сам разбор строки — в rust.ts.
  import { tokenize } from "./rust";

  let { text }: { text: string } = $props();

  const tokens = $derived(tokenize(text));
</script>

<!-- Всё в одну строку: внутри кода каждый пробел на счету. -->
{#each tokens as token}<span class={token.kind}>{token.text}</span>{/each}

<style>
  /* Названия классов совпадают с видами кусочков из rust.ts. */
  .keyword {
    color: var(--code-keyword);
    font-weight: 600;
  }

  .macro {
    color: var(--code-macro);
    font-weight: 600;
  }

  .string,
  .numeric {
    color: var(--code-string);
  }

  .comment {
    color: var(--code-comment);
    font-style: italic;
  }
</style>
