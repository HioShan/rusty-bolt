<script lang="ts">
  import { statusText, tr } from "$lib/language";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { preview, releaseNotes, repository } from "$lib/update";
  import { checkUpdates, platform, updates } from "$lib/updates.svelte";
  import { settings, setSetting } from "$lib/settings.svelte";
  import Toggle from "./Toggle.svelte";

  let { version }: { version: string } = $props();
  let example = $state(false);
  let simulated = $state(false);
  let message = $state("");
  const current = $derived(version || updates.installed);
  const release = $derived(example && current ? preview(current, platform) : updates.release);
  const android = platform === "android";
  const label = android ? "Android · ARM64" : platform === "linux" ? "Linux · x86-64" : "Windows · x86-64";

  async function visit(url: string) {
    try { await openUrl(url); } catch { message = url; }
  }

  function download() {
    if (!release?.available || !release.file) return;
    if (example) {
      simulated = true;
      return;
    }
    void visit(release.file.url);
  }

  function demo(value: boolean) {
    example = value;
    simulated = false;
    message = "";
  }
</script>

<div class="updates">
  <div class="version">
    <strong>Rusty Bolt {current || "…"}</strong>
    <small>{label}</small>
  </div>
  {#if example}
    <div class="demo">{tr("Демонстрация · без скачивания и установки", "Demo · nothing will be downloaded or installed")}</div>
  {:else}
    <button class="main-button" disabled={updates.checking || !!updates.retryAt} onclick={() => { message = ""; void checkUpdates(); }}>
      {updates.checking ? tr("Проверяю GitHub…", "Checking GitHub…") : tr("Проверить обновления", "Check for updates")}
    </button>
    {#if updates.last}<small>{tr("Последняя успешная проверка", "Last successful check")} · {new Date(updates.last).toLocaleString(tr("ru-RU", "en-US"))}</small>{/if}
    {#if updates.retryAt}
      <p role="status">
        {tr("GitHub ограничил запросы. Следующая проверка доступна с", "GitHub is limiting requests. You can check again after")}
        {new Date(updates.retryAt).toLocaleString(tr("ru-RU", "en-US"))}.
        {tr("Страницу релизов можно открыть уже сейчас.", "You can still open the releases page.")}
      </p>
    {:else if updates.error}
      <p role="status">{statusText(updates.error)}</p>
    {/if}
  {/if}
  {#if release && (example || !updates.checking)}
    {#if !example && updates.cached}
      <small>{tr("При последней успешной проверке на GitHub была версия", "Latest release at the last successful check was")} {release.version}.</small>
    {/if}
    {#if release.available}
      <article>
        <small>{example ? tr("ПРИМЕР РЕЛИЗА", "SAMPLE RELEASE") : tr("ДОСТУПНА НОВАЯ ВЕРСИЯ", "UPDATE AVAILABLE")}</small>
        <strong>Rusty Bolt {release.version}</strong>
        {#if release.notes}<p class="notes">{example ? tr(release.notes, "• New review exercises\n• Improved hints from Rusty\n• Easier code example search") : releaseNotes(release.notes, settings.language)}</p>{/if}
        {#if release.file}
          <small>{release.file.name} · {(release.file.size / 1048576).toFixed(1)} {tr("МБ", "MB")}</small>
          {#if simulated}
            <p role="status">{android ? tr("Браузер скачает APK. Открой файл и подтверди обновление в Android.", "Your browser will download the APK. Open it and confirm the update in Android.") : tr("Браузер предложит сохранить файл. Затем запусти новую версию вручную.", "Your browser will prompt you to save the file. Then launch the new version manually.")} {tr("Сейчас ничего не изменилось.", "This demo didn’t change anything.")}</p>
          {:else}
            <button class="main-button" onclick={download}>
              {example ? tr("Попробовать скачивание", "Simulate download") : tr("Скачать через браузер", "Download in browser")}
            </button>
          {/if}
          {#if android}<small>{tr("Открой скачанный APK и подтверди обновление. Если Android откажется, сохрани установленное приложение и свой прогресс.", "Open the downloaded APK and confirm the update. If Android refuses, keep the installed app to preserve your progress.")}</small>{:else}<small>{tr("Сохрани файл отдельно. Текущий ярлык останется без изменений.", "Save the file separately. Your current shortcut will stay the same.")}</small>{/if}
          {#if !example && release.file.digest}
            <details><summary>{tr("Контрольная сумма SHA-256", "SHA-256 checksum")}</summary><code>{release.file.digest}</code></details>
          {/if}
        {:else}
          <p>{tr("Сборки для этой платформы в релизе пока нет.", "This release doesn’t include a build for your platform yet.")}</p>
        {/if}
        {#if !example}<button class="link" onclick={() => visit(release.page)}>{tr("Описание на GitHub ↗", "Release notes on GitHub ↗")}</button>{/if}
      </article>
    {:else if !updates.cached}
      <p role="status">{tr("Более свежей стабильной версии на GitHub нет.", "There’s no newer stable release on GitHub.")}</p>
    {/if}
  {/if}
  {#if message}<p role="status">{tr("Открой в браузере", "Open in your browser")} {message}</p>{/if}
  <button class="secondary" disabled={!current || updates.checking} onclick={() => demo(!example)}>
    {example ? tr("Закрыть пример", "Close demo") : tr("Показать пример обновления", "Preview an update")}
  </button>
  {#if !example}
    <div class="line">
      <span>{tr("Автопроверка при запуске", "Check automatically at startup")}<small>{tr("Раз в сутки через GitHub. Загрузка только по кнопке. Уроки и прогресс не отправляются.", "Checks GitHub once a day. Downloads start only when you choose. Lessons and progress stay on your device.")}</small></span>
      <Toggle label={tr("Автопроверка при запуске", "Check automatically at startup")} on={settings.autoUpdateCheck} onflip={() => setSetting("autoUpdateCheck", !settings.autoUpdateCheck)} />
    </div>
    <button class="link" onclick={() => visit(repository + "/releases")}>{tr("Все релизы на GitHub ↗", "All releases on GitHub ↗")}</button>
  {/if}
</div>

<style>
  .updates, article, .version { display: flex; flex-direction: column; gap: .75rem; }
  .updates { padding: .8rem 0; }
  .version { gap: .15rem; }
  strong { font-size: 1.15rem; }
  small, summary { display: block; font-size: .8rem; color: var(--muted); line-height: 1.4; }
  summary { cursor: pointer; }
  p, code { font-size: .9rem; margin: 0; overflow-wrap: anywhere; }
  .notes { white-space: pre-wrap; max-height: 14rem; overflow: auto; }
  article { padding: 1rem; border: 1px solid var(--line); background: var(--panel); border-radius: 1rem; }
  article > small:first-child { font-weight: 800; letter-spacing: .06em; color: var(--accent); }
  .demo { background: var(--accent-soft); padding: .6rem .8rem; border-radius: .65rem; font-size: .85rem; font-weight: 700; }
  .secondary, .link { cursor: pointer; color: var(--text); font: inherit; font-size: .9rem; background: none; }
  .secondary { border: 1px solid var(--line); border-radius: .75rem; padding: .6rem; }
  .link { border: none; text-align: left; text-decoration: underline; text-underline-offset: .2rem; }
  .line { display: flex; align-items: center; gap: .8rem; padding: .85rem 0; border-top: 1px solid var(--line); }
  .line small { margin-top: .25rem; }
</style>
