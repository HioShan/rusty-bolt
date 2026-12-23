<script lang="ts">
  import { tr } from "$lib/language";
  import { settings } from "$lib/settings.svelte";
  import { diagnosticTip, firstDiagnostic } from "./diagnostics";
  import CodeLine from "./CodeLine.svelte";

  let { message, practice }: { message: string; practice?: string } = $props();
  const issue = $derived(firstDiagnostic(message));
</script>

{#if issue}
  <aside>
    <strong>{tr("С чего начать", "Where to start")} {issue.id && "· " + issue.id}</strong>
    <span>{tr(`Строка ${issue.line}, столбец ${issue.column}`, `Line ${issue.line}, column ${issue.column}`)}</span>
    {#if issue.source}<code><CodeLine text={issue.source} /></code>{/if}
    <p>{diagnosticTip(issue.id, settings.language === "en")}</p>
    {#if issue.id === "E0308" && practice}
      <p>{#if practice === "workshop-assembly"}
        {tr("Функция fits должна вернуть bool. Проверь обе ветки.", "The fits function must return a bool. Check both branches.")}
      {:else if practice === "workshop-stamp"}
        {tr("Проверь параметр stamp. Здесь main передаёт изменяемую ссылку на String.", "Check the parameter of stamp. Here main passes a mutable reference to a String.")}
      {:else}
        {tr("Проверь, что функция возвращает число и после последнего выражения нет точки с запятой.", "Check that the function returns a number and its final expression has no semicolon.")}
      {/if}</p>
    {/if}
  </aside>
{/if}

<style>
  aside { display: grid; gap: .45rem; min-width: 0; border-left: .22rem solid var(--accent); background: var(--panel); border-radius: .75rem; padding: .8rem 1rem; font-size: .95rem; line-height: 1.45; }
  span { font-size: .83rem; color: var(--muted); }
  p { margin: 0; }
  code { font: .9rem/1.5 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; }
</style>
