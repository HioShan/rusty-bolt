import { readable } from "svelte/store";

export const HATS = {
  none: "Без шапки",
  winter: "Новый год",
  summer: "Лето",
  graduate: "Выпускник",
  cap: "Кепка новичка",
  beret: "Берет мастера",
  pilot: "Авиатор",
  helmet: "Каска инженера",
  witch: "Хэллоуин",
  hearts: "14 февраля",
};
export type Hat = keyof typeof HATS;

export function holiday(date: Date): Hat {
  const day = (date.getMonth() + 1) * 100 + date.getDate();
  if (day >= 1225 || day <= 108) return "winter";
  if (day === 214) return "hearts";
  if (day >= 601 && day <= 607) return "summer";
  if (day === 901) return "graduate";
  if (day >= 1029 && day <= 1031) return "witch";
  return "none";
}

// У Rusty и открытого гардероба одни часы. В полночь учитываем местное время,
// при пробуждении сразу замечаем смену даты или часового пояса.
export const festiveHat = readable<Hat>("none", (set) => {
  let timer: ReturnType<typeof setTimeout>;
  function refresh() {
    clearTimeout(timer);
    const now = new Date();
    set(holiday(now));
    const midnight = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1);
    timer = setTimeout(refresh, Math.min(60_000, midnight.getTime() - now.getTime()));
  }
  refresh();
  document.addEventListener("visibilitychange", refresh);
  window.addEventListener("pageshow", refresh);
  return () => {
    clearTimeout(timer);
    document.removeEventListener("visibilitychange", refresh);
    window.removeEventListener("pageshow", refresh);
  };
});

export function activeHat(everyday: Hat, festive: boolean, event: Hat): Hat {
  return festive && event !== "none" ? event : everyday;
}

// На главной реплика остаётся прежней до следующего открытия экрана.
const lines = {
  resume: ["Закладка на месте!", "Я придержал страницу.", "Продолжим с того же шага?"],
  done: ["Гайка сияет. И я тоже!", "Есть ещё силы на пару строк?", "Урок за плечами, ржавчина позади!"],
  back: ["Моя резьба соскучилась!", "С возвращением, напарник!", "Стряхнём пыль вместе?"],
  perfect: ["Вот это сборка!", "Весь сезон в копилке!", "Теперь ты знаешь, как написать мой паспорт!"],
  start: ["За дело, напарник!", "Гайка на месте, можно начинать!", "Разомнём пальцы?"],
};

const englishLines: typeof lines = {
  resume: ["Bookmark’s right here!", "I saved your spot.", "Pick up where we left off?"],
  done: ["Look at us shine!", "Got a couple more lines in you?", "Another lesson, a little less rust!"],
  back: ["I missed my coding buddy!", "Welcome back, partner!", "Let’s dust off the keyboard!"],
  perfect: ["Now that’s a solid build!", "Every lesson in the bag!", "You can write my bolt passport now!"],
  start: ["Let’s get to work, partner!", "Nut and bolt at the ready!", "Time to warm up those fingers?"],
};

export function greeting(kind: keyof typeof lines, language: "ru" | "en"): string {
  const choices = language === "en" ? englishLines[kind] : lines[kind];
  const key = "rusty-bolt.line." + kind;
  let index = Math.floor(Math.random() * choices.length);
  try {
    if (localStorage.getItem(key) === String(index)) index = (index + 1) % choices.length;
    localStorage.setItem(key, String(index));
  } catch {
    // Без доступа к памяти реплики могут повторяться.
  }
  return choices[index];
}

// Награда привязана к достижению. Уже заработанные значки тоже учитываются.
export const wardrobe = [
  { id: "none", need: "" },
  { id: "cap", need: "first-lesson" },
  { id: "beret", need: "own-code" },
  { id: "pilot", need: "streak-7" },
  { id: "helmet", need: "project-0" },
  { id: "graduate", need: "season-0" },
] as const;

export type Outfit = typeof wardrobe[number]["id"];

export function rewardFor(id: string) {
  return wardrobe.find((item) => item.need && item.need === id)?.id;
}

export function canWear(id: Outfit, achievements: { id: string; day: string | null }[]) {
  const item = wardrobe.find((entry) => entry.id === id);
  return !!item && (!item.need || achievements.some((a) => a.id === item.need && a.day !== null));
}
