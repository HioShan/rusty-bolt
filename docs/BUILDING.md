# Как собрать и запустить Rusty Bolt

Для сборки из исходного кода понадобятся Rust, Node.js и системные библиотеки Tauri. Инструкции для каждой платформы приведены ниже.

## Что должно быть установлено

| Что | Зачем | Где взять |
|---|---|---|
| Rust | Основная часть приложения | [rustup.rs](https://rustup.rs) |
| Node.js с npm | Сборка интерфейса | [nodejs.org](https://nodejs.org), версия LTS |
| Системные библиотеки для Tauri | Окно приложения на Linux | [Список для каждой системы](https://v2.tauri.app/start/prerequisites/) |

Дополнительно для Android:

| Что | Проверенная версия |
|---|---|
| Java (JDK) | 21 |
| Android SDK: Platform-Tools, Command-line Tools | последние |
| Android SDK Platform | android-37.0 |
| Android SDK Build-Tools | 36.0.0 |
| NDK | 29.0.14206865 |
| Rust-цели для Android | добавляются командой ниже |

Компоненты Android SDK ставятся командами (сначала нужно скачать и распаковать [Command-line Tools](https://developer.android.com/studio#command-line-tools-only) в `~/Android/Sdk/cmdline-tools/latest`):

```bash
source scripts/dev-env.sh
A="$ANDROID_HOME/cmdline-tools/latest/bin/android"
"$A" sdk install platform-tools
"$A" sdk install platforms/android-37.0
"$A" sdk install build-tools/36.0.0
"$A" sdk install ndk/29.0.14206865
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
```

Платформу и Build-Tools лучше поставить заранее именно так. Сборка умеет докачивать их сама, но при проверке эта автоматическая загрузка оборвалась с ошибкой.

Инструментам сборки нужно знать, где лежат Java и Android SDK. Для этого перед командами сборки подключается файл с переменными:

```bash
source scripts/dev-env.sh
```

Он рассчитан на стандартные папки: Rust в `~/.cargo`, Android SDK в `~/Android/Sdk`, Java в `~/.local/share/rusty-bolt-dev/jdk-21`. Если у вас иначе, задайте `JAVA_HOME`, `ANDROID_HOME` и `NDK_HOME` сами до подключения файла.

## Команды

Все команды выполняются из корня репозитория.

| Что сделать | Команда |
|---|---|
| Скачать библиотеки интерфейса (один раз и после изменения `package.json`) | `npm install` |
| Проверить интерфейс на ошибки | `npm run check` |
| Проверить код на Rust и все уроки | `cd src-tauri && cargo test` |
| Запустить приложение в режиме разработки | `npm run tauri dev` |
| Собрать пробную версию для Linux | `npm run tauri build -- --debug --no-bundle` |
| Собрать чистовую версию для Linux | `npm run tauri build -- --no-bundle` |
| Собрать пробный APK для Android | `npm run tauri android build -- --debug --apk --target aarch64` |
| Запустить на подключённом телефоне в режиме разработки | `npm run tauri android dev` |

Где искать результат:

- Linux, пробная версия: `src-tauri/target/debug/rusty-bolt`
- Linux, чистовая версия: `src-tauri/target/release/rusty-bolt`
- Android: `src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk`

Ключ `--debug` даёт пробную сборку: она собирается быстрее и подписывается временным ключом, которого достаточно для установки на свой телефон. Сборка для выпуска и её подпись будут описаны перед первым релизом.

Для телефонов нужна цель `aarch64`. Для виртуального телефона на обычном компьютере добавьте `--target x86_64`.

**Порядок команд важен.** `cargo test` тоже собирает программу и кладёт её на место пробной версии, в `src-tauri/target/debug/rusty-bolt`. Но это вариант для режима разработки: интерфейса внутри него нет, он берёт его с сервера разработки по адресу `localhost:1420`. Без этого сервера в окне будет только надпись `Could not connect to localhost`. Поэтому пробную версию собирают после `cargo test`, а не до. Чистовую версию в папке `release` команда `cargo test` не трогает.

## Проверка уроков

Команда `cargo test` проверяет не только код приложения, но и каждый урок из папки `content`: читает файл, ищет в нём ошибки, а потом компилирует и запускает все примеры кода настоящим компилятором `rustc`. Если вывод программы или текст ошибки компилятора в уроке не совпадает с настоящим, команда сообщит, в каком уроке и на каком экране.

Запускайте её после любой правки урока. Отдельно ставить для этого ничего не нужно: `rustc` приходит вместе с Rust.

Сообщения компилятора немного меняются от версии к версии Rust. Если после обновления Rust проверка начала падать на тексте ошибки, скопируйте в урок новый текст из её сообщения.

## Иконка приложения

Иконка рисуется кодом из тех же формул, что и маскот. После изменения маскота её надо пересоздать:

```bash
node scripts/make-icon.mjs
npm run tauri icon src-tauri/icons/source/icon.json
rm -rf src-tauri/icons/ios src-tauri/icons/icon.icns
```

Первая команда рисует исходники в `src-tauri/icons/source/`, вторая делает из них иконки всех размеров для Linux, Windows и Android. Третья удаляет файлы для устройств Apple, которые вторая создаёт заодно: проект под Apple не собирается. Первой команде нужен Node.js версии 24 или новее.

## Ярлык на Linux

Собранное приложение — это один файл в глубине проекта, запускать его оттуда неудобно. Скрипт ставит ярлык в меню программ и на рабочий стол:

```bash
scripts/install-linux-shortcut.sh
```

Сначала нужна чистовая версия: `npm run tauri build -- --no-bundle`. Ярлык запускает именно её, прямо из папки проекта, поэтому после каждой новой чистовой сборки он открывает свежую версию. Пробная версия для ярлыка не годится, причина описана в разделе «Команды».

Скрипт ничего не меняет в системе: он кладёт иконки в `~/.local/share/icons` и файл ярлыка в `~/.local/share/applications` и на рабочий стол. По этому же ярлыку рабочий стол находит иконку для заголовка окна и панели задач; без него там стоит значок по умолчанию.

Убрать ярлык и иконки:

```bash
scripts/install-linux-shortcut.sh remove
```

Когда появятся готовые пакеты для Linux, ярлык будет ставиться вместе с ними, и скрипт станет не нужен.

## Атомарные системы: Bazzite, Silverblue, Kinoite

В таких системах нельзя просто доустановить библиотеки для сборки: системная часть доступна только для чтения. Поэтому сборка идёт в контейнере, а готовое приложение запускается в основной системе. Саму систему при этом менять не нужно.

Так устроено у автора проекта (Bazzite 45):

1. **Rust** установлен в домашнюю папку через rustup. Домашняя папка общая для системы и контейнеров, поэтому Rust виден везде.
2. **Контейнер для сборки** создан через Distrobox из образа Fedora той же версии, что и система. Тогда собранное приложение использует те же версии библиотек, что стоят в системе.

   ```bash
   distrobox create --yes --name rusty-bolt-dev --image registry.fedoraproject.org/fedora-toolbox:45
   ```

3. **Библиотеки для Tauri** поставлены внутрь контейнера:

   ```bash
   distrobox enter rusty-bolt-dev -- sudo dnf install -y --disablerepo=fedora-cisco-openh264 webkit2gtk4.1-devel openssl-devel curl wget file libappindicator-gtk3-devel librsvg2-devel libxdo-devel gcc gcc-c++ make unzip
   ```

   Ключ `--disablerepo=fedora-cisco-openh264` нужен, только если хранилище видеокодека Cisco недоступно и установка из-за этого обрывается.

4. **Java 21** (сборка Temurin) распакована в `~/.local/share/rusty-bolt-dev/jdk-21`, **Android SDK** лежит в `~/Android/Sdk`. Обе папки находятся в домашней папке и видны из контейнера.

5. **Команды сборки** выполняются внутри контейнера:

   ```bash
   distrobox enter rusty-bolt-dev -- bash -lc 'cd ~/Rusty && source scripts/dev-env.sh && npm run tauri build -- --debug --no-bundle'
   ```

6. **Запуск** собранного приложения — в основной системе:

   ```bash
   ~/Rusty/src-tauri/target/debug/rusty-bolt
   ```

Чтобы убрать всё установленное для сборки, достаточно удалить контейнер командой `distrobox rm rusty-bolt-dev` и папки `~/.local/share/rusty-bolt-dev`, `~/Android/Sdk`, `~/.rustup` и `~/.cargo`.

## Виртуальный телефон

Нужен, чтобы проверять сборку для Android без настоящего телефона.

Один раз скачать эмулятор и образ системы и создать устройство:

```bash
source scripts/dev-env.sh
"$ANDROID_HOME/cmdline-tools/latest/bin/android" sdk install emulator
"$ANDROID_HOME/cmdline-tools/latest/bin/android" sdk install system-images/android-36/google_apis/x86_64
echo no | "$ANDROID_HOME/cmdline-tools/latest/bin/avdmanager" create avd -n rusty-bolt-test -k "system-images;android-36;google_apis;x86_64" -d pixel_6
```

Запустить без окна (в основной системе, не в контейнере):

```bash
~/Android/Sdk/emulator/emulator -avd rusty-bolt-test -no-window -no-audio -no-boot-anim -no-snapshot -gpu host
```

С режимом графики `-gpu swiftshader_indirect` эмулятор версии 37.3.10 на Bazzite 45 падает сразу после запуска. Режимы `host` и `swangle_indirect` работают. Для проверки 1.0.0 использовались `-gpu software -feature -Vulkan -read-only` и отдельный порт эмулятора. При нескольких устройствах укажи эмулятор через `adb -s emulator-номер`.

Установить приложение и запустить его:

```bash
adb install -r src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
adb shell monkey -p io.github.hioshan.rustybolt -c android.intent.category.LAUNCHER 1
```

Остановить виртуальный телефон: `adb emu kill`.

## Настоящий телефон

1. На телефоне включить режим разработчика: в настройках в разделе «О телефоне» семь раз нажать на «Номер сборки».
2. В появившемся разделе «Для разработчиков» включить «Отладку по USB».
3. Подключить телефон кабелем и разрешить отладку в окне, которое появится на телефоне.
4. Проверить, что компьютер видит телефон: `adb devices`.
5. Установить приложение той же командой `adb install`, что и для виртуального телефона.

Названия пунктов настроек у разных производителей немного отличаются.

## Проверка Windows x64 на Linux

Для сборки нужны Rust с целью `x86_64-pc-windows-gnu`, MinGW x64 с командами `x86_64-w64-mingw32-gcc` и `x86_64-w64-mingw32-windres`, Node.js 24 и зависимости проекта. Команда `bash scripts/check-windows.sh` создаёт `rusty-bolt.exe` и `WebView2Loader.dll` в `src-tauri/target/x86_64-pc-windows-gnu/release`. Храни их рядом. При распаковке пакетов MinGW Fedora отдельно от системы переменная `MINGW_ROOT` указывает на распакованную папку `usr`.

Для запуска тестов укажи отдельный профиль Wine и положи папку с командами Wine из Proton в начало PATH. Для окна приложения внутри этого профиля нужен [Microsoft WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/).

```bash
export WINEPREFIX="$HOME/.local/share/rusty-bolt-test-wine"
export WINE_RUNNER=wine
bash scripts/check-windows.sh
wine src-tauri/target/x86_64-pc-windows-gnu/release/rusty-bolt.exe
```

### Проверка окна на виртуальном экране

В 0.11.9 на Wine 11.23 проверено 120 тестов. Два теста лаборатории требуют компилятора внутри Windows и пропускаются. Сборка для проверки через Wine не создаёт установщик.

Для проверки интерфейса нужны MinGW x64 из шага сборки, Wine x64, Xvfb, xauth, mcookie, xdotool, ImageMagick и распакованный WebView2 x64. Укажи каталог, где лежит msedgewebview2.exe, в формате пути Windows. В примере Wine распакован из пакетов Fedora, а шрифты взяты из локального Proton. Пути подставь свои.

```bash
export WEBVIEW2_BROWSER_EXECUTABLE_FOLDER='Z:\tmp\webview\159.0.4402.72'
export MINGW_ROOT="/tmp/mingw"  # Удали эту строку, если компилятор установлен в системе.
export WINE_DLL_DIR="/tmp/wine/usr/lib64/wine-wow64/wine/x86_64-windows"
export PROTON_FILES="$HOME/.local/share/Steam/steamapps/common/Proton - Experimental/files"
export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json
bash scripts/test-windows-ui.sh
```

Для проверки окна на Bazzite предпочтителен Wine из Proton Experimental. В двух прогонах 0.11.9 он показал чистые английские надписи и корректно изменил размер урока. В Wine 11.23 из Fedora иногда накладывались старые буквы после переключения языка. Это наблюдение относится к запуску через Xvfb, на самой Windows его не проверяли.

Для запуска через Proton оставь переменные для компилятора, WebView2 и шрифтов из примера выше. Укажи каталог с wine и wineserver только для одного запуска. В Proton уже есть библиотеки DirectX.

```bash
WINE_DLL_DIR="" PATH="$PROTON_FILES/bin:$PATH" bash scripts/test-windows-ui.sh
```

Сценарий создаёт временный профиль Wine и отдельный экран Xvfb. Он снимает видимую часть виртуального экрана в границах приложения. Для изменения размера окна сценарий собирает scripts/resize-windows.c во временной папке. Эта утилита обращается к окну через Windows и в приложение не входит. После проверки временный профиль удаляется, снимки и журнал остаются в напечатанной папке в /tmp.

Проверка рассчитана на светлую тему и начальное окно 900 × 700. После изменения оформления или порядка уроков сверь координаты в сценарии.

1. После заставки (welcome.png) сценарий выбирает русский (russian.png), затем English. На english.png проверь заголовок, кнопку Start lesson и подписи в боковой панели. В Wine иногда видны части старых букв. Сценарий проверяет край кнопки и сравнивает надписи Sync и Settings с теми же участками на экране урока. Это не заменяет просмотр остальных надписей.
2. Сценарий один раз открывает второй урок и ждёт появления кнопки Next и полосы прогресса (lesson.png). После паузы он сохраняет still.png, увеличивает окно до 1010 × 760 (wider.png) и возвращает прежний размер (restored.png). В большом окне проверяется новое положение кнопки Next. Чёрные поля вместо расширения интерфейса считаются ошибкой. Текст урока должен оставаться видимым. Сценарий сравнивает заголовок урока и нижние кнопки боковой панели до и после изменения размера.
3. После Next на next.png должны появиться пример кода и тёмная панель с сообщением компилятора. Если сценарий остановился, проверь последний снимок и wine.log в той же папке.

При отдельной распаковке wine-core Fedora в профиле могут отсутствовать dxgi.dll и d3d11.dll. Тогда WebView2 перезапускает графический процесс, а окно остаётся белым даже с отключённым ускорением. Если задан WINE_DLL_DIR, сценарий копирует отсутствующие библиотеки из wine-*.dll в новый профиль. PROTON_FILES нужен для шрифтов в минимальной сборке Wine. Системные файлы и рабочий профиль пользователя остаются без изменений.


## Установщик для Windows x64

На Windows с установленными инструментами сборки C++ от Microsoft, WebView2, Rust MSVC x64 и Node.js 24 запусти из корня проекта в PowerShell

```powershell
npm ci
npm run check
cargo test --manifest-path src-tauri/Cargo.toml
npm run build:windows
```

Команда собирает [установщик NSIS через Tauri](https://v2.tauri.app/distribute/windows-installer/). В диалоге установки доступны русский и английский. Выбор языка установщика не меняет язык приложения. В папке `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis` появится копия для обновлений с именем `rusty-bolt-windows-x86_64.exe`. Публикации нет.

На Linux после успешной сборки `scripts/check-windows.sh` можно собрать установщик из того же файла с помощью NSIS. Нужен `makensis` в пути команд. При первом запуске Tauri загружает вспомогательный модуль упаковки. Закрой тестовое окно программы перед упаковкой.

```bash
npm run tauri bundle -- --ci --target x86_64-pc-windows-gnu --bundles nsis
node scripts/windows-installer.mjs x86_64-pc-windows-gnu
export WINDOWS_INSTALLER="$PWD/src-tauri/target/x86_64-pc-windows-gnu/release/bundle/nsis/rusty-bolt-windows-x86_64.exe"
bash scripts/test-windows-ui.sh
```

Для последней команды подготовь окружение Wine, Xvfb и WebView2 по инструкции выше. При заданном `WINDOWS_INSTALLER` нужен путь WebView2 с номером версии в конце. Скрипт отмечает распакованный WebView2 в реестре одноразового профиля, устанавливает приложение без ярлыков, проверяет окно и повторяет установку. Сравнивается файл прогресса до и после. На `resume.png` должен быть второй шаг урока 2.

Для проверки обновления задай `PREVIOUS_WINDOWS_INSTALLER` с путём к старому EXE и `WINDOWS_INSTALLER` с путём к новому. Можно взять уже собранные установщики. Скрипт откроет урок в старой версии, установит новую, проверит замену программы по SHA-256 и сравнит сохранённый прогресс побайтно. Без `PREVIOUS_WINDOWS_INSTALLER` оба раза ставится один и тот же пакет.

В Proton проверены повторная установка 1.0.0 и переход с опубликованной 1.0.0 на сборку 1.0.1 из [GitHub Actions](https://github.com/HioShan/rusty-bolt/actions/runs/51436283561). Место в уроке сохранилось. На самой Windows остаются проверка установки и запуска из меню, запуск кода в лаборатории, синхронизация с телефоном и переход с предыдущей версии.

## AppImage для Linux

После чистовой сборки закрой её, чтобы упаковщик мог пометить исполняемый файл. Если программа занята, можно скопировать чистовую сборку в отдельную папку сборки с той же структурой `release/rusty-bolt` и передать путь к ней через `CARGO_TARGET_DIR`.

```bash
npm run tauri bundle -- --ci --bundles appimage
version=$(node -p "require('./package.json').version")
cd src-tauri/target/release/bundle/appimage
cp "Rusty Bolt_${version}_amd64.AppImage" rusty-bolt-linux-x86_64.AppImage
```

На системах, где запрещено монтирование через FUSE, проверен запуск с распаковкой во временную папку.

```bash
APPIMAGE_EXTRACT_AND_RUN=1 ./rusty-bolt-linux-x86_64.AppImage
```

Ярлык из `scripts/install-linux-shortcut.sh` по-прежнему открывает `src-tauri/target/release/rusty-bolt`.

## Проверка обновлений GitHub

Команда `npm run check:updates` на Node.js 24 проверяет согласованность версий в проекте, сравнение версий, подбор файлов, сохранение результата, ограничение частоты и обработку ответов без обращения к сети. В «Настройки → Обновления» есть демонстрация без скачивания.

Команда `npm run check:github` делает один запрос без входа, проверяет наличие всех трёх файлов и возвращает ошибку, если релиз или файл недоступен. Команда ничего не публикует и не скачивает установщики.

Приложение обращается к `https://api.github.com/repos/HioShan/rusty-bolt/releases/latest`. Нужен доступный без входа стабильный релиз с меткой вида `v1.0.0` и совпадающим номером версии в приложении. Имена вложений задаёт `src/lib/update.ts`.

- Android ARM64 — `rusty-bolt-android-arm64.apk`
- Linux x86-64 — `rusty-bolt-linux-x86_64.AppImage`
- Windows x86-64 — `rusty-bolt-windows-x86_64.exe`

Если вложения нет, приложение показывает ссылку на описание релиза. Установка ручная. Локальная сборка Linux с `--no-bundle` не создаёт AppImage.

Если GitHub временно ограничил запросы, приложение и `npm run check:github` показывают время следующей проверки. Приложение сохраняет паузу при перезапуске. Окончание паузы разблокирует кнопку без автоматической отправки запроса. Страница релизов в браузере остаётся доступна по отдельной кнопке.

В описании релиза сначала пиши английскую часть, затем на отдельных строках `---` и `По-русски`, затем русский текст. Так приложение сможет показать нужную часть на языке интерфейса. Если разделителя нет, оно покажет весь текст.

## Сборки GitHub Actions

Сценарий [.github/workflows/build.yml](../.github/workflows/build.yml) собирает Linux x86-64, Android ARM64 и Windows x86-64. Он запускается вручную из **Actions → Build Rusty Bolt → Run workflow** и автоматически при отправке метки версии вида `v1.0.0`. Номер метки должен совпадать с версией проекта. Обычная отправка кода в `main` не запускает сборки.

В Linux выполняются проверки интерфейса, синхронизации, обновлений, срезов, практики и примеров уроков. Для диагностики компилятора важна версия Rust. При её смене сверяй сохранённые в уроках ошибки с результатом `cargo test`.

Успешные задания сохраняют пакеты в разделе **Artifacts** на три дня. Распакуй архив выбранной платформы. На Linux верни файлу право на запуск командой `chmod +x rusty-bolt-linux-x86_64.AppImage`. Сценарий имеет доступ к исходному коду только для чтения. Публикация релиза выполняется отдельно.

## Подпись Android на компьютере

Для повседневных проверок служит отладочная сборка. Сценарий GitHub создаёт неподписанный `rusty-bolt-android-arm64-unsigned.apk`. Не прикладывай его к релизу.

Для подписи на Linux нужны JDK 21, Android Build Tools 36.0.0 и хранилище PKCS12 с псевдонимом ключа `rusty-bolt`. Через `BOLT_KEYSTORE` и `BOLT_PASSWORD_FILE` можно задать пути к хранилищу и файлу пароля за пределами проекта. Держи резервную копию в защищённом месте. Для последующих обновлений нужен тот же ключ.

Подпись локальной сборки из исходного кода

```bash
source scripts/dev-env.sh
npm run tauri android build -- --apk --target aarch64
bash scripts/sign-android.sh
```

Для загруженного из Actions файла сначала проверь исходный коммит и результаты сборки. Затем передай путь к распакованному APK.

```bash
bash scripts/sign-android.sh /path/to/rusty-bolt-android-arm64-unsigned.apk
```

Сценарий сверяет идентификатор приложения, версию, архитектуру и выравнивание APK. После [проверки подписи](https://developer.android.com/tools/apksigner) результат лежит в `src-tauri/target/release/bundle/android/rusty-bolt-android-arm64.apk`.

**Переход с отладочной подписи на постоянную.** Android требует совместимую подпись при обновлении. Перед заменой тестовой сборки сохрани прогресс через **Настройки → Синхронизация → Сохранить файл** и проверь, что файл читается. Лучше дополнительно синхронизировать телефон с ПК. Файл переноса не содержит незаконченные уроки, ключ привязки и локальные настройки.
