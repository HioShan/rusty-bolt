import { invoke } from "@tauri-apps/api/core";
import { progress, today, type ProgressView } from "./progress.svelte";
import { readInvitation } from "./qr";
import { channel, newSecret, randomBytes } from "./sync";

interface Pair {
  host: boolean;
  address: string;
  secret: string;
  auto: boolean;
  last: number;
}

const key = "rusty-bolt.pair";
function load(): Pair | null {
  try {
    const pair = JSON.parse(localStorage.getItem(key) ?? "null");
    if (typeof pair?.address === "string" && typeof pair.host === "boolean" &&
        typeof pair.auto === "boolean" && /^[a-f0-9]{32}$/.test(pair.secret)) return pair;
  } catch {
    // Без сохранённой пары сеть остаётся выключенной.
  }
  return null;
}

export const sync = $state({
  pair: load(),
  message: "",
  busy: false,
  conflicts: [] as string[],
});

let timer: ReturnType<typeof setTimeout>;
let generation = 0;
const available = () => document.visibilityState === "visible" &&
  !location.pathname.startsWith("/lesson/") && progress.ready && !progress.problem && !progress.view.problem;

function persist() {
  if (!sync.pair) return;
  try {
    localStorage.setItem(key, JSON.stringify(sync.pair));
  } catch {
    sync.message = "Не удалось запомнить привязку. Она действует до закрытия приложения.";
  }
}

export function pairDevices(host: boolean, address: string, secret = newSecret()) {
  if (!crypto.subtle) {
    sync.message = "В этом окне недоступно шифрование. Используй ручной перенос.";
    return;
  }
  const ip = address.trim();
  if (!readInvitation(ip + "/" + secret)) {
    sync.message = "Проверь адрес и код подключения.";
    return;
  }
  sync.pair = { host, address: ip, secret, auto: true, last: 0 };
  sync.message = "";
  // Запоминаем пару только после первого удачного приёма данных.
  void exchange();
}

export async function unlink() {
  generation++;
  clearTimeout(timer);
  sync.pair = null;
  sync.conflicts = [];
  sync.message = "";
  try {
    localStorage.removeItem(key);
    await invoke("sync_forget");
  } catch {
    sync.message = "Не удалось полностью удалить привязку. Проверь после перезапуска.";
  }
}

export function toggleAuto() {
  if (!sync.pair) return;
  sync.pair.auto = !sync.pair.auto;
  if (sync.pair.last) persist();
  if (sync.pair.auto) void exchange();
  else {
    generation++;
    clearTimeout(timer);
    sync.message = "Автоматический обмен приостановлен.";
  }
}

export async function exchange() {
  clearTimeout(timer);
  const pair = sync.pair;
  if (sync.busy || !pair) return;
  const attempt = generation;
  sync.busy = true;
  try {
    if (window.RustyBoltSystem && !window.RustyBoltSystem.networkAllowed()) {
      sync.message = "Для обмена нужен доступ к локальной сети.";
      return;
    }
    if (!available()) {
      sync.message = "Для обмена выйди из урока и проверь сохранение прогресса.";
      return;
    }
    const local = Array.from(randomBytes());
    const remote = await invoke<number[]>("lan_begin", { host: pair.host, address: pair.address, nonce: local });
    if (attempt !== generation || !available()) return;
    const link = await channel(pair.secret, pair.host, local, remote);
    const data = await link.encode(await invoke<string>("sync_snapshot"));
    if (attempt !== generation || !available()) return;
    const received = await invoke<string>("lan_finish", { data });
    const text = await link.decode(received);
    if (attempt !== generation || !available()) return;
    const [view, conflicts] = await invoke<[ProgressView, string[]]>("sync_apply", { text, today: today() });
    if (attempt !== generation) return;
    progress.view = view;
    sync.conflicts = conflicts;
    if (view.problem) throw new Error(view.problem);
    pair.last = Date.now();
    sync.message = "Прогресс со второго устройства получен.";
    persist();
  } catch (error) {
    if (attempt === generation && !(pair.last && String(error) === "Жду второе устройство…")) {
      sync.message = String(error);
    }
  } finally {
    sync.busy = false;
    if (sync.pair?.auto) {
      const delay = sync.pair.host ? 350 : sync.pair.last ? 30000 : 3500;
      timer = setTimeout(exchange, available() ? delay : 5000);
    }
  }
}

export function startSync() {
  const wake = () => {
    if (sync.pair?.auto && available()) void exchange();
  };
  wake();
  document.addEventListener("visibilitychange", wake);
  return () => {
    generation++;
    clearTimeout(timer);
    document.removeEventListener("visibilitychange", wake);
  };
}
