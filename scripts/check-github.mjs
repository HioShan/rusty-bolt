// Один запрос без ключей. Для обычных тестов без сети есть check-updates.mjs.
import { readFileSync } from "node:fs";
import { describe, latestRelease, packages } from "../src/lib/update.ts";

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
  process.exitCode = 1;
}
