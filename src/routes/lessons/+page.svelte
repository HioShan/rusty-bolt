<script lang="ts">
  import { tr } from "$lib/language";
  // Раздел «Уроки»: все сезоны и уроки списком. На телефоне это отдельный
  // раздел в нижней панели. На компьютере тот же список всегда стоит слева.
  import { page } from "$app/state";
  import Lab from "$lib/lesson/Lab.svelte";
  import TopicMap from "$lib/lesson/TopicMap.svelte";
  import Placement from "$lib/lesson/Placement.svelte";
  import ReviewSession from "$lib/lesson/ReviewSession.svelte";
  import Handbook from "$lib/lesson/Handbook.svelte";
  import LessonTree from "$lib/shell/LessonTree.svelte";
  import Screen from "$lib/shell/Screen.svelte";
  const lab = $derived(page.url.searchParams.get("tab") === "lab");
  const map = $derived(page.url.searchParams.get("tab") === "map");
  const test = $derived(page.url.searchParams.get("tab") === "test");
  const training = $derived(page.url.searchParams.get("tab") === "review");
  const reading = $derived(page.url.searchParams.get("tab") === "book");
</script>

<svelte:head>
  <title>{lab ? tr("Лаборатория", "Rust lab") : map ? tr("Карта тем", "Topic map") : test ? tr("Вступительный тест", "Placement test") : training ? tr("Тренировка", "Review") : reading ? tr("Справочник", "Handbook") : tr("Уроки", "Lessons")} — Rusty Bolt</title>
</svelte:head>

<Screen>
  {#snippet speech()}
    {#if lab}
      <p class="ask">{tr("Лаборатория Rust", "Rust lab")}</p>
      <p>{tr("Выбери пример или задание. Как думаешь, что напечатает программа?", "Choose an example or a task. What do you think the program will print?")}</p>
    {:else if test}
      <p class="ask">{tr("Вступительный тест", "Placement test")}</p>
      <p>{tr("Не уверен в ответе? Нажми «Пока не знаю», и я предложу подходящий урок.", "Unsure? Skip the question and I’ll suggest a lesson.")}</p>
    {:else if map}
      <p class="ask">{tr("Карта тем", "Topic map")}</p>
      <p>{tr("Покажу, как связаны уроки. Любой из них можно открыть сразу.", "See how the lessons fit together. Open any lesson to get started.")}</p>
    {:else if training}
      <p class="ask">{tr("Тренировка", "Review")}</p>
      <p>{tr("Здесь можно повторять сколько угодно. Для серии дней пройди урок до конца.", "Practice as much as you like. Finish a lesson to extend your streak.")}</p>
    {:else if reading}
      <p class="ask">{tr("Мой справочник", "My handbook")}</p>
      <p>{tr("Ищи по словам, коду или тексту ошибки. Чтение сохраняет твоё место в уроке.", "Search by keyword, code or error message. You’ll keep your place in the lesson.")}</p>
    {:else}
      <p class="ask">{tr("Выбирай любой урок", "Pick any lesson")}</p>
      <p>{tr("Я подсказываю порядок, но ничего не запрещаю.", "Follow the suggested order or jump straight in.")}</p>
    {/if}
  {/snippet}

  {#if lab}
    <a href="/lessons">{tr("← К списку уроков", "← All lessons")}</a>
    <Lab />
  {:else if map}
    <a href="/lessons">{tr("← К списку уроков", "← All lessons")}</a>
    <TopicMap />
  {:else if test}
    <a href="/lessons?tab=map">{tr("← К карте тем", "← Topic map")}</a>
    <Placement />
  {:else if training}
    <a href="/lessons">{tr("← К списку уроков", "← All lessons")}</a>
    <ReviewSession />
  {:else if reading}
    <a href="/lessons">{tr("← К списку уроков", "← All lessons")}</a>
    <Handbook />
  {:else}
    <a href="/lessons?tab=map">{tr("Карта тем и вступительный тест →", "Topic map and placement test →")}</a>
    <a href="/lessons?tab=lab">{tr("Лаборатория Rust →", "Rust lab →")}</a>
    <a href="/lessons?tab=lab&sample=workshop-orders">{tr("Практика · Счёт мастерской →", "Practice · Workshop invoice →")}</a>
    <a href="/lessons?tab=lab&sample=workshop-stamp">{tr("Практика · Штамп на бирке →", "Practice · Stamp a tag →")}</a>
    <a href="/lessons?tab=lab&sample=workshop-inspection">{tr("Практика · Контроль партии →", "Practice · Batch inspection →")}</a>
    <a href="/lessons?tab=lab&sample=workshop-assembly">{tr("Практика · Сборка болта →", "Practice · Assemble a bolt →")}</a>
    <a href="/lessons?tab=book">{tr("Мой справочник →", "My handbook →")}</a>
    <a href="/lessons?tab=review">{tr("Тренировка и ошибки →", "Practice and mistakes →")}</a>
    <LessonTree />
  {/if}
</Screen>

<style>
  a { color: var(--text); font-weight: 700; text-underline-offset: .2rem; }
</style>
