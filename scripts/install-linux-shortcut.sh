#!/usr/bin/env bash
# Ставит ярлык Rusty Bolt в меню приложений и на рабочий стол (Linux).
#
# Зачем это нужно. Рабочий стол узнаёт иконку окна по файлу-ярлыку с тем же
# именем, что и у программы: rusty-bolt.desktop. Пока такого файла нет, в шапке
# окна стоит значок-заглушка. Этот скрипт кладёт иконки и ярлык в домашнюю
# папку пользователя. Системные папки он не трогает, права администратора не нужны.
#
# Запускать в основной системе, не в контейнере для сборки:
#   bash scripts/install-linux-shortcut.sh
# Убрать всё, что скрипт поставил:
#   bash scripts/install-linux-shortcut.sh remove
set -euo pipefail

# Папка проекта: на уровень выше папки, в которой лежит этот скрипт.
project="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

data="${XDG_DATA_HOME:-$HOME/.local/share}"
apps="$data/applications"
icons="$data/icons/hicolor"
shortcut="$apps/rusty-bolt.desktop"

# Папка рабочего стола: её имя зависит от языка системы, поэтому спрашиваем у системы.
desktop="$(xdg-user-dir DESKTOP 2>/dev/null || true)"
if [ -z "$desktop" ] || [ ! -d "$desktop" ] || [ "$desktop" = "$HOME" ]; then
  desktop=""
fi

# Просит рабочий стол перечитать список ярлыков и иконок. Не у всех систем
# есть все эти команды, поэтому ошибки здесь не мешают работе.
refresh() {
  update-desktop-database "$apps" 2>/dev/null || true
  gtk-update-icon-cache -q -t "$icons" 2>/dev/null || true
  kbuildsycoca6 2>/dev/null || kbuildsycoca5 2>/dev/null || true
}

if [ "${1:-}" = "remove" ]; then
  rm -f "$shortcut"
  [ -n "$desktop" ] && rm -f "$desktop/rusty-bolt.desktop"
  for size in 32 64 128 256 512; do
    rm -f "$icons/${size}x${size}/apps/rusty-bolt.png"
  done
  refresh
  echo "Ярлык и иконки Rusty Bolt убраны."
  exit 0
fi

# Какую программу запускать: только чистовую сборку (папка release).
# Пробная сборка из папки debug для ярлыка не годится: команда проверки
# cargo test кладёт на её место вариант для разработки, а он берёт интерфейс
# с сервера разработки и без него показывает только ошибку соединения.
program="$project/src-tauri/target/release/rusty-bolt"
if [ ! -x "$program" ]; then
  echo "Чистовая сборка ещё не сделана. Собери её командой:" >&2
  echo "  npm run tauri build -- --no-bundle" >&2
  echo "Подробности — в docs/BUILDING.md, раздел «Ярлык на Linux»." >&2
  exit 1
fi

# Иконки разных размеров: система сама берёт подходящую.
install_icon() {
  mkdir -p "$icons/$2/apps"
  cp "$project/src-tauri/icons/$1" "$icons/$2/apps/rusty-bolt.png"
}
install_icon 32x32.png 32x32
install_icon 64x64.png 64x64
install_icon 128x128.png 128x128
install_icon 128x128@2x.png 256x256
install_icon icon.png 512x512

# Сам ярлык. StartupWMClass — имя, по которому рабочий стол связывает окно с ярлыком.
mkdir -p "$apps"
cat > "$shortcut" <<SHORTCUT
[Desktop Entry]
Type=Application
Name=Rusty Bolt
Comment=Короткие уроки Rust каждый день
Exec="$program"
Icon=rusty-bolt
Terminal=false
Categories=Education;
StartupWMClass=rusty-bolt
SHORTCUT

# Копия на рабочий стол. Её надо пометить как запускаемую, иначе
# рабочий стол спросит, можно ли доверять этому ярлыку.
if [ -n "$desktop" ]; then
  cp "$shortcut" "$desktop/rusty-bolt.desktop"
  chmod +x "$desktop/rusty-bolt.desktop"
fi

refresh

echo "Готово. Ярлык запускает: $program"
echo "В меню приложений: $shortcut"
[ -n "$desktop" ] && echo "На рабочем столе: $desktop/rusty-bolt.desktop"
exit 0
