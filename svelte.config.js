// Настройки SvelteKit — основы, на которой написан интерфейс.
//
// У приложения нет веб-сервера, поэтому интерфейс собирается в набор
// готовых файлов (режим «одностраничное приложение»), а Tauri показывает их в окне.
// Подробнее: https://v2.tauri.app/start/frontend/sveltekit/
import adapter from "@sveltejs/adapter-static";
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

/** @type {import('@sveltejs/kit').Config} */
const config = {
  preprocess: vitePreprocess(),
  kit: {
    adapter: adapter({
      fallback: "index.html",
    }),
  },
};

export default config;
