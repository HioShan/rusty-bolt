// Точка входа для компьютера (Linux и Windows).
// На телефоне приложение запускается иначе — через функцию `run` из lib.rs.

// В готовой сборке для Windows не открывать лишнее чёрное окно консоли. Не удалять.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    rusty_bolt_lib::run()
}
