#!/usr/bin/env bash
# Проверяем окно на виртуальном экране, без доступа к рабочему столу и прогрессу.
set -euo pipefail
cd "$(dirname "$0")/.."
exe=src-tauri/target/x86_64-pc-windows-gnu/release/rusty-bolt.exe
if [[ -n ${PREVIOUS_WINDOWS_INSTALLER:-} && -z ${WINDOWS_INSTALLER:-} ]]; then
  echo "Укажи новый пакет в WINDOWS_INSTALLER, а предыдущий в PREVIOUS_WINDOWS_INSTALLER" >&2
  exit 1
fi
if [[ -n ${WINDOWS_INSTALLER:-} ]]; then
  for installer in "$WINDOWS_INSTALLER" "${PREVIOUS_WINDOWS_INSTALLER:-$WINDOWS_INSTALLER}"; do
    test -s "$installer" || { echo "Не найден установщик $installer" >&2; exit 1; }
  done
elif [[ ! -s "$exe" || ! -s "$(dirname "$exe")/WebView2Loader.dll" ]]; then
  echo "Сначала запусти bash scripts/check-windows.sh" >&2
  exit 1
fi
: "${WEBVIEW2_BROWSER_EXECUTABLE_FOLDER:?Укажи путь Windows к папке с msedgewebview2.exe}"
compiler=x86_64-w64-mingw32-gcc
flags=()
if [[ -n ${MINGW_ROOT:-} ]]; then
  compiler="$MINGW_ROOT/bin/$compiler"
  flags+=("--sysroot=$MINGW_ROOT/x86_64-w64-mingw32/sys-root")
fi
for tool in "$compiler" Xvfb xauth mcookie wine wineserver xdotool import identify magick; do
  command -v "$tool" >/dev/null
done
work=$(mktemp -d)
echo "Снимки и журнал Wine: $work"
"$compiler" "${flags[@]}" -Wall -Wextra scripts/resize-windows.c -o "$work/resize.exe"
export WINEPREFIX="$work/profile" XAUTHORITY="$work/auth"
unset WAYLAND_DISPLAY DISPLAY
export WINEDLLOVERRIDES='mscoree,mshtml,winewayland.drv,winemenubuilder.exe=' WINEDEBUG=err+all,fixme-all
export WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--disable-gpu
# Xvfb сам выбирает свободный номер. Подключаться можно только с нашим ключом.
cookie=$(mcookie)
touch "$XAUTHORITY"
xauth add :0 . "$cookie"
Xvfb -displayfd 3 -screen 0 1280x900x24 -auth "$XAUTHORITY" -nolisten tcp 3>"$work/display" >"$work/x.log" 2>&1 &
server=$!
cleanup() {
  wineserver -k 2>/dev/null || true
  kill "$server" 2>/dev/null || true
  # Удаляем только созданный этим запуском профиль. Снимки и журнал остаются.
  rm -rf -- "${work:?}/profile"
}
trap cleanup EXIT
for i in {1..100}; do
  test -s "$work/display" && break
  sleep .1
done
number=$(cat "$work/display")
[[ "$number" =~ ^[0-9]+$ ]] || exit 1
export DISPLAY=":$number"
xauth add "$DISPLAY" . "$cookie"
xdotool getdisplaygeometry
exec 2>"$work/wine.log"
wine wineboot.exe -i
wineserver -w
# В отдельно распакованном wine-core Fedora эти файлы имеют префикс wine-.
if [[ -n ${WINE_DLL_DIR:-} ]]; then
  for name in dxgi d3d9 d3d10 d3d10_1 d3d10core d3d11; do
    dest="$WINEPREFIX/drive_c/windows/system32/$name.dll"
    if [[ ! -e "$dest" ]]; then cp "$WINE_DLL_DIR/wine-$name.dll" "$dest"; fi
  done
