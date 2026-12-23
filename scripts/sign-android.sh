#!/usr/bin/env bash
# Локальная подпись проверенного пакета. Ключ и пароль остаются вне проекта.
set -euo pipefail
umask 077
cd "$(dirname "$0")/.."
source scripts/dev-env.sh

input=${1:-src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release-unsigned.apk}
key=${BOLT_KEYSTORE:-"$HOME/.local/share/rusty-bolt-signing/release.p12"}
password=${BOLT_PASSWORD_FILE:-"$HOME/.config/rusty-bolt-signing/release.pass"}
tools="$ANDROID_HOME/build-tools/36.0.0"
out=src-tauri/target/release/bundle/android
file=rusty-bolt-android-arm64.apk

for path in "$input" "$key" "$password"; do
  if [[ ! -s "$path" ]]; then
    echo "Файл не найден или пуст. Проверь путь $path" >&2
    exit 1
  fi
done
for path in "$key" "$password"; do
  if [[ $(realpath "$path") == "$(pwd -P)"/* ]]; then
    echo "Храни ключ и пароль за пределами проекта." >&2
    exit 1
  fi
done

# Отсекаем отладочную сборку, другую версию и неподходящую архитектуру.
version=$(node -p "require('./src-tauri/tauri.conf.json').version")
info=$("$tools/aapt" dump badging "$input")
if [[ "$info" != "package: name='io.github.hioshan.rustybolt' "* ||
      "$info" != *"versionName='$version'"* ||
      "$info" == *"application-debuggable"* ]] ||
   ! grep -Fxq "native-code: 'arm64-v8a'" <<< "$info"; then
  echo "Нужна чистовая сборка Rusty Bolt $version для Android ARM64." >&2
  exit 1
fi
if "$tools/apksigner" verify "$input" >/dev/null 2>&1; then
  echo "Этот APK уже подписан." >&2
  exit 1
fi
"$tools/zipalign" -c -P 16 4 "$input"

mkdir -p "$out"
temp=$(mktemp -d "$out/signing.XXXXXXXX")
trap 'rm -rf -- "$temp"' EXIT
"$tools/apksigner" sign --ks "$key" --ks-key-alias rusty-bolt \
  --ks-pass "file:$password" --v4-signing-enabled false --out "$temp/$file" "$input"
"$tools/apksigner" verify --verbose --print-certs "$temp/$file"
mv "$temp/$file" "$out/$file"
echo "$out/$file"
