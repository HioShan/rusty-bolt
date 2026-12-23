import { invoke } from "@tauri-apps/api/core";
import { progress, today, type ProgressView } from "./progress.svelte";
import { readInvitation } from "./qr";
import { addressProof, channel, findComputer, newSecret, randomBytes } from "./sync";

interface Pair {
  host: boolean;
  address: string;
  secret: string;
  auto: boolean;
  last: number;
}

interface Preview {
  version: string;
  step: number;
  screens: number;
  answered: number;
  code: string | null;
}

export interface DraftConflict {
  id: string;
  local: Preview | null;
  remote: Preview | null;
  reason: "different" | "changed" | "disagree" | "older" | "incompatible";
}

interface Choice {
  local: string | null;
  remote: string | null;
  keep_local: boolean;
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
  sending: false,
  candidate: "",
  listening: "",
  conflicts: [] as DraftConflict[],
  choices: {} as Record<string, Choice>,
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
  sync.listening = "";
  sync.candidate = "";
  sync.conflicts = [];
  sync.choices = {};
  sync.message = "";
  try {
    localStorage.removeItem(key);
    await invoke("sync_forget");
  } catch {
    sync.message = "Не удалось полностью удалить привязку. Проверь после перезапуска.";
  }
}

export function toggleAuto() {
  if (!sync.pair || sync.sending) return;
  sync.pair.auto = !sync.pair.auto;
  if (sync.pair.last) persist();
  if (sync.pair.auto) void exchange();
  else {
    generation++;
    clearTimeout(timer);
    sync.message = "Автоматический обмен приостановлен.";
  }
}

export function chooseDraft(conflict: DraftConflict, keepLocal: boolean) {
  if (!sync.pair || sync.sending || !sync.conflicts.includes(conflict)) return;
  sync.choices[conflict.id] = {
    local: conflict.local?.version ?? null,
    remote: conflict.remote?.version ?? null,
    keep_local: keepLocal,
  };
  if (!sync.busy) void exchange();
}

// Ручной адрес действует до перезапуска. В привязку он попадёт только после
// успешного обмена с устройством, у которого есть ключ этой пары.
export function tryAddress(value: string) {
  const pair = sync.pair;
  if (!pair?.last || sync.sending) return;
  const ip = value.trim();
  if (ip && !readInvitation(ip + "/" + pair.secret)) return;
  sync.candidate = ip;
  sync.message = "";
  if (!sync.busy) void exchange();
  else if (pair.host && pair.auto) generation++;
}

async function transfer(pair: Pair, address: string, active: () => boolean) {
  const local = Array.from(randomBytes());
  const proof = pair.host && pair.last ? await addressProof(pair.secret, address) : null;
  if (!active()) return;
  if (pair.host) sync.listening = address;
  const remote = await invoke<number[]>("lan_begin", { host: pair.host, address, nonce: local, proof });
  if (!active()) return;
  const link = await channel(pair.secret, pair.host, local, remote);
  if (!active()) return;
  sync.sending = true;
  const choices = $state.snapshot(sync.choices);
  const data = await link.encode(await invoke<string>("sync_snapshot", { choices }));
  if (!active()) return;
  const received = await invoke<string>("lan_finish", { data });
  return link.decode(received);
}

async function receive(pair: Pair, active: () => boolean) {
  let address = sync.candidate || pair.address;
  if (pair.host && pair.last && !sync.candidate) {
    address = await invoke<string | null>("lan_address", { preferred: pair.address }) ?? address;
  }
  try {
    return { address, text: await transfer(pair, address, active) };
  } catch (error) {
    // Старый адрес мог достаться другому компьютеру. Проверяем и случай,
    // когда подключение удалось, но зашифрованный ответ принадлежит другой паре.
    if (pair.host || !pair.last || sync.candidate || !active()) throw error;
    sync.sending = false;
    sync.message = "Ищу компьютер в домашней сети…";
    const results = await invoke<[string, number[]][]>("lan_discover", { nonce: Array.from(randomBytes()) });
    const found = await findComputer(pair.secret, results);
    if (!found || !active()) throw error;
    return { address: found, text: await transfer(pair, found, active) };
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
    const active = () => attempt === generation && available();
    const { address, text } = await receive(pair, active);
    if (text === undefined || !active()) return;
    const [view, conflicts] = await invoke<[ProgressView, DraftConflict[]]>("sync_apply", { text, today: today() });
    if (attempt !== generation) return;
    progress.view = view;
    sync.conflicts = conflicts;
    sync.choices = {};
    if (view.problem) throw new Error(view.problem);
    pair.address = address;
    sync.candidate = "";
    pair.last = Date.now();
    sync.message = "Прогресс со второго устройства получен.";
    persist();
  } catch (error) {
    if (attempt === generation && !(pair.last && String(error) === "Жду второе устройство…")) {
      sync.message = String(error);
    }
  } finally {
    sync.sending = false;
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
