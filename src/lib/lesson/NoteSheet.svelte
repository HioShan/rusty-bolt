<script lang="ts">
  import { tr } from "$lib/language";
  // Окно «Тут ошибка или непонятно». Открывается кнопкой с флажком в шапке урока.
  // Ученик выбирает, о чём замечание, при желании дописывает пару слов —
  // и замечание сохраняется на устройстве вместе с местом в уроке.
  //
  // Окно — это <dialog>, готовая часть браузера: она сама затемняет экран,
  // не даёт нажимать то, что под окном, и закрывается клавишей Esc.
  import { addNote, kindName, NOTE_KINDS, type NoteKind } from "$lib/notes.svelte";

  interface Props {
    /** Открыто ли окно. */
    open: boolean;
    /** Имя и название урока. */
    lesson: string;
    title: string;
    /** Номер экрана (счёт с единицы) и сколько их всего. */
    screen: number;
    screens: number;
    /** Заголовок экрана или вопрос упражнения. */
    heading: string;
  }

  let { open = $bindable(), lesson, title, screen, screens, heading }: Props = $props();

  let dialog: HTMLDialogElement | undefined = $state();
  let kind = $state<NoteKind>("unclear");
  let text = $state("");
  // Замечание только что сохранено: показываем «спасибо» вместо полей.
  let saved = $state(false);

  // Открываем и закрываем окно вслед за `open`.
  $effect(() => {
    if (!dialog) return;
    if (open && !dialog.open) {
      kind = "unclear";
      text = "";
      saved = false;
      dialog.showModal();
    } else if (!open && dialog.open) {
      dialog.close();
    }
  });

  function send() {
    addNote({ lesson, title, screen, screens, heading, kind, text });
    saved = true;
  }

  /** Нажатие мимо окна, по затемнению, закрывает его. */
  function backdrop(event: MouseEvent) {
    if (event.target === dialog) open = false;
  }
</script>

<!-- onclose срабатывает и от клавиши Esc: тогда тоже запоминаем, что окно закрыто. -->
<dialog bind:this={dialog} onclose={() => (open = false)} onclick={backdrop} aria-labelledby="note-title">
  <div class="sheet">
    {#if saved}
      <h2 id="note-title">{tr("Записал, спасибо!", "Saved. Thank you!")}</h2>
      <p>{tr("Замечание сохранено на этом устройстве. Все замечания лежат в настройках, в разделе «Замечания к урокам»: там их можно скопировать или отправить.", "Your feedback is saved on this device. Open Lesson feedback in Settings to review, copy or share it.")}</p>
      <div class="buttons">
        <button type="button" class="main-button" onclick={() => (open = false)}>{tr("Вернуться к уроку", "Back to lesson")}</button>
      </div>
    {:else}
      <h2 id="note-title">{tr("Тут ошибка или непонятно?", "Something wrong or unclear?")}</h2>
      <p class="where">{tr(`Урок «${title}» · экран ${screen} из ${screens}`, `${title} · Screen ${screen} of ${screens}`)}</p>

      <div class="kinds" role="radiogroup" aria-label={tr("О чём замечание", "Feedback category")}>
        {#each NOTE_KINDS as item (item.id)}
          <button type="button" class="kind" class:on={kind === item.id} role="radio" aria-checked={kind === item.id} onclick={() => (kind = item.id)}>
            {kindName(item.id)}
          </button>
        {/each}
      </div>

      <textarea rows="4" bind:value={text} aria-label={tr("Что именно не так", "Feedback details")} placeholder={tr("Что именно не так? Можно не писать: место в уроке запомнится само", "What happened? This is optional. We’ll save your place in the lesson automatically.")}></textarea>

      <div class="buttons">
        <button type="button" class="second-button" onclick={() => (open = false)}>{tr("Отмена", "Cancel")}</button>
        <button type="button" class="main-button" onclick={send}>{tr("Сохранить", "Save")}</button>
      </div>
    {/if}
  </div>
</dialog>

<style>
  dialog {
    box-sizing: border-box;
    width: min(100% - 2rem, 30rem);
    /* Окно стоит по центру той части экрана, что над клавиатурой телефона:
       приложение знает её высоту. Без клавиатуры это просто центр экрана. */
    bottom: var(--keyboard-height);
    max-height: calc(100% - 2rem - var(--keyboard-height));
    margin: auto;
    padding: 0;
    border: 1.5px solid var(--line);
    border-radius: 1.125rem;
    background-color: var(--bg);
    color: var(--text);
    overflow: auto;
  }

  dialog::backdrop {
    background-color: rgb(0 0 0 / 0.45);
  }

  .sheet {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    padding: 1.125rem 1.125rem 1rem;
  }

  h2,
  p {
    margin: 0;
  }

  h2 {
    font-size: 1.1875rem;
    line-height: 1.25;
  }

  p {
    font-size: 0.9375rem;
    line-height: 1.5;
  }

  .where {
    font-size: 0.8125rem;
    color: var(--muted);
  }

  .kinds {
    display: flex;
    flex-wrap: wrap;
    gap: 0.375rem;
  }

  .kind {
    min-height: 2.375rem;
    padding: 0.375rem 0.75rem;
    border: 1.5px solid var(--line);
    border-radius: 0.6875rem;
    background-color: var(--bg);
    color: var(--text);
    font: inherit;
    font-size: 0.875rem;
    font-weight: 600;
    cursor: pointer;
    transition: border-color 140ms;
  }

  .kind.on {
    border-color: var(--accent);
    background-color: var(--accent-soft);
    color: var(--accent);
  }

  textarea {
    box-sizing: border-box;
    width: 100%;
    padding: 0.625rem 0.75rem;
    border: 1.5px solid var(--line);
    border-radius: 0.75rem;
    background-color: var(--panel);
    color: var(--text);
    font: inherit;
    font-size: 0.9375rem;
    line-height: 1.45;
    resize: vertical;
  }

  textarea:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }

  .buttons {
    display: flex;
    gap: 0.625rem;
    margin-top: 0.25rem;
  }
</style>
