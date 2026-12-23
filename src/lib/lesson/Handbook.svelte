<script lang="ts">
  import { localScreen, lessonText } from "./english";
  import { tr, statusText } from "$lib/language";
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { progress } from "$lib/progress.svelte";
  import type { LessonView, PageScreen as Explanation } from "./api";
  import PageScreen from "./PageScreen.svelte";
  import RichText from "./RichText.svelte";

  type Chapter = Omit<LessonView, "screens"> & { screens: Explanation[] };
  const key = "rusty-bolt.bookmarks";
  function loadBookmarks(): string[] {
    try {
      const result = JSON.parse(localStorage.getItem(key) ?? "[]");
      if (Array.isArray(result)) return result.filter((item) => typeof item === "string");
    } catch {
      // Повреждённые закладки не должны мешать читать справочник.
    }
    return [];
  }
  let favorites = $state(loadBookmarks());
  let warning = $state("");
  let chapters = $state<Chapter[]>([]);
  let error = $state("");
  let loading = $state(true);
  let search = $state("");
  let filter = $state("Пройденные");

  onMount(() => {
    invoke<Chapter[]>("lesson_reference")
      .then((items) => chapters = items)
      .catch((reason) => error = String(reason))
      .finally(() => loading = false);
  });

  function toggle(id: string) {
    favorites = favorites.includes(id) ? favorites.filter((item) => item !== id) : [...favorites, id];
    try {
      localStorage.setItem(key, JSON.stringify(favorites));
    } catch {
      warning = "Закладки сохранятся только до закрытия страницы.";
    }
  }

  const normalize = (text: string) => text.toLowerCase().replaceAll("ё", "е").replaceAll(/[*\x60]/g, "");
  const entries = $derived(chapters.flatMap(lesson => lesson.screens.map(original => {
    // Ключ закладки всегда один и тот же, даже если изменился язык.
    const id = lesson.id + "/" + original.title;
    const screen = localScreen(lesson.id, original);
    const title = lessonText(lesson.id, lesson.title);
    const text = normalize([title, screen.title, screen.text, screen.code, screen.note, screen.output,
      screen.error, screen.terminal, ...screen.frames.map(frame => frame.caption),
      ...screen.steps.flatMap(step => [step.title, step.text])].join(" "));
    return { lesson, screen, id, text, title };
  })));
  const terms = $derived(normalize(search.trim()).split(/\s+/));
  const results = $derived(entries.filter(({ lesson, id, text }) =>
    (filter === "Все темы" || (filter === "Закладки" ? favorites.includes(id) : progress.view.lessons[lesson.id])) &&
    terms.every((term) => text.includes(term))));
</script>

<div class="book">
  <input type="search" aria-label={tr("Поиск по справочнику", "Search handbook")} placeholder={tr("Например, let mut или ошибка", "Try let mut or error")} bind:value={search} />
  <div class="filters">
    {#each ["Пройденные", "Все темы", "Закладки"] as name}
      <button aria-pressed={name === filter} onclick={() => filter = name}>{tr(name, name === "Все темы" ? "All topics" : name === "Закладки" ? "Bookmarks" : "Completed")}</button>
    {/each}
  </div>
  {#if warning}<small role="status">{statusText(warning)}</small>{/if}
  {#if loading || !progress.ready}
    <p>{tr("Открываю справочник…", "Opening handbook…")}</p>
  {:else if error}
    <p role="alert">{statusText(error)}</p>
  {:else if !results.length}
    {#if search.trim()}
      <p>{tr("Совпадений нет. Попробуй другое слово или выбери «Все темы».", "No matches. Try another word or choose All topics.")}</p>
    {:else if filter === "Закладки"}
      <p>{tr("Раскрой объяснение и нажми «В закладки», чтобы быстро найти его здесь.", "Open an explanation and choose Bookmark to find it here.")}</p>
    {:else}
      <p>{tr("После первого урока его объяснения появятся здесь. В разделе «Все темы» уже доступен весь справочник.", "Once you finish your first lesson, its explanations will appear here. Choose All topics to see the entire handbook.")}</p>
    {/if}
  {:else}
    <small role="status">{tr("Найдено объяснений", "Explanations found")} · {results.length}</small>
    {#each results as item (item.id)}
      <details>
        <summary>
          <span>
            <small>{item.lesson.season}.{item.lesson.number} · {item.title}</small>
            <strong><RichText text={item.screen.title} inline /></strong>
          </span>
        </summary>
        <div class="body">
          <PageScreen screen={item.screen} full />
          <div class="tools">
            <button aria-pressed={favorites.includes(item.id)} onclick={() => toggle(item.id)}>
              {favorites.includes(item.id) ? tr("Убрать из закладок", "Remove bookmark") : tr("В закладки", "Bookmark")}
            </button>
            <a href="/lesson/{item.lesson.id}">{tr("К уроку →", "Go to lesson →")}</a>
          </div>
        </div>
      </details>
    {/each}
  {/if}
</div>

<style>
  .book { display: grid; grid-template-columns: minmax(0, 1fr); gap: .65rem; }
  .filters, .tools { display: flex; flex-wrap: wrap; align-items: center; gap: .4rem; }
  .tools { justify-content: space-between; }
  input, button, details {
    border: 1.5px solid var(--line); background: var(--bg); color: var(--text);
    font: inherit; border-radius: .85rem;
  }
  input { min-width: 0; width: 100%; padding: .7rem .85rem; }
  button { padding: .55rem .65rem; cursor: pointer; font-size: .85rem; font-weight: 600; }
  button[aria-pressed="true"] { border-color: var(--accent); background: var(--accent-soft); }
  small { font-size: .8rem; color: var(--muted); }
  summary { display: flex; align-items: center; gap: .75rem; cursor: pointer; padding: .8rem; }
  summary::-webkit-details-marker { display: none; }
  summary span { display: grid; gap: .15rem; overflow-wrap: anywhere; }
  summary::after { content: "+"; margin-left: auto; font-size: 1.25rem; color: var(--accent); }
  details[open] summary::after { content: "−"; }
  details[open] { border-color: var(--accent); }
  .body { display: grid; grid-template-columns: minmax(0, 1fr); padding: .8rem; gap: 1rem; border-top: 1px solid var(--line); }
  a { color: var(--text); font-weight: 600; }
</style>
