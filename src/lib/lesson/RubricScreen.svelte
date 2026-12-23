<script lang="ts">
  import { tr } from "$lib/language";
  // Рубрика: диалог Rusty с новичком, как переписка.
  // Реплики новичка стоят справа, ответы Rusty — слева, рядом с ним самим.
  // Название рубрики стоит в окне со словами Rusty, его рисует экран урока.
  import Mascot from "$lib/mascot/Mascot.svelte";
  import { lessMotion } from "$lib/settings.svelte";
  import { shell } from "$lib/shell/shell.svelte";
  import type { RubricScreen } from "./api";
  import RichText from "./RichText.svelte";

  let { screen }: { screen: RubricScreen } = $props();

  const NAMES = $derived({ rusty: "Rusty", novice: tr("Новичок", "Beginner") });
</script>

<article class="rubric" class:still={lessMotion()}>
  <ol class="talk">
    {#each screen.lines as line, index}
      <!-- Реплики появляются по очереди: у каждой задержка зависит от её номера. -->
      <li class="say {line.who}" style="--order: {index}">
        {#if line.who === "rusty"}
          <div class="face"><Mascot mood="idle" rust={shell.rust} size={44} animated={false} /></div>
        {/if}
        <div class="bubble">
          <span class="who">{NAMES[line.who]}</span>
          <RichText text={line.text} />
        </div>
      </li>
    {/each}
  </ol>
</article>

<style>
  .rubric {
    display: flex;
    flex-direction: column;
    gap: 1.375rem;
  }

  .talk {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.875rem;
  }

  .say {
    display: flex;
    align-items: flex-end;
    gap: 0.5rem;
    max-width: 92%;
    animation: appear 360ms both;
    animation-delay: calc(var(--order) * 110ms);
  }

  .say.novice {
    align-self: flex-end;
  }

  .face {
    flex: none;
    /* Чуть опускаем, чтобы Rusty стоял на одной линии с низом своей реплики. */
    margin-bottom: -0.25rem;
  }

  /* Рисунок задан в точках, а здесь растёт вместе с текстом, как и всё остальное. */
  .face :global(svg) {
    display: block;
    width: 2.75rem;
    height: 3.4375rem;
  }

  .bubble {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    padding: 0.75rem 1rem;
    border-radius: 1.125rem;
    line-height: 1.5;
  }

  /* У реплики срезан уголок с той стороны, где стоит говорящий. */
  .rusty .bubble {
    background-color: var(--panel);
    border: 1px solid var(--line);
    border-bottom-left-radius: 0.375rem;
  }

  .novice .bubble {
    background-color: var(--accent-soft);
    border: 1px solid transparent;
    border-bottom-right-radius: 0.375rem;
  }

  .who {
    font-size: 0.75rem;
    font-weight: 700;
    color: var(--muted);
  }

  .novice .who {
    color: var(--accent);
  }

  @keyframes appear {
    from {
      opacity: 0;
      transform: translateY(0.5rem);
    }
  }

  /* «Меньше движения»: реплики стоят на месте сразу. */
  .still .say {
    animation: none;
  }
</style>
