<p align="center">
  <img src="src-tauri/icons/icon.png" width="112" alt="Rusty, the Rusty Bolt mascot">
</p>

<h1 align="center">Rusty Bolt</h1>

<p align="center">
  <strong>Learn Rust one small program at a time.</strong><br>
  50 lessons · 2 projects · English and Russian · Offline
</p>

<p align="center">
  <a href="#русский">По-русски</a> ·
  <a href="https://github.com/HioShan/rusty-bolt/releases">Releases</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="LICENSE">GPL-3.0-or-later</a>
</p>

Rusty Bolt is a free app for learning the Rust programming language on **Android, Linux and Windows**. Start with a 10-minute lesson on your phone, then open the lab on your computer to try your own code. No account, ads, subscriptions or daily limits.

## Follow the code

What happens to `tag` after `let next = tag;`? Step through the program and watch ownership move to `next`. Go back a line, compare the two states, then try the exercise yourself.

<p align="center">
  <img src="docs/screenshots/ownership-en.png" width="740" alt="Rusty Bolt highlights the move from tag to next and shows that both steps use the same string on the heap.">
</p>

| Course | What you learn | What you build |
| --- | --- | --- |
| **From scratch** · 9 lessons | Your first program, compiler messages, variables, types and arithmetic | **Bolt ID** prints a profile for Rusty. |
| **Getting started** · 41 lessons | Cargo, functions, loops, ownership, borrowing, structs, enums, collections and errors | **Receiving stock** totals valid deliveries and counts rejected entries. |

Already know some Rust? Take the placement test or pick a topic on the map. Every lesson stays available.

- **Practice your way.** Predict output, find a bug, put lines in order or write a program. Weekly practice draws on the last seven days.
- **Learn offline.** Lessons and progress live on your device. The desktop lab runs code with your installed Rust compiler. On Android you can choose to open Rust Playground online.
- **Switch devices or languages.** Pair by QR code on the same local network or transfer progress with a JSON file. Switching between English and Russian keeps your place.

### When you get stuck

Open the `while` lesson and choose **Step through the code**. Follow the highlighted line, watch the counter change and see when each line of output appears. You can step back at any time.

**Practice and mistakes** suggests a topic based on your missed first attempts. In the desktop lab, a short hint points to the first compiler error. The full message stays available.

### Sync and backups

Leave the lesson on both devices and open **Settings → Sync**. If your computer’s address changes, your paired phone will try to find it on the local network. If Wi-Fi blocks discovery, use **Change computer address** to keep your pairing.

Edited a lesson on both devices? Compare steps, solved exercises and code, then choose which draft to keep on both. Both devices need the update.

**Include drafts in the file** adds your answers and code to a JSON backup. It’s off by default. Keep the unencrypted file private. You can preview it before merging. Existing drafts and completed lessons are preserved.

## Get Rusty Bolt

