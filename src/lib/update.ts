// Проверяем только опубликованные стабильные версии нашего проекта.
export const repository = "https://github.com/HioShan/rusty-bolt";
export const latestUrl = "https://api.github.com/repos/HioShan/rusty-bolt/releases/latest";
export const packages = {
  android: "rusty-bolt-android-arm64.apk",
  linux: "rusty-bolt-linux-x86_64.AppImage",
  windows: "rusty-bolt-windows-x86_64.exe",
};
export type Platform = keyof typeof packages;

// В двуязычном описании релиза английская часть идёт первой.
// Незнакомое оформление показываем целиком, чтобы не потерять инструкцию.
export function releaseNotes(notes: string, language: "en" | "ru") {
  const parts = notes.split(/\r?\n---[ \t]*\r?\n\s*(?:## )?По-русски[ \t]*\r?\n/);
  if (parts.length !== 2 || parts.some(part => !part.trim())) return notes;
  return parts[language === "en" ? 0 : 1].trim();
}

export class GitHubLimit extends Error {
  retryAt: number;

  constructor(retryAt: number) {
    super("GitHub ограничил запросы. Попробуй позже.");
    this.retryAt = retryAt;
  }
}

// Retry-After — задержка в секундах, X-RateLimit-Reset — время по UTC в секундах.
// При дополнительном ограничении без срока выдерживаем хотя бы минуту.
export function retryTime(headers: Headers, now: number) {
  const delay = Number(headers.get("retry-after"));
  const reset = Number(headers.get("x-ratelimit-reset")) * 1000;
  if (Number.isSafeInteger(delay) && delay > 0 && delay <= 86400) return now + delay * 1000;
  if (headers.get("x-ratelimit-remaining") === "0" && validRetry(reset, now)) return reset;
  return now + 60_000;
}

// Повреждённая запись или перевод часов не должны навсегда отключить проверку.
export function validRetry(time: number, now: number) {
  return Number.isSafeInteger(time) && time > now && time - now <= 86_400_000;
}

export function versionParts(value: string) {
  if (!/^v?(0|[1-9]\d{0,5})\.(0|[1-9]\d{0,5})\.(0|[1-9]\d{0,5})$/.test(value)) {
    throw new Error("Не удалось распознать номер стабильной версии.");
  }
  return value.replace(/^v/, "").split(".").map(Number);
}

export function newer(candidate: string, installed: string) {
  const a = versionParts(candidate);
  const b = versionParts(installed);
  for (let i = 0; i < 3; i++) if (a[i] !== b[i]) return a[i] > b[i];
  return false;
}

interface Asset {
  name: string;
  size: number;
  digest?: string;
  state: string;
}

interface Release {
  tag_name: string;
  draft: boolean;
  prerelease: boolean;
  body?: string;
  assets: Asset[];
}

export function describe(data: Release, installed: string, platform: Platform) {
  if (!data || data.draft !== false || data.prerelease !== false ||
      typeof data.tag_name !== "string" || !Array.isArray(data.assets)) {
    throw new Error("Нет подходящего стабильного релиза.");
  }
  const tag = data.tag_name;
  const available = newer(tag, installed);
  const name = packages[platform];
  const file = data.assets.find((asset) => asset?.name === name && asset.state === "uploaded" &&
    Number.isSafeInteger(asset.size) && asset.size > 0);
  // Ссылки не берём из описания релиза. Путь строим только из проверенных частей.
  return {
    available,
    tag,
    version: tag.replace(/^v/, ""),
    page: repository + "/releases/tag/" + tag,
    notes: typeof data.body === "string" ? data.body.trim().slice(0, 3000) : "",
    file: file ? {
      name,
      size: file.size,
      url: repository + "/releases/download/" + tag + "/" + name,
      digest: typeof file.digest === "string" && /^sha256:[a-f0-9]{64}$/.test(file.digest) ? file.digest.slice(7) : "",
    } : null,
  };
}

export async function fetchRelease(installed: string, platform: Platform) {
  return describe(await latestRelease(), installed, platform);
}

export async function latestRelease(): Promise<Release> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 12000);
  try {
    const response = await fetch(latestUrl, {
      signal: controller.signal, redirect: "error", credentials: "omit", referrerPolicy: "no-referrer",
      cache: "no-store", headers: { Accept: "application/vnd.github+json" },
    });
    if (response.status === 404) throw new Error("Публичный релиз пока недоступен. Возможно, репозиторий закрыт или сборка ещё не опубликована.");
    if (response.status === 403 || response.status === 429) {
      const headers = response.headers;
      if (response.status === 403 && !headers.has("retry-after") && headers.get("x-ratelimit-remaining") !== "0") {
        const reason = await response.json().catch(() => null);
        if (!/rate limit/i.test(reason?.message ?? "")) {
          throw new Error("GitHub отклонил запрос. Открой страницу релизов в браузере.");
        }
      }
      throw new GitHubLimit(retryTime(headers, Date.now()));
    }
    if (!response.ok) throw new Error("GitHub не ответил на запрос. Попробуй позже.");
    const data = await response.json().catch((error) => {
      if (error instanceof SyntaxError) throw new Error("Нет подходящего стабильного релиза.");
      throw error;
    });
    return data;
  } catch (error) {
    if (controller.signal.aborted) throw new Error("GitHub долго не отвечает. Попробуй позже.");
    if (error instanceof TypeError) throw new Error("Нет связи с GitHub. Учиться можно без интернета.");
    throw error;
  } finally {
    clearTimeout(timer);
  }
}

// Пример проходит ту же проверку версии и имени файла, но не делает сетевых запросов.
export function preview(installed: string, platform: Platform) {
  const [major, minor] = versionParts(installed);
  return describe({
    tag_name: `v${major}.${minor + 1}.0`, draft: false, prerelease: false,
    body: "• Новые задания для повторения\n• Улучшены подсказки Rusty\n• Удобнее искать примеры кода",
    assets: [{ name: packages[platform], size: 33554432, state: "uploaded" }],
  }, installed, platform);
}

// Храним только данные выбранной сборки. Даже после перезапуска ссылки
// строятся заново из проверенных имени, платформы и номера версии.
export function saveRelease(release: ReturnType<typeof describe>, time: number) {
  const file = release.file;
  return JSON.stringify({
    time, tag_name: release.tag, body: release.notes, draft: false, prerelease: false,
    assets: file ? [{ name: file.name, size: file.size, state: "uploaded",
      digest: file.digest ? "sha256:" + file.digest : "" }] : [],
  });
}

export function readRelease(raw: string | null, installed: string, platform: Platform, now: number) {
  if (!raw) return null;
  try {
    const data = JSON.parse(raw);
    if (!Number.isSafeInteger(data.time) || data.time <= 0 || data.time > now) return null;
    const release = describe(data, installed, platform);
    return { time: data.time as number, release };
  } catch {
    return null;
  }
}

export function checkDue(now: number, success: number, attempt: number) {
  const valid = [success, attempt].filter(time => Number.isSafeInteger(time) && time > 0 && time <= now);
  return !valid.length || now - Math.max(...valid) >= 86400000;
}
