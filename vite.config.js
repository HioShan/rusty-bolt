// Настройки Vite — инструмента, который собирает интерфейс приложения
// из файлов в папке src в обычные HTML, CSS и JavaScript.
import { defineConfig } from "vite";
import { sveltekit } from "@sveltejs/kit/vite";
// @ts-expect-error без пакета @types/node редактор не знает этот модуль
import process from "node:process";

// Tauri задаёт этот адрес, когда приложение запускается на телефоне
// в режиме разработки: телефон должен достучаться до компьютера по сети.
const host = process.env.TAURI_DEV_HOST;

export default defineConfig(() => ({
  plugins: [sveltekit()],

  // Не очищать экран терминала, чтобы не терялись ошибки сборки Rust.
  clearScreen: false,
  server: {
    // Tauri ждёт интерфейс именно на этом порту. Если порт занят — остановиться,
    // а не молча взять другой.
    port: 1420,
    strictPort: true,
    host: host || "127.0.0.1",
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // За папкой с Rust-кодом следит сам Tauri, Vite её не трогает.
      ignored: ["**/src-tauri/**"],
    },
  },
}));
