<script lang="ts">
  import { course } from "$lib/course.svelte";
  import { card, tr } from "$lib/language";
  import { chooseDraft, sync, type DraftConflict } from "$lib/sync.svelte";

  let { conflict }: { conflict: DraftConflict } = $props();
  const lesson = $derived(course.lessons.find(item => item.id === conflict.id));
  const queued = $derived(sync.choices[conflict.id]);
  let keepLocal = $state<boolean | null>(null);
</script>

<section>
  <strong>{lesson ? card(lesson).title : conflict.id}</strong>
  {#if conflict.reason === "incompatible" || conflict.reason === "older"}
    <p>{tr("Проверь, что на обоих устройствах установлена одна и та же новая версия Rusty Bolt. Затем повтори обмен.", "Update both devices to the same version of Rusty Bolt, then sync again.")}</p>
  {:else}
    {#if conflict.reason === "changed"}
      <p role="status">{tr("Один из вариантов изменился. Сравни их ещё раз.", "One draft changed. Compare the two again.")}</p>
    {:else if conflict.reason === "disagree"}
      <p role="status">{tr("Выбор на устройствах не совпал. Выбери вариант только на одном из них.", "The devices picked different drafts. Choose again on just one device.")}</p>
    {/if}
    <div class="versions">
      {#each [true, false] as local}
        {@const draft = local ? conflict.local : conflict.remote}
        <button type="button" class="version" aria-pressed={(queued?.keep_local ?? keepLocal) === local}
          disabled={sync.sending || !!queued} onclick={() => keepLocal = local}>
          <b>{local ? tr("Это устройство", "This device") : tr("Второе устройство", "Other device")}</b>
          {#if draft}
            <span>{tr(`Шаг ${draft.step} из ${draft.screens} · решено ${draft.answered}`, `Step ${draft.step} of ${draft.screens} · ${draft.answered} solved`)}</span>
            {#if draft.code}<code>{draft.code}</code>{/if}
          {:else}
            <span>{tr("Без черновика", "No draft")}</span>
          {/if}
        </button>
      {/each}
    </div>
    {#if queued}
      <p role="status">{tr("Ждём обмена со вторым устройством. Если черновик изменится, мы попросим выбрать снова.", "Waiting for the other device. If a draft changes, you’ll get to choose again.")}</p>
      <button type="button" disabled={sync.sending} onclick={() => { delete sync.choices[conflict.id]; keepLocal = null; }}>{tr("Отменить выбор", "Cancel choice")}</button>
    {:else if keepLocal !== null}
      <p>{tr("При следующем обмене выбранный вариант заменит второй на обоих устройствах.", "On the next sync, both devices will keep only the selected version.")}</p>
      <button type="button" class="confirm" disabled={sync.sending}
        onclick={() => { if (keepLocal !== null) chooseDraft(conflict, keepLocal); }}>{tr("Применить на обоих устройствах", "Use on both devices")}</button>
    {/if}
  {/if}
</section>

<style>
  section { display: grid; gap: .55rem; min-width: 0; grid-template-columns: minmax(0, 1fr); padding-top: .75rem; border-top: 1px solid var(--line); font-size: .9rem; }
  p { color: var(--muted); font-size: .85rem; margin: 0; }
  .versions { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(13rem, 100%), 1fr)); gap: .45rem; }
  button { min-width: 0; padding: .65rem; border-radius: .7rem; border: 1px solid var(--line); color: var(--text); background: var(--bg); font: inherit; font-weight: 700; cursor: pointer; }
  .version { display: flex; flex-direction: column; gap: .25rem; text-align: left; font-weight: 500; }
  span { font-size: .8rem; color: var(--muted); }
  code { white-space: pre-wrap; overflow-wrap: anywhere; max-width: 100%; font: .78rem/1.35 var(--mono); }
  .version[aria-pressed="true"] { border-color: var(--accent); box-shadow: inset 0 0 0 1px var(--accent); }
  .confirm { background: var(--accent); color: var(--on-accent); border-color: var(--accent); }
  button:disabled { cursor: default; }
</style>