[GitHub Releases](https://github.com/HioShan/rusty-bolt/releases) is where published builds appear. For the source version, see the build instructions below.

| Android · ARM64 | Linux · x86-64 | Windows · x86-64 |
| :---: | :---: | :---: |
| APK | AppImage | Windows installer |

Open **Settings → Updates** to check for a stable release or preview the process offline. Automatic checks are optional. Downloads and installation stay under your control.

### Build from source

Install [Rust](https://rustup.rs/), Node.js 24 and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform. From the project root, run these commands to open the desktop app in development mode.

```sh
npm ci
npm run tauri dev
```

[Build and test guide (Russian)](docs/BUILDING.md) · [Course sources and credits](CREDITS.md) · [Report an issue](https://github.com/HioShan/rusty-bolt/issues)

Lessons link to their sources. The test suite runs examples with `rustc` and checks the output, including compiler diagnostics for intentionally broken examples.

Rusty Bolt is an independent project. It is not affiliated with or endorsed by the Rust Foundation or the Rust Project. Licensed under [GPL-3.0-or-later](LICENSE).

---

## Русский

**Rusty Bolt — бесплатное приложение для изучения Rust на Android, Linux и Windows.** За 10–20 минут можно пройти урок на телефоне, а вечером открыть лабораторию на компьютере и поэкспериментировать с кодом. Без регистрации, рекламы, подписок и ограничений на занятия.

### Как устроен урок

Что произойдёт с переменной `tag` после строки `let next = tag;`? Пройди программу по шагам и посмотри, как владение строкой переходит к `next`. Можно вернуться на шаг назад, сравнить схемы и попробовать решить задачу самостоятельно.

<p align="center">
  <img src="docs/screenshots/ownership-ru.png" width="740" alt="В уроке подсвечена строка передачи владения. На схеме переменная next теперь владеет той же строкой в куче.">
</p>

| Курс | Чему научишься | Что напишешь |
| --- | --- | --- |
| **С нуля** · 9 уроков | Запускать первые программы, читать сообщения компилятора, работать с переменными, типами и числами | **«Паспорт болта»** — программу, которая печатает карточку Rusty. |
| **Старт** · 41 урок | Пользоваться Cargo, писать функции и циклы, разбираться во владении, ссылках, структурах, перечислениях, коллекциях и ошибках | **«Приёмка на склад»** — программу, которая суммирует принятые поставки и считает ошибки в ведомости. |

Уже знаком с Rust? Пройди вступительный тест или выбери тему на карте. Все уроки открыты с первого дня.

- **Практика.** Предскажи вывод, найди ошибку, расставь строки по порядку или напиши программу. Задания недели подбираются по урокам за последние семь дней.
- **Без интернета.** Курс и прогресс хранятся на устройстве. Лаборатория на компьютере запускает код через установленный компилятор Rust. На Android по желанию можно открыть Rust Playground в браузере.
- **Два устройства и два языка.** Для синхронизации в одной локальной сети отсканируй QR-код. Прогресс также можно перенести файлом JSON. При смене языка место в уроке сохраняется.

### Если что-то непонятно

Открой урок про `while` и нажми **Разобрать по шагам**. Следи за выделенной строкой, изменением счётчика и выводом программы. К любому шагу можно вернуться.

В разделе **Тренировка и ошибки** появится тема для повтора с учётом ошибок в первых попытках. В лаборатории на ПК подсказка поможет найти первую ошибку компилятора. Полное сообщение останется под рукой.

### Синхронизация и резервные копии

Выйди из урока на обоих устройствах и открой **Настройки → Синхронизация**. Если адрес компьютера изменился, привязанный телефон попробует найти его в домашней сети. Если Wi-Fi блокирует поиск, нажми **Изменить адрес ПК**. Привязка сохранится.

Если один урок редактировали на двух устройствах, сравни шаги, решённые задания и код. Выбери черновик на одном устройстве и подтверди выбор для обоих. Для этого обнови оба приложения.

Опция **Включить черновики в файл** добавляет ответы и код в резервную копию JSON. По умолчанию она выключена. В файле открытый текст, храни его в надёжном месте. Перед восстановлением можно проверить содержимое. Твои черновики и пройденные уроки сохранятся.

### Как установить

Сборки публикуются в [релизах GitHub](https://github.com/HioShan/rusty-bolt/releases). Для Android ARM64 нужен APK, для Linux x86-64 — AppImage, для Windows x86-64 — установщик EXE.

В **Настройки → Обновления** можно проверить стабильные релизы или посмотреть демонстрацию без интернета. Автопроверка включается по желанию. Ты сам решаешь, когда скачать и установить обновление.

[Как собрать и проверить приложение](docs/BUILDING.md) · [Источники и лицензии](CREDITS.md) · [Сообщить об ошибке](https://github.com/HioShan/rusty-bolt/issues)

В уроках есть ссылки на источники. Тесты запускают примеры через `rustc` и сверяют вывод. Для примеров с намеренными ошибками проверяются сообщения компилятора.

Rusty Bolt — независимый проект. Он не связан с Rust Foundation и Rust Project и не одобрен ими. Лицензия — [GPL-3.0 или новее](LICENSE).

[↑ English](#rusty-bolt)
