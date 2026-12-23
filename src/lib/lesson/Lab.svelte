<script lang="ts">
  import { settings } from "$lib/settings.svelte";
  import { tr } from "$lib/language";
  import { englishExample, lessonText } from "./english";
  import { page as route } from "$app/state";
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { keyboard } from "$lib/keyboard/keyboard.svelte";
  import type { LessonView } from "./api";
  import CodeEditor from "./CodeEditor.svelte";
  import Assembly from "./Assembly.svelte";
  import Inspection from "./Inspection.svelte";
  import { assembly, checkResults, programFor, englishStamping, inspection, practices, stamping } from "./workshop";
  import Terminal from "./Terminal.svelte";

  type Output = { stage: "compile" | "run"; success: boolean; stdout: string; stderr: string };
  type Example = { id: string; title: string; code: string };
  const key = "rusty-bolt.lab.";
  // У локализованных программ свои черновики. Старый ключ остаётся за русской версией.
  function draftKey(item: Example) {
    const localized = settings.language === "en" && !item.id.startsWith("workshop-") &&
      englishStarter(item) !== item.code;
    return key + (localized ? "en." : "") + item.id;
  }
  const phone = !!window.RustyBoltSystem;
  let samples = $state<Example[]>([]);
  let selected = $state("");
  const challenges: Record<string, { title: string; expected: string; prompt?: string }> = {
    "s0-01-first-program": { title: "Привет, Rusty!", expected: "Привет, Rusty!", prompt: "Замени приветствие внутри кавычек, оставь одну команду печати." },
    "s0-02-compiler-errors": { title: "Одна строка", expected: "Два", prompt: "Удали первую команду печати вместе с точкой с запятой." },
    "s0-04-variable": { title: "Корзина яблок", expected: "8", prompt: "Укажи восемь яблок. Сохрани печать переменной." },
    "s0-05-mutability": { title: "Новый счёт", expected: "Счёт: 5\nСчёт: 9", prompt: "Начни с пяти очков и измени значение на девять перед второй печатью." },
    "s0-06-data-types": { title: "Ещё не созрели", expected: "5 2.5 false B Rusty", prompt: "Укажи, что яблоки ещё не созрели, и замени сорт на B." },
    "s0-07-arithmetic": { title: "Делим поровну", expected: "15 12 120 7", prompt: "Раздели 56 на 8 вместо 7. Другие вычисления оставь прежними." },
    "s0-08-comments": { title: "Новая вывеска", expected: "Rusty", prompt: "Сохрани комментарий. Поменяй текст приветствия на имя Rusty." },
    "s0-09-project": { title: "Другой болт", expected: "Имя: Rusty\nДлина: 30 мм\nБлестит: true\nДней без ржавчины: 9\nЗавтра будет: 10", prompt: "Укажи длину 30 мм и начни с девяти дней без ржавчины. Сохрани расчёт на завтра." },
    "s1-01-tools": { title: "Пробный запуск", expected: "Инструменты на месте!" },
    "s1-02-cargo-project": { title: "Новая вывеска", expected: "Сегодня открыто" },
    "s1-04-shadowing": { title: "Резерв", expected: "5", prompt: "Из восьми болтов отложи три, сохрани второй let." },
    "s1-05-tuple": { title: "Заказ принят", expected: "15: false", prompt: "Замени значения пары на номер 15 и готовность false." },
    "s1-06-parameters": { title: "Одна этикетка", expected: "Готово", prompt: "Оставь один вызов label внутри main." },
    "s1-07-return": { title: "Стоимость партии", expected: "18", prompt: "Измени вычисление так, чтобы получить цену трёх деталей по шесть." },
    "s1-08-if": { title: "Мало гаек", expected: "true", prompt: "Уменьши запас до четырёх, сохрани условие." },
    "s1-09-branches": { title: "Платная доставка", expected: "3", prompt: "Укажи восемь деталей и проверь стоимость доставки." },
    "s1-10-loop": { title: "Сигнал", expected: "Стоп", prompt: "Убери печать внутри цикла, сохрани break и замени текст после цикла на Стоп." },
    "s1-11-while": { title: "Пустой ящик", expected: "Пусто", prompt: "Начни с нулевого остатка. Сохрани цикл без изменений." },
    "s1-12-for": { title: "Одна бирка", expected: "5", prompt: "Поменяй диапазон так, чтобы цикл напечатал только номер 5." },
    "s1-13-string": { title: "Номер бирки", expected: "А-7", prompt: "Сделай tag изменяемой и допиши к строке -7 через push_str перед печатью." },
    "s1-14-move": { title: "Две бирки", expected: "А и А", prompt: "Создай копию через clone и напечатай обе строки через пробелы со словом и между ними." },
    "s1-15-transfer": { title: "Сохрани оригинал", expected: "А\nА", prompt: "Передай копию в print_tag, а затем выведи исходную бирку в main." },
    "s1-16-borrow": { title: "Один читатель", expected: "А", prompt: "Оставь только одну команду печати через ссылку view." },
    "s1-17-mutable": { title: "Новая маркировка", expected: "А-42", prompt: "Измени номер, который добавляется через ссылку edit, на 42." },
    "s1-18-slices": { title: "Номер без названия", expected: "42", prompt: "Измени диапазон так, чтобы на экране остались только цифры." },
    "s1-19-utf8": { title: "Бирка без буквы", expected: "-42", prompt: "Убери из среза букву Я. Сохрани дефис и номер." },
    "s1-20-struct": { title: "Другой чертёж", expected: "8 × 30", prompt: "Создай болт диаметром 8 и длиной 30. Сохрани печать размеров." },
    "s1-21-fields": { title: "Замена диаметра", expected: "4 × 20", prompt: "Вместо изменения длины запиши в поле диаметра число 4." },
    "s1-22-shorthand": { title: "Короткая запись", expected: "6 x 30", prompt: "Сократи запись обоих полей и измени значение length на 30." },
    "s1-23-update": { title: "По образцу", expected: "10 x 20", prompt: "Задай для next диаметр 10, а длину возьми из base через две точки." },
    "s1-24-moved-field": { title: "Две бирки", expected: "M8 x 10", prompt: "Вместо count задай для next бирку M8. Возьми количество из base через две точки. Оставь печать нового ящика." },
    "s1-25-method": { title: "Четыре ящика", expected: "24", prompt: "Сложи результаты двух вызовов double для bin." },
    "s1-26-enum": { title: "Нет запаса", expected: "0", prompt: "Вызови stage для пустого склада." },
    "s1-27-match": { title: "Лампа отправки", expected: "8", prompt: "Для отправленного заказа выведи 8, для ожидающего оставь 0." },
    "s1-28-payload": { title: "Две коробки", expected: "12", prompt: "Замени пустую посылку на Packed с четырьмя деталями." },
    "s1-29-option": { title: "Пересчёт", expected: "16", prompt: "Покажи, что проверено и найдено 16 деталей." },
    "s1-30-if-let": { title: "Поставка", expected: "20", prompt: "Передай Some с числом 20 и выведи его через if let." },
    "s1-31-module": { title: "Дюжина пар", expected: "24", prompt: "Посчитай детали в 12 парах через stock::pairs." },
    "s1-32-use": { title: "Дополнительная пара", expected: "12", prompt: "Прибавь ещё один вызов pairs с аргументом 1." },
    "s1-33-vector": { title: "Один на старте", expected: "2", prompt: "В исходном списке оставь только 4. Сохрани push." },
    "s1-34-get": { title: "За пределами", expected: "-1", prompt: "Запроси индекс 8 и проверь запасную ветку." },
    "s1-35-sum": { title: "Две полки", expected: "24", prompt: "В сумме учти каждый ящик дважды, умножив его количество на 2." },
    "s1-36-append": { title: "Длина на бирке", expected: "M8-30", prompt: "После диаметра допиши -30 ещё одним вызовом push_str." },
    "s1-37-map": { title: "Другой ключ", expected: "0", prompt: "Не меняя insert, запроси ключ M10." },
    "s1-38-result": { title: "Некорректная запись", expected: "0", prompt: "Отправь на проверку −7. При ошибке выведи 0." },
    "s1-39-propagate": { title: "Две партии", expected: "15", prompt: "Прими партии из 10 и 5 деталей." },
    "s1-40-bounds": { title: "Запрос покупателя", expected: "0", prompt: "Запроси через get индекс 9 и выведи 0 при отсутствии элемента." },
    "s1-41-project": { title: "Новая поставка", expected: "12 / 2", prompt: "Замени числа в векторе на 7, −1, 0, −3, 5. Сохрани формат отчёта." },
    "s1-03-cargo-run": { title: "Закрываем мастерскую", expected: "До завтра!" },
  };
  const task = $derived.by(() => {
    const entry = challenges[selected];
    return entry && settings.language === "en"
      ? { ...entry, expected: englishExample(selected, entry.expected) } : entry;
  });
  const words = $derived(settings.language === "en" && task
    ? [...new Set(task.expected.match(/[А-Яа-яЁё]+(?: +[А-Яа-яЁё]+)*/g) ?? [])]
    : []);

  function sampleName(item: { id: string; title: string }) {
    switch (item.id) {
      case "blank": return tr(item.title, "Blank file");
      case "workshop-orders": return tr(item.title, "Practice · Workshop invoice");
      case "workshop-inspection": return tr(item.title, "Practice · Batch inspection");
      case "workshop-stamp": return tr(item.title, "Practice · Stamp a tag");
      case "workshop-assembly": return tr(item.title, "Practice · Assemble a bolt");
      default: return lessonText(item.id, item.title);
    }
  }
  let draft = $state<string | null>(null);
  let versions = $state<string[]>([]);
  let checking = $state(false);
  async function checkTools() {
    checking = true;
    try { versions = await invoke<string[]>("lab_versions", { english: settings.language === "en" }); }
    catch (e) { versions = [String(e)]; }
    finally { checking = false; }
  }

  let busy = $state(false);
  let warning = $state("");
  let status = $state("");
  let output = $state<Output | null>(null);
  let resultCode = $state("");
  let restoring = $state(false);
  let trusted = $state(false);
  const sample = $derived(samples.find(item => item.id === selected));

  // При смене языка меняются и проверочные данные. Старый вывод к ним не относится.
  $effect.pre(() => {
    if (!sample) return;
    const storageKey = draftKey(sample);
    const initial = starter(sample);
    restoring = false;
    output = null;
    trusted = false;
    draft = null;
    try {
      const saved = localStorage.getItem(storageKey);
      if (saved !== initial && saved !== sample.code && saved !== englishStarter(sample)) draft = saved;
    } catch { warning = tr("Черновики недоступны на этом устройстве.", "Drafts are unavailable on this device."); }
  });

  // Для переведённых примеров подставляем черновик выбранного языка.
  const code = $derived(draft ?? (sample ? starter(sample) : ""));
  const practice = $derived(selected === stamping.id && settings.language === "en"
    ? englishStamping : practices.find(item => item.id === selected));
  const program = $derived(practice ? programFor(code, practice) : code);
  const report = $derived(practice && output?.success && code === resultCode ? checkResults(output.stdout, practice, settings.language === "en") : null);

  function starter(item: Example) {
    if (settings.language !== "en") return item.code;
    return englishStarter(item);
  }

  function englishStarter(item: Example) {
    if (item.id === stamping.id) return item.code.replace("Допиши штамп здесь", "Add the stamp here");
    if (item.id === inspection.id) return item.code.replace("Добавь цикл и проверку здесь", "Add your loop and condition here");
    return englishExample(item.id, item.code);
  }

  function select(id: string) {
    const item = samples.find(item => item.id === id);
    if (!item) return;
    keyboard.open = false;
    restoring = trusted = false;
    output = null;
    status = "";
    selected = id;
    draft = null;
  }

  onMount(() => {
    void invoke<LessonView[]>("lesson_reference").then(lessons => {
      // Берём только целые программы из объяснений с проверенным выводом.
      for (const lesson of lessons) {
        const page = lesson.screens.find(s => s.kind === "page" && s.code?.includes("fn main()") &&
          s.output != null && !s.error);
        if (page?.kind === "page" && page.code) {
          samples.push({ id: lesson.id, title: lesson.title, code: page.code.trimEnd() });
        }
      }
      samples.push(...practices);
      samples.push({ id: "blank", title: "Чистый лист", code: "" });
      let last = "";
      try { last = localStorage.getItem(key + "current") ?? ""; } catch { /* Выберем первый пример. */ }
      const requested = route.url.searchParams.get("sample");
      select(samples.find(item => item.id === (requested ?? last))?.id ?? samples[0].id);
    }).catch(e => warning = String(e));
  });

  $effect(() => {
    if (!sample) return;
    // После изменения текста снова просим подтвердить запуск.
    trusted = false;
    try {
      localStorage.setItem(draftKey(sample), code);
      localStorage.setItem(key + "current", selected);
    } catch { warning = tr("Не удалось сохранить черновик. Скопируй код перед выходом.", "Couldn’t save your draft. Copy the code before leaving."); }
  });

  async function run() {
    if (!trusted || busy || phone || !code.trim()) return;
    busy = true;
    keyboard.open = false;
    output = null;
    status = "";
    resultCode = code;
    const language = settings.language;
    try {
      const result = await invoke<Output>("lab_run", { code: program, english: language === "en" });
      if (settings.language === language) output = result;
    }
    catch (e) { status = String(e); }
    finally { busy = false; }
  }

  async function playground() {
    try {
      await navigator.clipboard.writeText(program);
      status = tr("Код скопирован. Вставь его в редактор и нажми Run.", "Code copied. Paste it into the editor and select Run.");
    } catch {
      status = tr("Не удалось скопировать код. Выдели и скопируй его вручную.", "Couldn’t copy the code. Select and copy it manually.");
      return;
    }
    try { await openUrl("https://play.rust-lang.org/"); }
    catch { status = tr("Код скопирован. Открой https://play.rust-lang.org/ в браузере.", "Code copied. Open https://play.rust-lang.org/ in your browser."); }
  }
