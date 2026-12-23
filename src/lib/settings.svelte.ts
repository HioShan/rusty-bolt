// Настройки приложения: тема, шрифты, размеры, клавиатура.
//
// Они хранятся в памяти самого приложения на этом устройстве (localStorage)
// и никуда не отправляются. Файл называется .svelte.ts, потому что в нём есть
// $state — «живые» данные Svelte: когда они меняются, экран перерисовывается сам.
//
// Как настройка попадает на экран. Функция apply записывает настройки в атрибуты
// страницы: data-theme, data-font и так далее. По этим атрибутам файл src/app.css
// выбирает цвета, шрифты и размеры. Остальное (клавиатуру, заставку, автоотступ)
// экраны читают прямо из объекта settings.

import { wardrobe, type Outfit } from "./mascot/calendar";

/** Тема: как в системе, светлая или тёмная. */
export type ThemeChoice = "system" | "light" | "dark";

/** Шрифт текста: тот, что стоит в системе, округлый или с засечками. */
export type TextFont = "system" | "round" | "serif";

/** Шрифт кода: системный или один из двух вложенных в приложение. */
export type CodeFont = "system" | "jetbrains" | "fira";

/** Размер: мелкий, обычный или крупный. */
export type Size = "small" | "normal" | "large";

/** Чем набирать код на телефоне: клавиатурой приложения или клавиатурой телефона. */
export type KeyboardChoice = "builtin" | "system";

/** Оформление встроенной клавиатуры. */
export type KeyboardLook = "plain" | "terminal" | "rust";

export interface Settings {
  language: "ru" | "en";
  theme: ThemeChoice;
  /** Шрифт текста. */
  font: TextFont;
  zoom: number;
  autoUpdateCheck: boolean;
  chatter: boolean;
  festive: boolean;
  outfit: Outfit;
  /** Размер текста уроков. */
  textSize: Size;
  /** Меньше движения: Rusty стоит спокойно, экраны сменяются без выезда. */
  calm: boolean;
  /** Показывать ли заставку при запуске. */
  welcome: boolean;
  /** Шрифт кода. */
  codeFont: CodeFont;
  /** Размер кода: считается от размера текста. */
  codeSize: Size;
  /** Ставить ли отступ на новой строке кода автоматически. */
  autoIndent: boolean;
  /** Чем набирать код на телефоне. */
  keyboard: KeyboardChoice;
  /** Показывать ли клавиатуру приложения на компьютере. */
  screenKeyboard: boolean;
  keyboardLook: KeyboardLook;
  /** Клавиши встроенной клавиатуры повыше. */
  bigKeys: boolean;
}

/** Настройки нового пользователя. */
const DEFAULTS: Settings = {
  // Берём основной язык системы. Сохранённый вручную выбор заменит его в load().
  language: /^ru(?:[-_]|$)/i.test(navigator.language || navigator.languages?.[0] || "") ? "ru" : "en",
  theme: "system",
  font: "system",
  zoom: 100,
  autoUpdateCheck: false,
  chatter: true,
  festive: true,
  outfit: "none",
  textSize: "normal",
  calm: false,
  welcome: true,
  // Шрифт кода по умолчанию вложен в приложение: так код выглядит одинаково
  // на Linux, Android и Windows, каким бы ни был моноширинный шрифт системы.
  codeFont: "jetbrains",
  codeSize: "normal",
  autoIndent: true,
  keyboard: "builtin",
  screenKeyboard: false,
  keyboardLook: "plain",
  bigKeys: false,
};

/**
 * Какие значения бывают у настроек-«выборов». Настроек-выключателей здесь нет:
 * у них значений всего два, «да» и «нет».
 */
const CHOICES: Partial<Record<keyof Settings, readonly string[]>> = {
  language: ["ru", "en"],
  outfit: wardrobe.map((item) => item.id),
  theme: ["system", "light", "dark"],
  font: ["system", "round", "serif"],
  textSize: ["small", "normal", "large"],
  codeFont: ["system", "jetbrains", "fira"],
  codeSize: ["small", "normal", "large"],
  keyboard: ["builtin", "system"],
  keyboardLook: ["plain", "terminal", "rust"],
};

/** Под этим именем настройки лежат в памяти. То же имя записано в src/app.html. */
const KEY = "rusty-bolt.settings";

/** Языки приложения. Доступные языки и будущие переводы. */
export const LANGUAGES = [
  { code: "en", name: "English", ready: true },
  { code: "ru", name: "Русский", ready: true },
  { code: "es", name: "Español", ready: false },
  { code: "fr", name: "Français", ready: false },
  { code: "de", name: "Deutsch", ready: false },
] as const;

