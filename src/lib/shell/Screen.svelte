<script lang="ts">
  // Каркас экрана: сверху Rusty и окно с его словами, ниже — содержимое,
  // которое прокручивается, если не помещается.
  //
  // Самого Rusty здесь нет: он один на всё приложение и нарисован в рамке
  // (src/routes/+layout.svelte). Этот каркас только отмечает для него место —
  // «гнездо». В широком окне гнездо стоит в боковой панели, поэтому здесь его нет,
  // и окно со словами тянется хвостиком к панели.
  //
  // Пример:
  //   <Screen>
  //     {#snippet speech()}<p class="ask">Привет!</p>{/snippet}
  //     ...содержимое экрана...
  //   </Screen>
  import type { Snippet } from "svelte";
  import { tr } from "$lib/language";
  import { nest, react, shell } from "./shell.svelte";

  interface Props {
    /** Слова Rusty: что написано в окне рядом с ним. */
    speech: Snippet;
    /** Содержимое экрана под окном со словами. */
    children: Snippet;
    /** Окно оранжевое: так отмечается верный ответ. */
    good?: boolean;
    /** Блок, который прокручивается. Экран урока возвращает его в начало при смене шага. */
    scroller?: HTMLElement;
  }

  let { speech, children, good = false, scroller = $bindable() }: Props = $props();
</script>

<header class="talk">
  {#if !shell.wide}
    <button type="button" class="nest" use:nest aria-label={tr("Rusty. Нажми, чтобы он обрадовался", "Tap to cheer Rusty up")} onclick={() => react("happy")}></button>
  {/if}
  <div class="bubble reveal" class:good>
    <!-- Слова лежат во вложенном блоке: он прокручивается, если текст длинный.
         Сам хвостик окна при этом не обрезается. -->
    <div class="words">{@render speech()}</div>
  </div>
</header>

<div class="scroller reveal" style="--i: 2" bind:this={scroller}>
  <div class="page">{@render children()}</div>
</div>

<style>
  .talk {
    flex: none;
    display: flex;
    align-items: flex-start;
    gap: 0.875rem;
    padding: 0.75rem 1rem 0.375rem;
  }

  /* Пустое место, куда встаёт Rusty. Это кнопка: нажмёшь — он обрадуется. */
  .nest {
    flex: none;
    width: 4.5rem;
    /* Та же общая высота, но сверху есть место для шапки при прыжке. */
    margin-top: 0.5rem;
    height: 5.125rem;
    padding: 0;
    border: none;
    background: none;
    cursor: pointer;
    -webkit-tap-highlight-color: transparent;
  }

  .bubble {
    position: relative;
    flex: 1;
    min-width: 0;
    box-sizing: border-box;
    border: 1.5px solid var(--line);
    border-radius: 1rem;
    background-color: var(--panel);
    transition:
      opacity 420ms ease,
      transform 420ms ease,
      background-color 200ms,
      border-color 200ms;
    /* Появление — с задержкой, как у остальных частей. Смена цвета — сразу. */
    transition-delay: 200ms, 200ms, 0s, 0s;
  }

  .words {
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
    padding: 0.75rem 0.875rem;
    font-size: 0.9375rem;
    line-height: 1.5;
    /* Длинный текст не выталкивает урок с экрана: слова прокручиваются. */
    max-height: 38vh;
    overflow-y: auto;
  }

  /* Хвостик окна: показывает, что это говорит Rusty. */
  .bubble::before {
    content: "";
    position: absolute;
    left: calc(-0.375rem - 1.5px);
    top: 1.875rem;
    width: 0.75rem;
    height: 0.75rem;
    border-left: 1.5px solid var(--line);
    border-bottom: 1.5px solid var(--line);
    background-color: inherit;
    transform: rotate(45deg);
    transition: border-color 200ms;
  }

  /* Верный ответ: окно становится оранжевым. */
  .bubble.good {
    border-color: var(--accent);
    background-color: var(--accent-soft);
  }
  .bubble.good::before {
    border-color: var(--accent);
  }

  /* Слова Rusty приходят из экрана, который пользуется этим каркасом, поэтому
     правила для них помечены :global — «действует и на чужую разметку». */
  .words :global(p) {
    margin: 0;
  }

  /* Главная фраза в окне: заголовок шага или вопрос упражнения. */
  .words :global(.ask) {
    font-size: 1.0625rem;
    font-weight: 700;
    line-height: 1.3;
  }

  .scroller {
    flex: 1;
    min-height: 0;
    overflow-x: hidden;
    overflow-y: auto;
    /* Содержимое, уезжающее вверх, плавно тает под окном со словами,
       а не обрезается по линии. Сверху у страницы есть отступ, поэтому
       непрокрученный экран от этого не бледнеет. */
    -webkit-mask-image: linear-gradient(to bottom, transparent, black 0.625rem);
    mask-image: linear-gradient(to bottom, transparent, black 0.625rem);
  }

  .page {
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: 0.875rem;
    padding: 0.625rem 1rem 1.5rem;
  }

  /* Широкое окно: Rusty стоит в боковой панели, а содержимое — под окном
     с его словами, по его левому краю. */
  :global(.app.wide) .talk {
    padding: 1.375rem 2rem 0.25rem 1.375rem;
  }

  :global(.app.wide) .bubble {
    max-width: 41.25rem;
  }

  :global(.app.wide) .words {
    padding: 1rem 1.25rem;
    font-size: 1rem;
  }

  :global(.app.wide) .words :global(.ask) {
    font-size: 1.25rem;
  }

  :global(.app.wide) .page {
    max-width: 44.625rem;
    gap: 1.125rem;
    padding: 0.875rem 2rem 2.25rem 1.375rem;
  }
</style>
