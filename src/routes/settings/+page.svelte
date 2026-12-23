<script lang="ts">
  import { statusText, tr } from "$lib/language";
  import { invoke } from "@tauri-apps/api/core";
  import Reminder from "$lib/ui/Reminder.svelte";
  import Updates from "$lib/ui/Updates.svelte";
  // Экран настроек. Каждая настройка здесь настоящая: меняет приложение сразу
  // и запоминается на устройстве. Сами настройки и то, как они применяются,
  // описаны в src/lib/settings.svelte.ts.
  import { page } from "$app/state";
  import { shell } from "$lib/shell/shell.svelte";
  import { onMount } from "svelte";
  import { getVersion } from "@tauri-apps/api/app";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { course, daysText, doneCount } from "$lib/course.svelte";
  import { usesFinger } from "$lib/keyboard/keyboard.svelte";
  import CodeEditor from "$lib/lesson/CodeEditor.svelte";
  import { clearNotes, issueUrl, kindName, notes, notesText, removeNote } from "$lib/notes.svelte";
  import { type BackupInfo, earnedCount, exportProgress, importProgress, progress, resetProgress, restoreBackup } from "$lib/progress.svelte";
  import {
    type KeyboardLook,
    resetSettings,
    setSetting,
    settings,
    type CodeFont,
    type KeyboardChoice,
    type Size,
    type TextFont,
    type ThemeChoice,
  } from "$lib/settings.svelte";
  import Icon from "$lib/shell/Icon.svelte";
  import Screen from "$lib/shell/Screen.svelte";
  import Choice from "$lib/ui/Choice.svelte";
  import LanguageMenu from "$lib/ui/LanguageMenu.svelte";
  import Wardrobe from "$lib/mascot/Wardrobe.svelte";
  import { clearReview } from "$lib/lesson/review.svelte";
  import SyncPanel from "$lib/ui/SyncPanel.svelte";
  import { sync } from "$lib/sync.svelte";
  import Toggle from "$lib/ui/Toggle.svelte";

  const KEYBOARD_LOOKS: { id: KeyboardLook; name: string; about: string }[] = $derived([
    { id: "plain", name: tr("Как приложение", "Match app"), about: tr("Светлая или тёмная, вслед за темой", "Follows the light or dark theme") },
    { id: "terminal", name: tr("Терминал", "Terminal"), about: tr("Всегда тёмная, как экран с выводом программы", "Always dark, like the output panel") },
    { id: "rust", name: tr("Ржавая", "Rusty"), about: tr("Значки для кода — на оранжевых клавишах", "Orange keys for code symbols") },
  ]);

  const THEMES: { id: ThemeChoice; name: string }[] = $derived([
    { id: "system", name: tr("Системная", "System") },
    { id: "light", name: tr("Светлая", "Light") },
    { id: "dark", name: tr("Тёмная", "Dark") },
  ]);

  // Названия шрифтов написаны самими этими шрифтами: выбор виден до нажатия.
  const TEXT_FONTS: { id: TextFont; name: string; font: string }[] = $derived([
    { id: "system", name: tr("Системный", "System"), font: "system-ui, sans-serif" },
    { id: "round", name: tr("Округлый", "Rounded"), font: '"Nunito", sans-serif' },
    { id: "serif", name: tr("С засечками", "Serif"), font: '"Literata", serif' },
  ]);

  // Первым стоит шрифт по умолчанию. Его полное имя — JetBrains Mono, но на узком
  // экране телефона оно не помещается в кнопку, поэтому здесь оно короче.
  const CODE_FONTS: { id: CodeFont; name: string; font: string }[] = $derived([
    { id: "jetbrains", name: "JetBrains", font: '"JetBrains Mono", monospace' },
    { id: "fira", name: "Fira Code", font: '"Fira Code", monospace' },
    { id: "system", name: tr("Системный", "System"), font: "ui-monospace, monospace" },
  ]);

  const SIZES: { id: Size; name: string }[] = $derived([
    { id: "small", name: tr("Мелкий", "Small") },
    { id: "normal", name: tr("Обычный", "Normal") },
    { id: "large", name: tr("Крупный", "Large") },
  ]);

  const KEYBOARDS: { id: KeyboardChoice; name: string }[] = $derived([
    { id: "builtin", name: tr("Клавиатура приложения", "App keyboard") },
    { id: "system", name: tr("Клавиатура телефона", "Phone keyboard") },
  ]);

  /** Откуда взяты материалы приложения. Полный список — в файле CREDITS.md. */
  const CREDITS = $derived([
    {
      name: "The Rust Programming Language",
      what: tr("Книга, на которую опираются уроки", "The book these lessons are based on"),
      license: tr("MIT или Apache-2.0", "MIT or Apache-2.0"),
      url: "https://doc.rust-lang.org/book/",
    },
    {
      name: "Rust by Example",
      what: tr("Сборник примеров: правило о том, что целые и дробные числа сами друг в друга не превращаются", "Examples showing that Rust does not automatically convert between integers and floating-point numbers"),
      license: tr("MIT или Apache-2.0", "MIT or Apache-2.0"),
      url: "https://doc.rust-lang.org/rust-by-example/",
    },
    { name: "Nunito", what: tr("Округлый шрифт текста", "Rounded text font"), license: "SIL Open Font License 1.1", url: "https://github.com/googlefonts/nunito" },
    { name: "Literata", what: tr("Шрифт текста с засечками", "Serif text font"), license: "SIL Open Font License 1.1", url: "https://github.com/googlefonts/literata" },
    { name: "JetBrains Mono", what: tr("Шрифт кода", "Code font"), license: "SIL Open Font License 1.1", url: "https://github.com/JetBrains/JetBrainsMono" },
    { name: "Fira Code", what: tr("Шрифт кода", "Code font"), license: "SIL Open Font License 1.1", url: "https://github.com/tonsky/FiraCode" },
  ]);

  // Версия приложения. Её сообщает Tauri: она записана в src-tauri/tauri.conf.json.
  let version = $state("");
  onMount(async () => {
    try {
      version = await getVersion();
    } catch {
      // Версию узнать не удалось: строка с ней просто не покажется.
    }
  });

  // Код в поле «Попробуй здесь»: на нём видно шрифт и размер кода и удобно проверить клавиатуру.
  let sampleDraft = $state<string | null>(null);
  const sample = $derived(sampleDraft ?? tr('fn main() {\n    println!("Привет!");\n}', 'fn main() {\n    println!("Hello!");\n}'));

  // Открыт ли список источников.
  let creditsOpen = $state(false);
  // Спрашиваем ли подтверждение перед сбросом прогресса.
  let confirmReset = $state(false);
  // Не получилось ли открыть ссылку.
  let linkProblem = $state("");

  const finger = $derived(usesFinger());
  const done = $derived(doneCount());
  // Есть ли что стирать: пройденные уроки, дни с занятиями или брошенные уроки.
  const anyProgress = $derived(
    Object.keys(progress.view.lessons).length > 0 || progress.view.days.length > 0 || Object.keys(progress.view.places).length > 0,
  );

  // --- Перенос прогресса на другое устройство ---------------------------------
  //
  // Сервера у приложения нет, поэтому прогресс переносится «кодом»: это текст,
  // который копируют на одном устройстве и вставляют на другом.

  // Что открыто: ничего, код этого устройства или поле для чужого кода.
  let transfer = $state<"closed" | "give" | "take" | "file">("closed");
  // Код прогресса этого устройства.
  let code = $state("");
  // Код, вставленный с другого устройства.
  let pasted = $state("");
  // Что сказать после действия: «Скопировано», «Прогресс добавлен» или текст ошибки.
  let transferNote = $state("");

  let filePicker: HTMLInputElement = $state()!;
  let filePath = $state("");
  let fileError = $state(false);
  let savedFile = $state(false);

  let withDrafts = $state(false);
  let includeDrafts = $state(true);
  let preview = $state<BackupInfo | null>(null);
  let restored = $state<BackupInfo | null>(null);
  let restoring = $state(false);

  async function receiveFile(status: string, value: string) {
    restored = null;
    fileError = status === "error";
    savedFile = status === "saved";
    filePath = savedFile ? value : "";
    transferNote = "";
    if (status === "read") {
      // Объединение только после явного нажатия «Добавить прогресс».
      try {
        preview = await invoke<BackupInfo>("progress_preview", { text: value });
        pasted = value;
        includeDrafts = preview.drafts > 0;
        transfer = "file";
      } catch (error) {
        transferNote = String(error);
      }
    }
  }

  onMount(() => {
    function result(event: Event) {
      const { status, data } = (event as CustomEvent).detail;
      receiveFile(status, data);
    }
    window.addEventListener("rusty-file", result);
    return () => window.removeEventListener("rusty-file", result);
  });

  async function saveFile() {
    try {
      if (window.RustyBoltSystem) window.RustyBoltSystem.progressFile(await exportProgress(withDrafts));
      else await receiveFile("saved", await invoke<string>("progress_file", { drafts: withDrafts }));
      withDrafts = false;
    } catch { receiveFile("error", ""); }
  }

  async function readFile(file: File | undefined) {
    if (!file) return;
    try {
      if (file.size > 2097152) throw new Error();
      receiveFile("read", await file.text());
    } catch { receiveFile("error", ""); }
    finally { filePicker.value = ""; }
  }

  /** Показывает код прогресса этого устройства. */
  async function showCode() {
    restored = null;
    transferNote = "";
    try {
      code = await exportProgress();
      transfer = "give";
    } catch (error) {
      transferNote = String(error);
    }
  }

  /** Кладёт код в буфер обмена — туда, откуда его можно вставить в другом месте. */
  async function copyCode() {
    try {
      await navigator.clipboard.writeText(code);
      transferNote = "Скопировано. Теперь вставь код на другом устройстве: Настройки → Синхронизация → «Вставить код».";
    } catch {
      // Буфер обмена недоступен: код можно выделить в поле и скопировать самому.
      transferNote = "Не получилось скопировать само. Выдели текст в поле и скопируй его.";
    }
  }

  /** Прибавляет прогресс из вставленного кода. */
  async function takeCode() {
    transferNote = "";
    try {
      restored = null;
      await importProgress(pasted);
      pasted = "";
      transfer = "closed";
      transferNote = "Прогресс добавлен.";
    } catch (error) {
      transferNote = String(error);
    }
  }

  async function takeFile() {
    if (restoring || !preview || sync.sending) return;
    restoring = true;
    try {
      const result = await restoreBackup(pasted, includeDrafts);
      closeTransfer();
      restored = result;
      transferNote = "Прогресс добавлен.";
    } catch (error) {
      transferNote = String(error);
    } finally {
      restoring = false;
    }
  }

  function closeTransfer() {
    preview = restored = null;
    fileError = savedFile = false;
    transfer = "closed";
    transferNote = "";
    pasted = "";
  }

  /** Открывает ссылку в браузере системы. Само приложение в сеть не выходит. */
  async function open(url: string) {
    linkProblem = "";
    try {
      await openUrl(url);
    } catch {
      // Технический текст ошибки новичку ничего не скажет. Полезнее показать адрес:
      // его можно открыть в браузере самому.
      linkProblem = url;
    }
  }

  // --- Замечания к урокам -------------------------------------------------------

  // Открыт ли список замечаний.
  let notesOpen = $state(false);
  // Что сказать после действия с замечаниями: «Скопировано» или текст ошибки.
  let notesNote = $state("");

  /** Кладёт все замечания одним текстом в буфер обмена. */
  async function copyNotes() {
    try {
      await navigator.clipboard.writeText(notesText(version));
      notesNote = tr("Скопировано. Текст можно вставить в сообщение об ошибке на GitHub.", "Copied. You can paste your feedback into a GitHub issue.");
    } catch {
      notesNote = tr("Не получилось скопировать само. Открой список, выдели текст и скопируй его.", "Couldn’t copy automatically. Open the list, select the text and copy it manually.");
    }
  }

  /** Открывает в браузере заявку на GitHub с замечаниями. */
  async function sendNotes() {
    notesNote = "";
    try {
      await openUrl(issueUrl(version));
    } catch {
      // Адрес заявки очень длинный, показывать его незачем. Проще скопировать
      // замечания и создать заявку самому.
      notesNote = tr("Не получилось открыть браузер. Скопируй замечания кнопкой «Скопировать» и вставь их в новую заявку на странице проекта на GitHub.", "Couldn’t open the browser. Copy your feedback and paste it into a new issue on the project’s GitHub page.");
    }
  }

  // Не получилось ли стереть прогресс.
  let resetProblem = $state("");

  async function wipeProgress() {
    resetProblem = "";
    confirmReset = false;
    try {
      await resetProgress();
      clearReview();
    } catch (error) {
      resetProblem = String(error);
    }
  }

  const tabs = $derived([
    ["view", tr("Внешний вид", "Appearance"), tr("Тема, масштаб и движение", "Theme, zoom and motion")],
    ["read", tr("Чтение и код", "Reading and code"), tr("Шрифты, размеры и отступы", "Fonts, sizes and indentation")],
    ["keys", tr("Клавиатура", "Keyboard"), tr("Ввод кода и оформление клавиш", "Typing and key styles")],
    ["rusty", "Rusty", window.RustyBoltSystem ? tr("Гардероб и напоминания", "Outfits and reminders") : tr("Гардероб, реплики и праздники", "Outfits, greetings and holidays")],
    ["sync", tr("Синхронизация", "Sync"), tr("Перенос между телефоном и ПК", "Sync your phone and computer")],
    ["progress", tr("Прогресс", "Progress"), tr("Статистика и сброс курса", "Statistics and course reset")],
    ["language", tr("Язык", "Language"), tr("Язык приложения и уроков", "App and lesson language")],
    ["notes", tr("Замечания к урокам", "Lesson feedback"), tr("Список и отправка замечаний", "Review and send feedback")],
    ["updates", tr("Обновления", "Updates"), tr("Версия и проверка GitHub", "Version and GitHub updates")],
    ["about", tr("О приложении", "About"), tr("Версия, лицензии и сброс настроек", "Version, licenses and reset")],
  ]);
  const selected = $derived(tabs.find(([id]) => id === page.url.searchParams.get("tab")));
  // При увеличении интерфейса панель может скрыться посреди движения ползунка.
  let adjusting = $state(false);
  const active = $derived(selected?.[0] ?? (shell.wide || adjusting ? "view" : ""));
  let scroller = $state<HTMLElement>();
  $effect(() => {
    void active;
    closeTransfer();
    confirmReset = false;
    scroller?.scrollTo(0, 0);
  });
