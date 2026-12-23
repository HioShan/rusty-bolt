#!/usr/bin/env bash
# Сборка и тестирование версии Windows x64 на Linux без публикации.
set -euo pipefail
cd "$(dirname "$0")/.."
target=x86_64-pc-windows-gnu
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
# Для инструментов, распакованных в отдельную папку, задаём путь к библиотекам.
if [[ -n ${MINGW_ROOT:-} ]]; then
  export PATH="$MINGW_ROOT/bin:$PATH"
  export CFLAGS_x86_64_pc_windows_gnu="--sysroot=$MINGW_ROOT/x86_64-w64-mingw32/sys-root"
  export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-Clink-arg=$CFLAGS_x86_64_pc_windows_gnu"
fi
command -v x86_64-w64-mingw32-gcc >/dev/null
command -v x86_64-w64-mingw32-windres >/dev/null
npm run check
npm run build
cd src-tauri
cargo build --locked --release --features tauri/custom-protocol --target "$target"
folder="${CARGO_TARGET_DIR:-target}/$target/release"
test -s "$folder/rusty-bolt.exe"
test -s "$folder/WebView2Loader.dll"
echo "Приложение Windows собрано в $folder"
if [[ -n ${WINE_RUNNER:-} ]]; then
  : "${WINEPREFIX:?Укажи отдельный тестовый профиль Wine}"
  export WINEPATH="Z:$(realpath "$folder" | tr "/" "\\\\")${WINEPATH:+;$WINEPATH}"
  export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER="$WINE_RUNNER"
  # Два теста лаборатории требуют Rust и компоновщик внутри Windows.
  cargo test --locked --release --lib --target "$target" -- --skip lab::desktop::reads_both_installed_versions --skip lab::desktop::runs_and_reports_real_errors
fi