</script>

<div class="lab">
  {#if warning}<p role="alert">{warning}</p>{/if}
  {#if sample}
    {#if !phone}
      <details>
        <summary>{tr("Проверить установку Rust", "Check your Rust installation")}</summary>
        <p>{tr("Проверим, отвечают ли компилятор и Cargo на команду версии. Чтобы проверить сборку, запусти пример ниже.", "Check whether the compiler and Cargo report their versions. Run the example below to test a build.")}</p>
        <button disabled={checking || busy} onclick={checkTools}>{checking ? tr("Проверяю…", "Checking…") : tr("Показать версии", "Show versions")}</button>
        <div role="status">{#each versions as line}<p>{line}</p>{/each}</div>
        <a href="/lesson/s1-01-tools">{tr("Как установить Rust →", "How to install Rust →")}</a>
      </details>
    {/if}
    <label>{tr("Пример или задание", "Example or task")}
      <select value={selected} disabled={busy} onchange={event => select(event.currentTarget.value)}>
        {#each samples as item}<option value={item.id}>{sampleName(item)}</option>{/each}
      </select>
    </label>
    <small>{tr("У каждого примера свой черновик на этом устройстве. Уроки и серия дней не меняются.", "Each example has its own draft on this device. Practice doesn’t change your lessons or streak.")}</small>
    {#if practice?.id === inspection.id}
      <Inspection />
    {:else if practice?.id === assembly.id}
      <Assembly />
    {:else if practice?.id === stamping.id}
      <div class="task">
        <strong>{tr("Штамп на бирке", "Stamp a tag")}</strong>
        <p>{tr("Дополни функцию stamp. Добавь к каждой строке суффикс ", "Complete the stamp function. Append ")}<code>-OK</code>{tr(" с латинскими буквами. Сохрани прежний текст, даже если он пустой.", " to each string using Latin letters. Keep the existing text, even when the string is empty.")}</p>
        <p>{tr("Функция получает изменяемую ссылку. После вызова я напечатаю строку через её владельца.", "The function receives a mutable reference. After the call, I’ll print the string through its owner.")}</p>
        <details>
          <summary>{tr("Подсказка Rusty", "Rusty’s hint")}</summary>
          <p>{tr("У параметра tag уже есть доступ для изменения. Вызови у него метод push_str с текстом в двойных кавычках.", "The parameter tag already gives you write access. Call its push_str method with the text in double quotes.")}</p>
          <a href="/lesson/s1-17-mutable">{tr("Повторить изменяемые ссылки →", "Review mutable references →")}</a>
        </details>
      </div>
    {:else if practice}
      <div class="task">
        <strong>{tr("Счёт мастерской", "Workshop invoice")}</strong>
        <p>{tr("Замени ноль в функции invoice. Верни стоимость всех деталей плюс 3 за доставку всего заказа. Даже бесплатные детали нужно доставить.", "Replace the zero in invoice. Return the cost of all the parts plus 3 for shipping the whole order. Even free parts need shipping.")}</p>
        <p>{tr("count — количество, price — цена за штуку. Например, одна деталь за 8 обойдётся в 11.", "count is the number of parts and price is the cost per part. One part priced at 8 costs 11 with shipping.")}</p>
        <details>
          <summary>{tr("Подсказка Rusty", "Rusty’s hint")}</summary>
          <p>{tr("Сначала умножь количество на цену. К результату прибавь доставку один раз. В конце выражения оставь число без точки с запятой.", "Multiply the quantity by the unit price, then add shipping once. Leave the final expression without a semicolon.")}</p>
          <a href="/lesson/s1-07-return">{tr("Повторить возврат значения →", "Review return values →")}</a>
        </details>
      </div>
    {:else if task}
      <div class="task">
        <strong>{tr("Практика", "Practice")} · {lessonText(selected, task.title)}</strong>
        <p>{task.prompt ? lessonText(selected, task.prompt) : (selected === "s1-01-tools" ? tr("Запусти пример.", "Run the example.") : tr("Измени программу.", "Edit the program."))} </p>
        {#if task.expected.includes("\n")}<small>{tr("Ожидаемый вывод", "Expected output")}</small><pre>{task.expected}</pre>{:else}<p>{tr(`Ожидается одна строка «${task.expected}» без кавычек.`, `Expected one line: “${task.expected}” without the quotes.`)}</p>{/if}
        {#if phone}
          <small>{tr("Сравни результат в Playground с текстом задания.", "Compare the Playground output with the task above.")}</small>
        {:else if output?.success && code === resultCode}
          <strong role="status">{output.stdout.replace(/\r\n/g, "\n").replace(/\n$/, "") === task.expected
            ? tr("Готово! Вывод совпадает.", "Great! The output matches.") : tr("Пока не совпало. Проверь текст, пробелы и количество строк.", "Check the text, spaces and number of lines.")}</strong>
        {/if}
      </div>
    {/if}
    <CodeEditor bind:value={() => code, value => draft = value} {words} disabled={busy} label={tr("Код лаборатории", "Rust lab editor")} />
    {#if practice}
      <small>{tr("Я добавлю main с четырьмя вызовами. Печать уже есть в main.", "I’ll add a main function with four calls. It already prints the results.")}</small>
      <details>
        <summary>{tr("Вся программа для запуска", "Full program to run")}</summary>
        <Terminal label="main.rs" text={program} />
      </details>
      {#if phone}<p>{tr("Сверь вывод в Playground. По порядку ожидаются", "Compare the Playground output with these values in order:")} {practice.cases.map(row => row.expected).join(", ")}.</p>{/if}
    {:else}
      {#each practices as item}
        <button class="restore" disabled={busy} onclick={() => select(item.id)}>{sampleName(item)} →</button>
      {/each}
    {/if}
    {#if code !== starter(sample) && !busy}
      {#if restoring}
        <p>{tr("Заменить твои изменения исходным текстом?", "Replace your changes with the original code?")}</p>
        <div>
          <button onclick={() => { draft = null; restoring = false; output = null; status = ""; }}>{tr("Заменить", "Replace")}</button>
          <button onclick={() => restoring = false}>{tr("Отмена", "Cancel")}</button>
        </div>
      {:else}
        <button class="restore" onclick={() => restoring = true}>{sample.code ? tr("Вернуть пример", "Restore example") : tr("Очистить", "Clear")}</button>
      {/if}
    {/if}
    {#if phone}
      <p>{tr("Откроется внешний сайт Rust Playground. Когда вставишь код и нажмёшь Run, он уйдёт на чужой сервер. Не вставляй личные данные.", "Rust Playground opens in your browser. Pasting your code there and selecting Run sends it to an external server. Leave out personal data.")}</p>
      <button class="main-button" disabled={!code.trim()} onclick={playground}>{tr("Скопировать и открыть Playground", "Copy and open Playground")}</button>
    {:else}
      <label class="trust">
        <input type="checkbox" bind:checked={trusted} disabled={busy} />
        <span>{tr("Я доверяю этому коду", "I trust this code")}<small>{tr("Программа запускается с твоими правами и может менять файлы. Запускай только знакомый код. Ввод с клавиатуры во время запуска недоступен.", "The program runs with your permissions and can change files. Only run code you understand. Keyboard input is unavailable while it runs.")}</small></span>
      </label>
      <button class="main-button" disabled={!code.trim() || busy || !trusted} onclick={run}>
        {busy ? tr("Собираю и запускаю…", "Building and running…") : tr("Запустить на ПК", "Run on this computer")}
      </button>
    {/if}
    {#if status}<p role="status">{status}</p>{/if}
    {#if report}
      <section class="results" role="status">
        {#if practice?.id === assembly.id}
          <strong>{report.passed ? tr("Все четыре болта проверены верно!", "All four bolts passed!") : tr("Проверь оба размера", "Check both dimensions")}</strong>
        {:else if practice?.id === stamping.id}
          <strong>{report.passed ? tr("Все четыре бирки прошли проверку!", "All four tags passed!") : tr("Проверь текст на бирках", "Check the text on the tags")}</strong>
        {:else}
        <strong>{report.passed ? (practice?.id === inspection.id ? tr("Все четыре партии проверены верно!", "All four batches passed!") : tr("Все четыре заказа рассчитаны верно!", "All four order totals are correct!")) : tr("Проверь расчёт", "Check your calculation")}</strong>
        {/if}
        {#each report.rows as row}
          <p>{row.correct ? "✓" : "×"} {row.label} → {row.expected}
            {#if !row.correct} · {tr("Получено", "Got")} {row.actual?.slice(0, 40) || tr("пусто", "empty")}{/if}
          </p>
        {/each}
        {#if report.extra}<p>{tr("Есть лишние строки. Оставь печать в main.", "There are extra lines. Leave the printing to main.")}</p>{/if}
      </section>
    {/if}
    {#if output}
      {#if practice?.id === assembly.id && code === resultCode && output.stage === "compile" && output.stderr.includes("E0308")}
        <p>{tr("Функция fits должна вернуть bool. Проверь, что обе ветки дают true или false.", "The fits function must return a bool. Check that both branches produce true or false.")}</p>
      {:else if practice && practice.id !== stamping.id && code === resultCode && output.stage === "compile" && output.stderr.includes("E0308")}
        <p>{tr("Компилятор ожидал другой тип. Проверь, что функция возвращает число и после вычисления нет точки с запятой.", "The compiler expected a different type. Check that the function returns a number and the last expression has no semicolon.")}</p>
      {/if}
      {#if code === resultCode && output.stage === "compile"}
        {#if output.stderr.includes("E0382")}
          <p>{tr("Значение уже перемещено. Найди, кому оно досталось. Если нужно только чтение, проверь, можно ли передать ссылку.", "This value has already moved. Find its new owner. If you only need to read the value, see whether you can pass a reference.")}</p>
        {:else if output.stderr.includes("E0502") || output.stderr.includes("E0499")}
          <p>{tr("Заимствования пересеклись. Найди последнее использование первой ссылки и проверь, можно ли закончить работу с ней до следующей правки.", "The borrows overlap. Find the last use of the first reference. Can you finish using it before the next change?")}</p>
        {:else if practice?.id === stamping.id && output.stderr.includes("E0308")}
          <p>{tr("Проверь тип параметра stamp. В этом задании main передаёт изменяемую ссылку на String.", "Check the parameter type in stamp. Here main passes a mutable reference to a String.")}</p>
        {/if}
      {/if}
      <p role="status">{code !== resultCode ? tr("Результат предыдущего кода", "Output from the previous code") : output.success ? tr("Программа завершилась", "Program finished") : output.stage === "compile" ? tr("Не удалось собрать программу", "Build failed") : tr("Программа завершилась с ошибкой", "Program exited with an error")}</p>
      {#if output.stdout || output.success}<Terminal label={tr("На экране", "Output")} text={output.stdout || tr("Нет вывода", "No output")} />{/if}
      {#if output.stderr}<Terminal label={tr("Сообщения", "Messages")} text={output.stderr} />{/if}
    {/if}
  {/if}
</div>

<style>
  .task pre { white-space: pre-wrap; overflow-wrap: anywhere; margin: 0; }
  .lab { display: flex; flex-direction: column; min-width: 0; gap: .85rem; }
  .results { padding: .8rem; border-radius: .8rem; background: var(--panel); overflow-wrap: anywhere; }
  .results p { margin-top: .45rem; }
  .task, details { padding: .8rem; border: 1px solid var(--line); border-radius: .8rem; }
  .task { background: var(--accent-soft); }
  summary { cursor: pointer; font-weight: 750; }
  details p, .task p { margin: .55rem 0; }
  details a { display: block; color: var(--accent); margin-top: .55rem; }
  label { font-weight: 750; }
  select, button:not(.main-button) { padding: .65rem; border-radius: .75rem; background: var(--panel); color: var(--text); border: 1px solid var(--line); font: inherit; cursor: pointer; }
  select { display: block; width: 100%; margin-top: .4rem; text-overflow: ellipsis; }
  .trust { display: flex; align-items: flex-start; gap: .65rem; }
  input { flex-shrink: 0; width: 1.15rem; height: 1.15rem; accent-color: var(--accent); }
  small { display: block; font-size: .85rem; color: var(--muted); font-weight: 550; }
  p { margin: 0; overflow-wrap: anywhere; }
  .restore { align-self: flex-start; }
  .lab .main-button { height: auto; min-height: 3rem; white-space: normal; }
</style>
