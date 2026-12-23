import { getVersion } from "@tauri-apps/api/app";
import { settings } from "./settings.svelte";
import { checkDue, fetchRelease, GitHubLimit, readRelease, saveRelease, validRetry, type Platform } from "./update";

export const platform: Platform = window.RustyBoltSystem ? "android" :
  navigator.userAgent.includes("Windows") ? "windows" : "linux";

const key = "rusty-bolt.last-check";
const cacheKey = key + ".release." + platform;
const retryKey = key + ".retry";
export const updates = $state({
  installed: "", checking: false, error: "", last: 0, cached: false, retryAt: 0,
  release: null as Awaited<ReturnType<typeof fetchRelease>> | null,
});

// По окончании паузы только включаем кнопку. Новый запрос решает сделать ученик.
let retryTimer: ReturnType<typeof setTimeout>;
function pauseChecks(until: number) {
  clearTimeout(retryTimer);
  updates.retryAt = until;
  retryTimer = setTimeout(() => {
    updates.retryAt = 0;
    try { localStorage.removeItem(retryKey); } catch { /* Память недоступна. */ }
  }, until - Date.now());
}

export async function checkUpdates() {
  if (updates.checking || validRetry(updates.retryAt, Date.now())) return;
  updates.checking = true;
  updates.error = "";
  try {
    updates.installed ||= await getVersion();
    updates.release = await fetchRelease(updates.installed, platform);
    updates.last = Date.now();
    updates.cached = false;
    try { localStorage.setItem(cacheKey, saveRelease(updates.release, updates.last)); } catch { /* Память недоступна. */ }
  } catch (error) {
    updates.cached = !!updates.release;
    if (error instanceof GitHubLimit) {
      pauseChecks(error.retryAt);
      try { localStorage.setItem(retryKey, String(error.retryAt)); } catch { /* Пауза до перезапуска. */ }
    } else {
      updates.error = error instanceof Error ? error.message : String(error);
    }
  } finally {
    updates.checking = false;
  }
}

// Суточный интервал действует только для автопроверки. Пауза GitHub — для обеих.
export async function checkAtStart() {
  try {
    const installed = await getVersion();
    if (updates.checking || updates.last) return;
    updates.installed = installed;
    const now = Date.now();
    const saved = readRelease(localStorage.getItem(cacheKey), installed, platform, now);
    if (saved) {
      updates.last = saved.time;
      updates.release = saved.release;
      updates.cached = true;
    }
    const retry = Number(localStorage.getItem(retryKey));
    if (validRetry(retry, now)) {
      pauseChecks(retry);
      return;
    }
    if (!settings.autoUpdateCheck ||
        !checkDue(now, updates.last, Number(localStorage.getItem(key + ".attempt")))) return;
    localStorage.setItem(key + ".attempt", String(now));
  } catch {
    // Без доступа к памяти оставляем ручную проверку.
    return;
  }
  await checkUpdates();
}