/** Читает настройки из памяти. Чего в памяти нет или что испорчено, берётся из DEFAULTS. */
function load(): Settings {
  const result: Record<string, unknown> = { ...DEFAULTS };
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    for (const key of Object.keys(DEFAULTS) as (keyof Settings)[]) {
      const value = saved[key];
      const allowed = CHOICES[key];
      // Настройка-выбор должна быть одним из известных значений, выключатель — «да» или «нет».
      const fits = key === "zoom" ? Number.isInteger(value) && value >= 75 && value <= 175 : allowed ? allowed.includes(value) : typeof value === "boolean";
      if (fits) result[key] = value;
    }
  } catch {
    // Память недоступна или в ней мусор: работаем с настройками по умолчанию.
  }
  return result as unknown as Settings;
}

/** Текущие настройки. Читать можно откуда угодно, менять — функциями ниже. */
export const settings: Settings = $state(load());

// Тёмная ли тема включена в системе. Следим за этим, чтобы приложение
// переключалось вместе с системой, пока пользователь не выбрал тему сам.
const systemDark = matchMedia("(prefers-color-scheme: dark)");
let systemIsDark = $state(systemDark.matches);
systemDark.addEventListener("change", (event) => {
  systemIsDark = event.matches;
  apply();
});

// Включено ли «меньше движения» в самой системе.
const systemCalm = matchMedia("(prefers-reduced-motion: reduce)");
let systemIsCalm = $state(systemCalm.matches);
systemCalm.addEventListener("change", (event) => {
  systemIsCalm = event.matches;
  apply();
});

/** Тема, которая сейчас на экране: уже без варианта «как в системе». */
export function currentTheme(): "light" | "dark" {
  if (settings.theme === "system") return systemIsDark ? "dark" : "light";
  return settings.theme;
}

/** Надо ли обходиться без движения: так выбрано в настройках приложения или системы. */
export function lessMotion(): boolean {
  return settings.calm || systemIsCalm;
}

/** Записывает настройки в атрибуты страницы. По ним src/app.css выбирает цвета, шрифты и размеры. */
function apply() {
  const root = document.documentElement;
  root.lang = settings.language;
  window.RustyBoltSystem?.reminderLanguage(settings.language === "en");
  const theme = currentTheme();
  root.style.setProperty("--zoom", String(settings.zoom / 100));
  root.dataset.theme = theme;
  root.dataset.font = settings.font;
  root.dataset.textSize = settings.textSize;
  root.dataset.codeFont = settings.codeFont;
  root.dataset.codeSize = settings.codeSize;
  root.dataset.calm = lessMotion() ? "yes" : "no";
  // На Android просим систему перекрасить значки в полосе с часами: на тёмном
  // фоне они должны быть светлыми. На компьютере объекта RustyBoltSystem нет.
  window.RustyBoltSystem?.setDarkTheme(theme === "dark");
}

function save() {
  try {
    localStorage.setItem(KEY, JSON.stringify(settings));
  } catch {
    // Не получилось сохранить: настройка проживёт до закрытия приложения.
  }
}

// Настройки могли поменять в другом окне этого же приложения.
// Браузер сообщает об этом событием storage.
window.addEventListener("storage", (event) => {
  if (event.key !== KEY) return;
  Object.assign(settings, load());
  apply();
});

// Настройки применяются сразу, как только приложение их прочитало.
apply();

/** Меняет одну настройку: записывает, применяет и сохраняет. */
export function setSetting<Name extends keyof Settings>(name: Name, value: Settings[Name]) {
  settings[name] = value;
  apply();
  save();
}

/** Возвращает все настройки к тем, что были при первом запуске. */
export function resetSettings() {
  Object.assign(settings, DEFAULTS);
  window.RustyBoltSystem?.setReminder(-1);
  apply();
  save();
}

export function setTheme(theme: ThemeChoice) {
  setSetting("theme", theme);
}

/** Масштаб запоминается только на этом компьютере. */
export function zoomKey(event: KeyboardEvent) {
  if (!event.ctrlKey || event.altKey || event.metaKey || window.RustyBoltSystem) return;
  if (!["+", "=", "-", "0"].includes(event.key)) return;
  event.preventDefault();
  const step = event.key === "-" ? -5 : 5;
  setSetting("zoom", event.key === "0" ? 100 : Math.min(175, Math.max(75, settings.zoom + step)));
}
