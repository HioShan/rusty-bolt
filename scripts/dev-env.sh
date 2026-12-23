# Переменные окружения для сборки Rusty Bolt.
#
# Подключается в терминале командой:  source scripts/dev-env.sh
# Файл ничего не устанавливает, он только сообщает инструментам сборки,
# где лежат Rust, Java и Android SDK. Подробности — в docs/BUILDING.md.
#
# Каждую переменную можно задать заранее, тогда значение отсюда не используется.

# Rust, установленный через rustup.
export PATH="$HOME/.cargo/bin:$PATH"

# Java нужна только для сборки под Android.
: "${JAVA_HOME:=$HOME/.local/share/rusty-bolt-dev/jdk-21}"
export JAVA_HOME

# Android SDK в стандартной папке.
: "${ANDROID_HOME:=$HOME/Android/Sdk}"
export ANDROID_HOME

# NDK — набор для сборки кода на Rust под Android. Берётся самая новая
# из установленных версий.
if [ -z "${NDK_HOME:-}" ] && [ -d "$ANDROID_HOME/ndk" ]; then
  NDK_HOME="$ANDROID_HOME/ndk/$(ls -1 "$ANDROID_HOME/ndk" | sort -V | tail -1)"
fi
export NDK_HOME

export PATH="$JAVA_HOME/bin:$ANDROID_HOME/platform-tools:$PATH"
