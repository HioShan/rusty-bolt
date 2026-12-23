import { getVersion } from "@tauri-apps/api/app";
import { settings } from "./settings.svelte";
import { checkDue, fetchRelease, readRelease, saveRelease, type Platform } from "./update";

export const platform: Platform = window.RustyBoltSystem ? "android" :
  navigator.userAgent.includes("Windows") ? "windows" : "linux";

const key = "rusty-bolt.last-check";
const cacheKey = key + ".release." + platform;
export const updates = $state({
  installed: "", checking: false, error: "", last: 0, cached: false,
  release: null as Awaited<ReturnType<typeof fetchRelease>> | null,
});

export async function checkUpdates() {
  if (updates.checking) return;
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
    updates.error = error instanceof Error ? error.message : String(error);
  } finally {
    updates.checking = false;
  }
}

// Отдельно ограничиваем неудачные автоматические запросы. При ручной проверке ждать не нужно.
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
    if (!settings.autoUpdateCheck ||
        !checkDue(now, updates.last, Number(localStorage.getItem(key + ".attempt")))) return;
    localStorage.setItem(key + ".attempt", String(now));
  } catch {
    // Без доступа к памяти оставляем ручную проверку.
    return;
  }
  await checkUpdates();
}
