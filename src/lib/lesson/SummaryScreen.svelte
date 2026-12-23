<script lang="ts">
  import { tr, awardText, hatName } from "$lib/language";
  // Итог урока: главная мысль, факт по теме, ссылки на источники
  // и статус проверки материала.
  // Слова «Урок пройден» и счёт стоят в окне со словами Rusty, их рисует экран урока.
  import { openUrl } from "@tauri-apps/plugin-opener";
  import type { Achievement } from "$lib/progress.svelte";
  import Icon from "$lib/shell/Icon.svelte";
  import { rewardFor } from "$lib/mascot/calendar";
  import Badge from "$lib/ui/Badge.svelte";
  import type { SummaryScreen } from "./api";
  import RichText from "./RichText.svelte";

  interface Props {
    screen: SummaryScreen;
    /** Сверено ли содержание урока с источниками. */
    checked: boolean;
    /** Достижения, полученные за этот урок. */
    earned?: Achievement[];
    /** Что сделать по кнопке «Написать замечание». */
    onnote?: () => void;
  }

  let { screen, checked, earned = [], onnote }: Props = $props();

  // Не получилось ли открыть ссылку.
  let linkProblem = $state("");

  /** Открывает ссылку в браузере системы. Само приложение в сеть не выходит. */
  async function open(url: string) {
    linkProblem = "";
    try {
      await openUrl(url);
    } catch {
      // Технический текст ошибки новичку ничего не скажет. Полезнее показать адрес:
      // его можно открыть в браузере самому.
      linkProblem = tr("Не получилось открыть браузер. Адрес страницы: ", "Couldn’t open the browser. Page address: ") + url;
    }
  }
</script>

<article class="summary">
  {#if earned.length > 0}
    <!-- Новые достижения: появляются по одному, с небольшой задержкой. -->
    <section>
      <h2>{earned.length === 1 ? tr("Новое достижение", "New achievement") : tr("Новые достижения", "New achievements")}</h2>
      <ul class="earned">
        {#each earned as achievement, index (achievement.id)}
          {@const prizeId = rewardFor(achievement.id)}
          <li class="award" style="--i: {index}">
            <Badge id={achievement.id} size="3.5rem" />
            <span class="award-text">
              <strong>{awardText(achievement).title}</strong>
              <span>{awardText(achievement).about}</span>
              {#if prizeId}<a class="all" href="/settings?tab=rusty">{tr("В гардеробе", "Wardrobe")} · {hatName(prizeId)}</a>{/if}
            </span>
          </li>
        {/each}
      </ul>
      <a class="all" href="/achievements">{tr("Все достижения", "All achievements")}</a>
    </section>
  {/if}

  <section class="card idea">
    <h2>{tr("Главная мысль", "Key idea")}</h2>
    <RichText text={screen.idea} />
  </section>

  <section class="card">
    <h2>{tr("Кстати", "Did you know?")}</h2>
    <RichText text={screen.fact} />
  </section>

  <section>
    <h2>{tr("Хочешь глубже?", "Read more")}</h2>
    <ul class="sources">
      {#each screen.sources as source}
        <li>
          <button type="button" class="source" onclick={() => open(source.url)}>
            <span>{source.title}</span>
            <!-- Значок «откроется в браузере». -->
            <span class="out"><Icon name="link" size="1.125rem" /></span>
          </button>
        </li>
      {/each}
    </ul>
    {#if linkProblem}
      <p class="problem">{linkProblem}</p>
    {/if}
  </section>

  <p class="honest">
    {tr("Примеры кода проверены компилятором Rust.", "The code examples were tested with the Rust compiler.")}
    {checked
      ? tr("Урок сверен с источниками.", "The lesson has been checked against its sources.")
      : tr("Сверка урока с источниками ещё не завершена.", "The lesson is still awaiting a check against its sources.")}
  </p>

  {#if onnote}
    <!-- Замечание к уроку: то же окно, что открывает флажок в шапке. -->
    <button type="button" class="note" onclick={onnote}>
      <Icon name="flag" size="1.125rem" />
      {tr("Заметил ошибку или что-то было непонятно? Напиши замечание", "Something unclear or incorrect? Leave a note")}
    </button>
  {/if}
</article>

<style>
  .summary {
    display: flex;
    flex-direction: column;
    gap: 1.25rem;
  }

  h2 {
    margin: 0 0 0.5rem;
    font-size: 0.75rem;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--muted);
  }

  .card {
    padding: 1rem 1.125rem;
    border: 1px solid var(--line);
    border-radius: 0.875rem;
    background-color: var(--panel);
    line-height: 1.55;
  }

  /* Главная мысль выделена оранжевым: это то, что должно остаться в голове. */
  .card.idea {
    border-color: transparent;
    background-color: var(--accent-soft);
    font-size: 1.0625rem;
  }

  .card.idea h2 {
    color: var(--accent);
  }

  /* Новые достижения. */
  .earned {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .award {
    display: flex;
    align-items: center;
    gap: 0.875rem;
    padding: 0.625rem 0.875rem;
    border: 1.5px solid var(--accent);
    border-radius: 0.875rem;
    background-color: var(--bg);
    /* Каждое следующее достижение появляется чуть позже предыдущего. */
    animation: award-in 480ms cubic-bezier(0.2, 0.9, 0.3, 1.2) both;
    animation-delay: calc(260ms + var(--i) * 160ms);
  }

  @keyframes award-in {
    from {
      opacity: 0;
      transform: translateY(0.5rem) scale(0.96);
    }
  }

  :global([data-calm="yes"]) .award {
    animation: none;
  }

  .award-text {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.0625rem;
    line-height: 1.35;
  }

  .award-text span {
    font-size: 0.875rem;
    color: var(--muted);
  }

  .all {
    display: inline-block;
    margin-top: 0.5rem;
    font-size: 0.875rem;
    font-weight: 700;
    color: var(--accent);
    text-decoration: none;
  }

  .sources {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .source {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    width: 100%;
    padding: 0.75rem 1rem;
    border: 1.5px solid var(--line);
    border-radius: 0.75rem;
    background-color: var(--bg);
    color: var(--text);
    font: inherit;
    font-size: 0.9375rem;
    line-height: 1.4;
    text-align: left;
    cursor: pointer;
    transition: border-color 140ms;
  }

  /* Только для мыши. На телефоне «наведение» залипает после нажатия, и кнопка остаётся тёмной. */
  @media (hover: hover) {
    .source:hover {
      border-color: var(--muted);
    }
  }

  .out {
    flex: none;
    display: flex;
    color: var(--accent);
  }

  .problem {
    margin: 0.5rem 0 0;
    font-size: 0.875rem;
    color: var(--muted);
  }

  .honest {
    margin: 0;
    font-size: 0.8125rem;
    line-height: 1.5;
    color: var(--muted);
  }

  .note {
    align-self: flex-start;
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 0;
    border: none;
    background: none;
    color: var(--accent);
    font: inherit;
    font-size: 0.875rem;
    font-weight: 700;
    line-height: 1.4;
    text-align: left;
    cursor: pointer;
  }
</style>