fi
if [[ -n ${PROTON_FILES:-} ]]; then
  cp "$PROTON_FILES"/share/wine/fonts/*.ttf "$PROTON_FILES"/share/fonts/*.tt{f,c} "$WINEPREFIX/drive_c/windows/Fonts/"
  for version in "Windows NT" "Windows"; do
    key="HKLM\\Software\\Microsoft\\$version\\CurrentVersion\\Fonts"
    wine reg add "$key" /v 'Tahoma (TrueType)' /t REG_SZ /d tahoma.ttf /f
    wine reg add "$key" /v 'Tahoma Bold (TrueType)' /t REG_SZ /d tahomabd.ttf /f
    wine reg add "$key" /v 'Arial (TrueType)' /t REG_SZ /d arial.ttf /f
  done
fi
wineserver -w
export WEBVIEW2_USER_DATA_FOLDER="C:\\TestData"
if [[ -n ${WINDOWS_INSTALLER:-} ]]; then
  # Распакованный WebView2 не регистрирует себя в новом профиле Wine.
  # Сообщаем установщику версию, чтобы он не запускал загрузчик Microsoft.
  runtime=${WEBVIEW2_BROWSER_EXECUTABLE_FOLDER##*\\}
  [[ "$runtime" =~ ^[0-9]+(\.[0-9]+){3}$ ]] || exit 1
  wine reg add 'HKCU\Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}' /v pv /t REG_SZ /d "$runtime" /f
  timeout 60 wine "${PREVIOUS_WINDOWS_INSTALLER:-$WINDOWS_INSTALLER}" /S /NS '/D=C:\RustyTest'
  exe="$WINEPREFIX/drive_c/RustyTest/rusty-bolt.exe"
  test -s "$exe"
  # Проверяем замену самой программы. Установщик может закрыться с кодом 0,
  # даже если более свежая версия уже установлена и файлы не менялись.
  before=$(sha256sum "$exe")
  echo "Установлена программа Windows"
fi
wine "$exe" &
job=$!
id=$(timeout 40 xdotool search --sync --onlyvisible --name '^Rusty Bolt$' | head -1)
capture() {
  kill -0 "$job" || exit 1
  # WebView2 рисует в дочерних окнах. Снимаем видимую область
  # виртуального экрана, чтобы не смешать старые слои с новым кадром.
  local geometry
  geometry=$(xdotool getwindowgeometry --shell "$id" | awk -F= '
    { value[$1]=$2 }
    END { printf "%dx%d%+d%+d", value["WIDTH"], value["HEIGHT"], value["X"], value["Y"] }')
  import -silent -window root -crop "$geometry" +repage "$work/$1.png" || return 1
  # Белое окно не должно считаться успешным запуском.
  [[ $(identify -format %k "$work/$1.png") -gt 100 ]]
}
# В Wine первый кадр WebView2 может появиться с задержкой.
for i in {1..45}; do
  sleep 1
  if capture welcome; then break; fi
done
capture welcome
click() { xdotool mousemove --window "$id" "$1" "$2" click 1; sleep 1; }
click 450 505
sleep 5
# На чистой системе первый язык зависит от настроек Windows.
# Явно выбираем русский, затем английский, чтобы проверить смену языка.
click 239 667
click 263 486
capture russian
click 239 667
click 263 444
# Ждём появления экрана, не нажимая повторно на ссылку или Next.
wait_for_screen() {
  local name=$1 condition=$2
  for i in {1..30}; do
    sleep 1
    if capture "$name" && [[ $(magick "$work/$name.png" -format "%[fx:$condition]" info:) == 1 ]]; then
      echo "$name · $i"
      return 0
    fi
  done
  echo "Не дождались экрана $name. Проверь $work/$name.png"
  return 1
}
# В английской версии кнопка Start lesson короче и выше русской.
# Проверяем её правый край, где при наложении оставался старый кадр.
wait_for_screen english 'p{470,430}.b<0.45 && p{490,460}.b>0.9'
# Кнопка Next и верхняя полоса прогресса при обычном размере окна.
lesson_ready='p{702,655}.r>0.65 && p{702,655}.b<0.45 && abs(p{500,36}.r-p{500,55}.r)>0.03'
click 110 412
wait_for_screen lesson "$lesson_ready"
sleep 2
capture still
# Внешняя рамка X11 может увеличиться без изменения области WebView2.
# Проверяем положение кнопки в нижней части расширенного окна.
wine "$work/resize.exe" 1010 760
wait_for_screen wider 'w==1010 && h==760 && p{807,715}.r>0.65 && p{807,715}.b<0.45 && p{990,740}.r>0.9'
wine "$work/resize.exe" 900 700
wait_for_screen restored "w==900 && h==700 && $lesson_ready"
# При сглаживании кромки кнопки яркость иногда меняется на 1 из 255.
# Смена букв даёт гораздо большую разницу даже на маленьком участке.
compare_region() {
  local first=$1 second=$2 region=$3 same
  same=$(magick "$work/$first.png" "$work/$second.png" -crop "$region" +repage \
    -compose difference -composite -format '%[fx:maxima<=2/255]' info:)
  if [[ "$same" != 1 ]]; then
    echo "Область $region изменилась. Сравни $first.png и $second.png в $work"
    return 1
  fi
}
compare_region english still 180x90+0+608
compare_region still restored 590x125+300+72
compare_region still restored 260x93+0+607
click 750 658
# На следующем шаге есть тёмная панель с сообщением компилятора.
wait_for_screen next 'p{505,470}.r<0.25 && p{505,470}.b<0.25 && p{360,36}.b<0.45'
echo "Проверь снимки welcome.png, english.png, lesson.png, still.png, wider.png, restored.png и next.png в $work"
if [[ -n ${WINDOWS_INSTALLER:-} ]]; then
  # Обновляем приложение или повторно ставим тот же пакет и сверяем закладку.
  sleep 2
  progress=$(find "$WINEPREFIX/drive_c/users" -path '*/io.github.hioshan.rustybolt/progress.json' -print -quit)
  test -n "$progress"
  grep -Fq 's0-02-compiler-errors' "$progress"
  cp "$progress" "$work/before.json"
  wine taskkill /IM rusty-bolt.exe /F
  wait "$job" || true
  timeout 60 wine "$WINDOWS_INSTALLER" /S /NS '/D=C:\RustyTest'
  test -s "$exe"
  if [[ -n ${PREVIOUS_WINDOWS_INSTALLER:-} && "$before" == "$(sha256sum "$exe")" ]]; then
    echo "После обновления исполняемый файл остался прежним" >&2
    exit 1
  fi
  cmp "$work/before.json" "$progress"
  wine "$exe" &
  job=$!
  id=$(timeout 40 xdotool search --sync --onlyvisible --name '^Rusty Bolt$' | head -1)
  for i in {1..35}; do
    sleep 1
    if capture reinstalled; then break; fi
  done
  click 450 505
  sleep 5
  capture resume
  echo "После установки закладка сохранилась. Снимок resume.png"
fi
