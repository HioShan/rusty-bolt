// Один запрос без ключей. Для обычных тестов без сети есть check-updates.mjs.
import { readFileSync } from "node:fs";
import { describe, GitHubLimit, latestRelease, packages } from "../src/lib/update.ts";

const { version } = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8"));
try {
  const data = await latestRelease();
  for (const platform of Object.keys(packages)) {
    const release = describe(data, version, platform);
    console.log(platform, version, "→", release.tag,
      release.available ? "есть обновление" : "новее нет",
      release.file?.name ?? "нет файла для платформы");
    if (!release.file) process.exitCode = 1;
  }
} catch (error) {
  console.error(error.message);
  if (error instanceof GitHubLimit) console.error("Следующая проверка с", new Date(error.retryAt).toLocaleString("ru-RU"));
  process.exitCode = 1;
}