</script>

<svelte:head>
  <title>{tr("Настройки", "Settings")} — Rusty Bolt</title>
</svelte:head>

<Screen bind:scroller>
  {#snippet speech()}
    <p class="ask">{tr("Настройки", "Settings")}</p>
    <p>{selected?.[2] ?? tr("Изменения сохраняются на этом устройстве.", "Changes are saved on this device.")}</p>
  {/snippet}

  <div class="settings" class:split={shell.wide}>
    {#if shell.wide || !active}
      <nav aria-label={tr("Разделы настроек", "Settings sections")}>
        {#each tabs as [id, label, about]}
          <a href="/settings?tab={id}" aria-current={active === id ? "page" : undefined}>
            <span>{label}{#if !shell.wide}<small>{about}</small>{/if}</span>
            {#if !shell.wide}<Icon name="arrow" size="1rem" />{/if}
          </a>
        {/each}
      </nav>
    {:else}
      <a class="back" onclick={() => adjusting = false} href="/settings">{tr("← Все настройки", "← All settings")}</a>
    {/if}
    {#if active === "view"}
    <section>
      <h2>{tr("Внешний вид", "Appearance")}</h2>
      {#if !window.RustyBoltSystem}
        <div class="row stack">
          <label class="name" for="zoom">{tr("Масштаб интерфейса", "Interface scale")} · {settings.zoom} %
            <small>{tr("100 % подстраивается под окно. В маленьком окне увеличение ограничено. Ctrl + плюс или минус, Ctrl + 0 для сброса.", "100% fits the window. Small windows limit how far you can zoom in. Use Ctrl and + or − to zoom, Ctrl + 0 to reset.")}</small>
          </label>
          <div class="zoom">
            <input id="zoom" type="range" min="75" max="175" step="5" value={settings.zoom}
              oninput={(event) => { adjusting = true; setSetting("zoom", event.currentTarget.valueAsNumber); }} />
            <button type="button" class="act" onclick={() => setSetting("zoom", 100)}>{tr("Авто", "Auto")}</button>
          </div>
        </div>
      {/if}
      <div class="row stack">
        <span class="name">{tr("Тема", "Theme")}</span>
        <Choice label={tr("Тема", "Theme")} options={THEMES} value={settings.theme} onpick={(id) => setSetting("theme", id)} />
      </div>
      <div class="row">
        <span class="name">{tr("Меньше движения", "Reduce motion")}<small>{tr("Rusty стоит спокойно, экраны сменяются без выезда", "Rusty stays still and screens switch without sliding")}</small></span>
        <Toggle label={tr("Меньше движения", "Reduce motion")} on={settings.calm} onflip={() => setSetting("calm", !settings.calm)} />
      </div>
    </section>
    {/if}

    {#if active === "read"}
    <section>
      <h2>{tr("Чтение и код", "Reading and code")}</h2>
      <div class="row stack">
        <span class="name">{tr("Шрифт текста", "Text font")}</span>
        <Choice label={tr("Шрифт текста", "Text font")} options={TEXT_FONTS} value={settings.font} onpick={(id) => setSetting("font", id)} />
      </div>
      <div class="row stack">
        <span class="name">{tr("Размер текста уроков", "Lesson text size")}</span>
        <Choice label={tr("Размер текста уроков", "Lesson text size")} options={SIZES} value={settings.textSize} onpick={(id) => setSetting("textSize", id)} />
      </div>
      <div class="preview">
        <span>{tr("Rusty изучает переменные.", "Rusty is learning about variables.")}</span>
        <code>let bolts = 5;</code>
      </div>
      <div class="row stack">
        <span class="name">{tr("Шрифт кода", "Code font")}</span>
        <Choice label={tr("Шрифт кода", "Code font")} options={CODE_FONTS} value={settings.codeFont} onpick={(id) => setSetting("codeFont", id)} />
      </div>
      <div class="row stack">
        <span class="name">{tr("Размер кода", "Code size")}</span>
        <Choice label={tr("Размер кода", "Code size")} options={SIZES} value={settings.codeSize} onpick={(id) => setSetting("codeSize", id)} />
      </div>
      <div class="row">
        <span class="name">{tr("Автоотступ", "Auto-indent")}<small>{tr("Новая строка начинается с того же отступа, а после «{» — на шаг глубже", "Keep the current indentation on new lines and indent one level further after {")}</small></span>
        <Toggle label={tr("Автоотступ", "Auto-indent")} on={settings.autoIndent} onflip={() => setSetting("autoIndent", !settings.autoIndent)} />
      </div>
    </section>
    {/if}

    {#if active === "keys"}
    <section>
      <h2>{tr("Клавиатура", "Keyboard")}</h2>
      {#if finger}
        <div class="row stack">
          <span class="name">{tr("Чем набирать код", "Keyboard for coding")}</span>
          <Choice label={tr("Чем набирать код", "Keyboard for coding")} options={KEYBOARDS} value={settings.keyboard} onpick={(id) => setSetting("keyboard", id)} />
        </div>
      {:else}
        <div class="row">
          <span class="name"
            >{tr("Клавиатура приложения на экране", "On-screen keyboard")}<small>{tr("На компьютере есть настоящая клавиатура, поэтому экранная выключена", "The on-screen keyboard is off by default on computers")}</small></span
          >
          <Toggle
            label={tr("Клавиатура приложения на экране", "On-screen keyboard")}
            on={settings.screenKeyboard}
            onflip={() => setSetting("screenKeyboard", !settings.screenKeyboard)}
          />
        </div>
      {/if}
      <div class="row stack">
        <span class="name">{tr("Оформление клавиатуры приложения", "App keyboard style")}</span>
        <div class="looks">
          {#each KEYBOARD_LOOKS as look (look.id)}
            <button
              type="button"
              class="look look-{look.id}"
              class:on={settings.keyboardLook === look.id}
              aria-pressed={settings.keyboardLook === look.id}
              onclick={() => setSetting("keyboardLook", look.id)}
            >
              <!-- Маленький рисунок клавиатуры в этом оформлении. -->
              <span class="keys" aria-hidden="true">
                <i class="sym">&#123;</i><i class="sym">&#125;</i><i class="sym">;</i><i class="sym">!</i>
                <i>q</i><i>w</i><i>e</i><i>r</i>
              </span>
              <span class="look-name">{look.name}</span>
              <small>{look.about}</small>
            </button>
          {/each}
        </div>
      </div>
      <div class="row">
        <span class="name">{tr("Крупные клавиши", "Large keys")}<small>{tr("Клавиши клавиатуры приложения выше", "Make the app keyboard keys taller")}</small></span>
        <Toggle label={tr("Крупные клавиши", "Large keys")} on={settings.bigKeys} onflip={() => setSetting("bigKeys", !settings.bigKeys)} />
      </div>
      <div class="row stack last">
        <span class="name">{tr("Попробуй здесь", "Try it here")}<small>{tr("В этом поле видно шрифт и размер кода. Поставь в него курсор, чтобы проверить клавиатуру", "Preview the code font and size here. Select the field to try the keyboard.")}</small></span>
        <CodeEditor bind:value={() => sample, (value) => sampleDraft = value} label={tr("Поле для пробы настроек", "Keyboard test field")} />
      </div>
    </section>
    {/if}

    {#if active === "language"}
    <section>
      <h2>{tr("Язык", "Language")}</h2>
      <div class="row">
        <span class="name">{tr("Язык приложения и уроков", "App and lesson language")}</span>
        <LanguageMenu />
      </div>
      <p>{tr("Все уроки доступны на обоих языках. При смене языка меняются примеры и вывод программ. Прогресс сохраняется.", "All lessons are available in both languages. Code examples and program output switch languages with you. You keep your progress.")}</p>
    </section>
    {/if}

    {#if active === "rusty"}
    <section>
      <h2>Rusty</h2>
      <Wardrobe />
      <Reminder />
      <div class="row">
        <span class="name">{tr("Заставка при запуске", "Welcome screen")}<small>{tr("Ржавый Rusty и кнопка «Начать»", "Show Rusty and the Start button at launch")}</small></span>
        <Toggle label={tr("Заставка при запуске", "Welcome screen")} on={settings.welcome} onflip={() => setSetting("welcome", !settings.welcome)} />
      </div>
      <div class="row">
        <span class="name">{tr("Реплики Rusty", "Rusty’s comments")}<small>{tr("Короткие фразы на главном экране", "Short messages on the home screen")}</small></span>
        <Toggle label={tr("Реплики Rusty", "Rusty’s comments")} on={settings.chatter} onflip={() => setSetting("chatter", !settings.chatter)} />
      </div>
      <div class="row">
        <span class="name">{tr("Праздничные шапки", "Holiday hats")}<small>{tr("Rusty выбирает головной убор по календарю устройства", "Rusty chooses a hat based on your device’s date")}</small></span>
        <Toggle label={tr("Праздничные шапки", "Holiday hats")} on={settings.festive} onflip={() => setSetting("festive", !settings.festive)} />
      </div>
      <a class="act" href="/dev/mascot">{tr("Посмотреть эмоции Rusty", "See Rusty’s moods")}</a>
    </section>
    {/if}
    {#if active === "sync"}
    <section>
      <h2>{tr("Синхронизация", "Sync")}</h2>
      <SyncPanel />
      <div class="row">
        <span class="name"
          >{#if transfer === "file"}
            {tr("Восстановление из файла", "Restore from file")}
            <small>{tr("Проверь содержимое перед добавлением.", "Review the contents before merging.")}</small>
          {:else}
            {tr("Перенос кодом", "Transfer by code")}
            <small>{tr("Скопируй код и вставь его на другом устройстве. Прогресс объединится. Черновики в код не входят.", "Copy the code and paste it on your other device to merge progress. The code leaves out drafts.")}</small>
          {/if}</span
        >
        {#if transfer === "closed"}
          <span class="pair">
            <button type="button" class="act" onclick={showCode}>{tr("Показать код", "Show code")}</button>
            <button type="button" class="act" onclick={() => ((transfer = "take"), (transferNote = ""))}>{tr("Вставить код", "Paste code")}</button>
          </span>
        {:else}
          <button type="button" class="act" disabled={restoring} onclick={closeTransfer}>{tr("Закрыть", "Close")}</button>
        {/if}
      </div>
      {#if transfer === "closed"}
        <div class="row">
          <span class="name">{tr("Включить черновики в файл", "Include drafts in the file")}
            <small>{tr("В файл попадут ответы и твой код. Ключ пары всегда остаётся на устройстве.", "This adds your answers and code. The pairing key always stays on your device.")}</small>
          </span>
          <Toggle label={tr("Включить черновики в файл", "Include drafts in the file")} on={withDrafts} onflip={() => withDrafts = !withDrafts} />
        </div>
        <div class="row">
          <span class="name">{tr("Резервная копия", "Backup")}
            <small>{tr("Файл JSON не зашифрован. Храни его в надёжном месте. Перед восстановлением можно проверить содержимое.", "The JSON file is unencrypted. Keep it somewhere safe. You can review it before restoring.")}</small>
          </span>
          <span class="pair">
            <button type="button" class="act" onclick={saveFile}>{tr("Сохранить файл", "Save file")}</button>
            <button type="button" class="act" onclick={() => window.RustyBoltSystem ? window.RustyBoltSystem.progressFile("") : filePicker.click()}>{tr("Открыть файл", "Open file")}</button>
          </span>
        </div>
        <input hidden type="file" accept=".json,application/json" bind:this={filePicker} onchange={event => readFile(event.currentTarget.files?.[0])} />
        {#if fileError}<p role="status">{tr("Не удалось открыть или сохранить файл. Проверь доступ и размер до 2 МБ.", "Couldn’t open or save the file. Check permissions and the 2 MB limit.")}</p>{/if}
        {#if savedFile}<p role="status" style="overflow-wrap:anywhere">{tr("Файл сохранён.", "File saved.")} {filePath}</p>{/if}
      {/if}
      {#if transfer === "file" && preview}
        <div class="transfer">
          <strong>{tr("В резервной копии", "Backup contents")}</strong>
          <span>{tr(`Пройдено уроков · ${preview.lessons}. Дней занятий · ${preview.days}.`, `Completed lessons · ${preview.lessons}. Study days · ${preview.days}.`)}</span>
          {#if preview.drafts > 0}
            <div class="row">
              <span class="name">{tr("Восстановить черновики", "Restore drafts")} · {preview.drafts}</span>
              <Toggle label={tr("Восстановить черновики", "Restore drafts")} on={includeDrafts} onflip={() => includeDrafts = !includeDrafts} disabled={restoring} />
            </div>
          {/if}
          {#if preview.skipped}
            <small>{tr(`Пропустим черновиков · ${preview.skipped}. Урок уже пройден, есть свой черновик или версия урока отличается.`, `Drafts to skip · ${preview.skipped}. The lesson is already complete, already has a draft, or differs from this version.`)}</small>
          {/if}
          <small>{tr("Пройденные уроки и местные черновики останутся на устройстве.", "Your completed lessons and local drafts will be kept.")}</small>
          <button type="button" class="act strong" disabled={restoring || sync.sending} onclick={takeFile}>{tr("Добавить прогресс", "Merge progress")}</button>
        </div>
      {:else if transfer === "give"}
        <div class="transfer">
          <textarea class="code-box" readonly rows="4" aria-label={tr("Код прогресса этого устройства", "Progress code from this device")} onfocus={(event) => event.currentTarget.select()}
            >{code}</textarea
          >
          <button type="button" class="act strong" onclick={copyCode}>{tr("Скопировать", "Copy")}</button>
        </div>
      {:else if transfer === "take"}
        <div class="transfer">
          <textarea class="code-box" rows="4" aria-label={tr("Код прогресса с другого устройства", "Progress code from another device")} placeholder={tr("Вставь сюда код с другого устройства", "Paste the code from your other device here")} bind:value={pasted}
          ></textarea>
          <button type="button" class="act strong" disabled={pasted.trim() === ""} onclick={takeCode}>{tr("Добавить прогресс", "Merge progress")}</button>
        </div>
      {/if}
      {#if transferNote}
        <p class="note" role="status">{statusText(transferNote)}
          {#if restored && (restored.drafts || restored.skipped)}
            {tr(`Восстановлено черновиков · ${restored.drafts}. Пропущено · ${restored.skipped}.`, `Drafts restored · ${restored.drafts}. Skipped · ${restored.skipped}.`)}
          {/if}
        </p>
      {/if}
    </section>
    {/if}
    {#if active === "progress"}
    <section>
      <h2>{tr("Прогресс", "Progress")}</h2>
      {#if progress.problem || progress.view.problem}
        <!-- Прогресс не удаётся прочитать или записать: говорим об этом прямо. -->
        <div class="row">
          <span class="name warn"
            >{tr("Прогресс сейчас не сохраняется", "Progress isn’t being saved")}<small>{statusText(progress.problem || progress.view.problem || "")}</small></span
          >
        </div>
      {/if}
      <div class="row">
        <span class="name"
          >{tr("Пройдено уроков: ", "Lessons completed: ")}{done} {tr("из", "of")} {course.lessons.length}<small
            >{tr("Серия: ", "Streak: ")}{daysText(progress.view.streak.current)}. {tr("Достижения", "Achievements")}: {earnedCount()} {tr("из", "of")} {progress.view.achievements.length}</small
          ></span
        >
        <a class="act" href="/achievements">{tr("Успехи", "Achievements")}</a>
      </div>
      <div class="row">
        <span class="name">{tr("Начать курс заново", "Restart the course")}<small>{tr("Стирает прогресс, серию дней, достижения и список ошибок. Вернуть их будет нельзя", "Permanently delete your progress, streak, achievements and mistake history. This can’t be undone.")}</small></span>
        {#if sync.pair}
          <a class="act" href="/settings?tab=sync">{tr("Сначала отвяжи устройство", "Unpair your device first")}</a>
        {:else if confirmReset}
          <span class="pair">
            <button type="button" class="act" onclick={() => (confirmReset = false)}>{tr("Отмена", "Cancel")}</button>
            <button type="button" class="act strong" onclick={wipeProgress}>{tr("Да, стереть", "Yes, delete")}</button>
          </span>
        {:else}
          <button type="button" class="act" disabled={!anyProgress} onclick={() => (confirmReset = true)}>{tr("Сбросить", "Reset")}</button>
        {/if}
      </div>
      {#if resetProblem}<p class="note" role="status">{tr("Не получилось стереть прогресс: ", "Couldn’t delete progress: ")}{statusText(resetProblem)}</p>{/if}
    </section>
    {/if}

    {#if active === "notes"}
    <section>
      <h2>{tr("Замечания к урокам", "Lesson feedback")}</h2>
      <div class="row">
        <span class="name"
          >{tr("Замечаний", "Entries")} · {notes.list.length}<small
            >{tr("В уроке нажми флажок в правом верхнем углу — и место, где ошибка или непонятно, запишется сюда. Замечания хранятся на этом устройстве и сами никуда не отправляются", "Use the flag in the top right of a lesson to save feedback here. It stays on this device until you choose to share it.")}</small
          ></span
        >
        {#if notes.list.length > 0}
          <button type="button" class="act" aria-expanded={notesOpen} onclick={() => (notesOpen = !notesOpen)}>
            {notesOpen ? tr("Скрыть", "Hide") : tr("Показать", "Show")}
          </button>
        {/if}
      </div>
      {#if notesOpen && notes.list.length > 0}
        <ul class="notes">
          {#each notes.list as note, index (index)}
            <li class="note-item">
              <span class="name"
                >{note.title} · {tr(`экран ${note.screen} из ${note.screens}`, `screen ${note.screen} of ${note.screens}`)}<small>{note.heading}</small><small
                  >{kindName(note.kind)}{note.text.trim() ? `: ${note.text.trim()}` : ""}</small
                ></span
              >
              <button type="button" class="act" aria-label={tr("Удалить замечание", "Delete entry")} onclick={() => removeNote(index)}>{tr("Удалить", "Delete")}</button>
            </li>
          {/each}
        </ul>
      {/if}
      {#if notes.list.length > 0}
        <div class="row">
          <span class="name">{tr("Передать замечания", "Share feedback")}<small>{tr("Скопировать одним текстом или открыть заявку на странице проекта на GitHub — она откроется в браузере", "Copy all entries or open a draft issue on GitHub in your browser.")}</small></span>
          <span class="pair">
            <button type="button" class="act strong" onclick={copyNotes}>{tr("Скопировать", "Copy")}</button>
            <button type="button" class="act" onclick={sendNotes}>{tr("Заявка", "Open issue")}</button>
          </span>
        </div>
        {#if notesNote}<p class="note" role="status">{notesNote}</p>{/if}
        <div class="row">
          <span class="name">{tr("Очистить список", "Clear list")}<small>{tr("Когда замечания переданы, их можно удалить", "You can delete the entries after sharing them.")}</small></span>
          <button type="button" class="act" onclick={() => (clearNotes(), (notesOpen = false), (notesNote = ""))}>{tr("Очистить", "Clear")}</button>
        </div>
      {/if}
    </section>
    {/if}

    {#if active === "updates"}
    <section>
      <h2>{tr("Обновления", "Updates")}</h2>
      <Updates {version} />
    </section>
    {/if}

    {#if active === "about"}
    <section>
      <h2>{tr("О приложении", "About")}</h2>
      <div class="row">
        <span class="name"
          >Rusty Bolt{version ? ` ${version}` : ""}<small
            >{tr("Бесплатное и открытое приложение. Лицензия GPL-3.0-or-later. Неофициальный проект, с проектом Rust не связан", "Free and open source under GPL-3.0-or-later. Independent of the Rust project.")}</small
          ></span
        >
      </div>
      <div class="row">
        <span class="name">{tr("Источники и лицензии", "Sources and licenses")}<small>{tr("В каждом уроке есть ссылки на источники. Примеры кода проверены компилятором Rust.", "Each lesson links to its sources. The code examples were tested with the Rust compiler.")}</small></span>
        <button type="button" class="act" aria-expanded={creditsOpen} onclick={() => (creditsOpen = !creditsOpen)}>
          {creditsOpen ? tr("Скрыть", "Hide") : tr("Показать", "Show")}
        </button>
      </div>
      {#if creditsOpen}
        <ul class="credits">
          {#each CREDITS as credit (credit.name)}
            <li>
              <button type="button" class="credit" onclick={() => open(credit.url)}>
                <span class="name">{credit.name}<small>{credit.what}. {credit.license}</small></span>
                <span class="out"><Icon name="link" size="1.125rem" /></span>
              </button>
            </li>
          {/each}
        </ul>
        {#if linkProblem}<p class="problem">{tr("Не получилось открыть браузер. Адрес страницы:", "Couldn’t open the browser. Page address:")} {linkProblem}</p>{/if}
      {/if}
      <div class="row">
        <span class="name">{tr("Rusty: настроения и анимации", "Rusty’s moods and animations")}<small>{tr("Служебный экран «Витрина маскота»", "Mascot preview for testing")}</small></span>
        <a class="act" href="/dev/mascot">{tr("Открыть", "Open")}</a>
      </div>
      <div class="row">
        <span class="name">{tr("Вернуть настройки по умолчанию", "Restore default settings")}<small>{tr("Настройки хранятся только на этом устройстве. Прогресс не стирается", "Settings are stored only on this device. Your progress will be kept.")}</small></span>
        <button type="button" class="act" onclick={resetSettings}>{tr("Вернуть", "Restore")}</button>
      </div>
    </section>
    {/if}
  </div>
</Screen>

<style>
  .settings {
    display: flex;
    flex-direction: column;
    gap: 1.625rem;
  }

  .split { display: grid; grid-template-columns: 11rem minmax(0, 1fr); gap: 1.15rem; align-items: start; }
  nav { display: grid; gap: .25rem; }
  nav a, .back {
    color: var(--text);
    text-decoration: none;
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: .9rem;
    font-weight: 600;
    padding: .65rem .55rem;
    border-radius: .65rem;
    overflow-wrap: anywhere;
  }
  nav small { display: block; margin-top: .18rem; }
  nav a:hover, nav a[aria-current] { background: var(--accent-soft); }
  nav a[aria-current] { box-shadow: inset 3px 0 var(--accent); }
  .back { color: var(--accent); padding: 0; }
  .zoom, .preview { display: flex; gap: .7rem; }
  .zoom input { flex: 1; min-width: 0; accent-color: var(--accent); }
  .preview { flex-direction: column; padding: 1rem; border-radius: .8rem; background: var(--panel); }
  .preview span { font-size: calc(1rem * var(--text-scale)); }
  .preview code { font: calc(.9rem * var(--code-scale)) var(--mono); }
  section {
    min-width: 0;
    overflow-wrap: anywhere;
    container-type: inline-size;
    display: flex;
    flex-direction: column;
  }

  h2 {
    margin: 0 0 0.25rem;
    font-size: 0.75rem;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--accent);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    min-height: 3.5rem;
    padding: 0.5rem 0;
    border-bottom: 1px solid var(--line);
  }

  /* Название сверху, выбор под ним: так длинные варианты помещаются на телефоне. */
  .row.stack {
    flex-direction: column;
    align-items: stretch;
    justify-content: center;
    gap: 0.5rem;
    padding: 0.75rem 0;
  }

  .row.last {
    border-bottom: none;
  }

  .name {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
    font-weight: 600;
  }

  small {
    font-size: 0.8125rem;
    font-weight: 400;
    line-height: 1.4;
    color: var(--muted);
  }

  .act {
    max-width: 100%;
    flex: none;
    display: inline-flex;
    align-items: center;
    box-sizing: border-box;
    min-height: 2.375rem;
    padding: 0.375rem 0.875rem;
    border: 1.5px solid var(--line);
    border-radius: 0.6875rem;
    background-color: var(--bg);
    color: var(--text);
    font: inherit;
    font-size: 0.875rem;
    font-weight: 700;
    text-decoration: none;
    cursor: pointer;
    transition: border-color 140ms;
  }

  .act:disabled {
    color: var(--muted);
    cursor: default;
    opacity: 0.6;
  }

  /* Кнопка, которая подтверждает необратимое действие. */
  .act.strong {
    border-color: var(--accent);
    color: var(--accent);
  }

  .pair {
    max-width: 100%;
    flex-wrap: wrap;
    display: flex;
    gap: 0.5rem;
  }

  /* Предупреждение: прогресс не сохраняется. */
  .name.warn {
    color: var(--accent);
  }

  /* Перенос прогресса: поле с кодом и кнопка под ним. */
  .transfer {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.5rem;
    padding: 0.75rem 0;
    border-bottom: 1px solid var(--line);
  }

  .code-box {
    box-sizing: border-box;
    width: 100%;
    padding: 0.625rem 0.75rem;
    border: 1.5px solid var(--line);
    border-radius: 0.75rem;
    background-color: var(--panel);
    color: var(--text);
    font-family: var(--mono);
    font-size: 0.75rem;
    line-height: 1.45;
    resize: vertical;
    /* Код — одна длинная строка без пробелов: переносим её где придётся. */
    word-break: break-all;
  }

  .code-box:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }

  .note {
    margin: 0;
    padding: 0.5rem 0;
    font-size: 0.875rem;
    color: var(--muted);
  }

  /* На узком экране две кнопки в строке не помещаются рядом с названием. */
  @container (max-width: 38rem) {
    .row:has(.pair), .row:has(a[href="/settings?tab=sync"]) {
      flex-direction: column;
      align-items: stretch;
    }
    .row:has(.pair) .pair {
      justify-content: flex-end;
    }
  }

  @media (hover: hover) {
    .act:hover:not(:disabled) {
      border-color: var(--accent);
    }
  }

  /* Оформления клавиатуры: три карточки с маленьким рисунком клавиш. */
  .looks {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 0.5rem;
  }

  .look {
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
    padding: 0.5rem;
    border: 1.5px solid var(--line);
    border-radius: 0.75rem;
    background-color: var(--bg);
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: border-color 140ms;
  }

  .look.on {
    border-color: var(--accent);
    box-shadow: 0 0 0 1px var(--accent);
  }

  .look-name {
    font-size: 0.875rem;
    font-weight: 700;
  }

  .look small {
    font-size: 0.75rem;
  }

  /* Рисунок клавиатуры. Цвета повторяют src/lib/keyboard/CodeKeyboard.svelte. */
  .keys {
    --kb-bg: var(--panel);
    --key-bg: var(--bg);
    --key-text: var(--text);
    --sym-bg: var(--accent-soft);
    --sym-text: var(--accent-dark);

    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 3px;
    padding: 5px;
    border-radius: 0.5rem;
    background-color: var(--kb-bg);
    border: 1px solid var(--line);
  }

  .look-terminal .keys {
    --kb-bg: #0c0d0e;
    --key-bg: #22262b;
    --key-text: #eef1f4;
    --sym-bg: #2e1f17;
    --sym-text: #f3a676;
  }

  .look-rust .keys {
    --sym-bg: var(--accent);
    --sym-text: var(--on-accent);
  }

  :global([data-theme="dark"]) .look-plain .keys {
    --sym-text: var(--code-macro);
  }

  .keys i {
    display: grid;
    place-items: center;
    height: 1.25rem;
    border-radius: 4px;
    background-color: var(--key-bg);
    color: var(--key-text);
    font-family: var(--mono);
    font-size: 0.6875rem;
    font-style: normal;
  }

  .keys i.sym {
    background-color: var(--sym-bg);
    color: var(--sym-text);
    font-weight: 700;
  }

  /* На узком экране карточки оформлений идут столбиком. */
  @container (max-width: 26rem) {
    .looks {
      grid-template-columns: 1fr;
    }
    .look {
      flex-direction: row;
      align-items: center;
      flex-wrap: wrap;
    }
    .keys {
      width: 6rem;
    }
    .look small {
      flex-basis: 100%;
    }
  }

  /* Список замечаний к урокам. */
  .notes {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .note-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.625rem 0;
    border-bottom: 1px solid var(--line);
  }

  .note-item .name {
    font-size: 0.9375rem;
  }

  /* Список источников. */
  .credits {
    list-style: none;
    margin: 0;
    padding: 0.5rem 0;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    border-bottom: 1px solid var(--line);
  }

  .credit {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    box-sizing: border-box;
    width: 100%;
    padding: 0.625rem 0.875rem;
    border: 1.5px solid var(--line);
    border-radius: 0.75rem;
    background-color: var(--bg);
    color: var(--text);
    font: inherit;
    font-size: 0.9375rem;
    text-align: left;
    cursor: pointer;
    transition: border-color 140ms;
  }

  @media (hover: hover) {
    .credit:hover {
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
</style>
