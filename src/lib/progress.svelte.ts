// Прогресс ученика: пройденные уроки, дни с занятиями, серия дней, ржавчина
// Rusty, достижения и места в брошенных уроках.
//
// Прогресс хранит и считает часть приложения на Rust: файл progress.json в
// папке данных приложения на этом устройстве (src-tauri/src/store.rs), расчёты —
// в src-tauri/src/progress.rs. Здесь только копия для экранов и функции,
// которые просят Rust что-то записать. Описания ниже повторяют структуры из
// progress.rs на языке TypeScript.
import { invoke } from "@tauri-apps/api/core";

/** Запись о пройденном уроке. Дни записаны как «2026-12-08». */
export interface LessonRecord {
  /** Когда урок пройден впервые. */
  first_day: string;
  /** Когда урок пройден в последний раз. */
  last_day: string;
  /** Сколько раз урок пройден до итога. */
  times: number;
  /** Лучший результат: сколько упражнений решено с первой попытки. */
  best: number;
  /** Сколько в уроке было упражнений. */
  exercises: number;
}

/** Серия дней: сколько дней подряд идут занятия. */
export interface Streak {
  /** Текущая серия. Жива, если последнее занятие было сегодня или вчера. */
  current: number;
  /** Самая длинная серия за всё время. */
  best: number;
  /** Было ли занятие сегодня. */
  today: boolean;
  /** Сколько дней прошло с последнего занятия. `null` — занятий ещё не было. */
  gap: number | null;
}

/** Достижение: название, за что даётся и день, когда получено. */
export interface Achievement {
  id: string;
  title: string;
  about: string;
  /** Когда получено. `null` — ещё не получено. */
  day: string | null;
}

/** Пометка «урок брошен на таком-то экране». */
export interface PlaceMark {
  /** Номер экрана, счёт с нуля. */
  index: number;
  /** Сколько в уроке экранов. */
  screens: number;
}

/** Прогресс в том виде, в каком его присылает Rust. */
export interface ProgressView {
  lessons: Record<string, LessonRecord>;
  known: string[] | null;
  reviews: Record<string, { remaining: number; level: number }>;
  /** Дни с занятиями, от старых к новым. */
  days: string[];
  streak: Streak;
  /** Уровень ржавчины Rusty: 0 — блестит, 3 — совсем ржавый. */
  rust: number;
  /** Все достижения по порядку: и полученные, и те, что впереди. */
  achievements: Achievement[];
  /** Уроки, брошенные посередине: имя урока → место. */
  places: Record<string, PlaceMark>;
  /** Почему прогресс не сохраняется в файл. `null` — всё в порядке. */
  problem: string | null;
}

/** Что интерфейс сообщает Rust, когда урок пройден до итога. */
export interface LessonReport {
  /** Имя урока. */
  lesson: string;
  /** Сколько в уроке упражнений. */
  exercises: number;
  /** Сколько из них решено с первой попытки. */
  first_try: number;
  /** Сколько программ написано в «Напиши код» без пропуска. */
  written: number;
}

/** Что Rust отвечает, когда урок пройден. */
export interface Done {
  progress: ProgressView;
  /** Достижения, полученные только что. */
  earned: Achievement[];
  /** Какой была серия дней до урока. */
  streak_before: Streak;
  /** Какой была ржавчина Rusty до урока. */
  rust_before: number;
}

/** Прогресс, пока Rust его не прислал: ничего не пройдено. */
const EMPTY: ProgressView = {
  lessons: {},
  known: null,
  reviews: {},
  days: [],
  streak: { current: 0, best: 0, today: false, gap: null },
  rust: 1,
  achievements: [],
  places: {},
  problem: null,
};

export const progress = $state({
  /** Пришёл ли уже прогресс из Rust. */
  ready: false,
  /** Текст ошибки, если прогресс получить не удалось. */
  problem: "",
  view: EMPTY,
});

/** Сегодняшний день по часам устройства в виде «2026-12-08». */
export function today(): string {
  return dayText(new Date());
}

/** Превращает дату в текст вида «2026-12-08». */
export function dayText(date: Date): string {
  const two = (value: number) => String(value).padStart(2, "0");
  return `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
}

/** Под этим именем отметки о пройденном лежали в прежней версии приложения. */
const OLD_KEY = "rusty-bolt.progress";

/**
 * Отметки из прежней версии приложения: там они хранились в памяти окна
 * (localStorage), а не в файле. Возвращает «имя урока → день» или пусто.
 */
function oldMarks(): Record<string, string> | null {
  try {
    const saved = JSON.parse(localStorage.getItem(OLD_KEY) ?? "null");
    const marks: Record<string, string> = {};
    for (const [id, day] of Object.entries(saved?.lessons ?? {})) {
      if (typeof day === "string") marks[id] = day;
    }
    return Object.keys(marks).length > 0 ? marks : null;
  } catch {
    return null;
  }
}

// Запрос к Rust. Хранится, чтобы не отправлять его дважды.
let loading: Promise<void> | undefined;

/** Загружает прогресс при запуске. Повторные вызовы ничего не делают. */
export function loadProgress(): Promise<void> {
  loading ??= (async () => {
    try {
      const marks = oldMarks();
      if (marks) {
        // Переносим отметки прежней версии в файл и больше к ним не возвращаемся.
        progress.view = await invoke<ProgressView>("progress_adopt", { marks, today: today() });
        localStorage.removeItem(OLD_KEY);
      } else {
        progress.view = await invoke<ProgressView>("progress_get", { today: today() });
      }
    } catch (error) {
      progress.problem = String(error);
    }
    progress.ready = true;
  })();
  return loading;
}

/**
 * Просит прогресс заново. Нужно, когда приложение долго открыто: наступил
 * новый день, и серия с ржавчиной уже другие.
 */
export async function refreshProgress(): Promise<void> {
  if (!progress.ready) return;
  try {
    progress.view = await invoke<ProgressView>("progress_get", { today: today() });
  } catch (error) {
    progress.problem = String(error);
  }
}

/** Сообщает, что урок пройден до итога. Возвращает, что от этого изменилось. */
export async function finishLesson(report: LessonReport): Promise<Done> {
  const done = await invoke<Done>("lesson_done", { report: { ...report, today: today() } });
  progress.view = done.progress;
  return done;
}

/** Запоминает место в уроке: номер экрана и то, что ученик успел ответить. */
export async function savePlace(id: string, index: number, screens: number, state: unknown): Promise<void> {
  try {
    await invoke("lesson_place", { id, index, state });
    // Пометку на экранах обновляем сами, чтобы не запрашивать весь прогресс заново.
    progress.view.places[id] = { index, screens };
  } catch {
    // Место не сохранилось: урок просто начнётся с начала. Ученику об этом знать незачем.
  }
}

/** Начать курс заново: стирает пройденные уроки, дни, достижения и места в уроках. */
export async function resetProgress(): Promise<void> {
  progress.view = await invoke<ProgressView>("progress_reset", { today: today() });
}

/** Код прогресса: текст, который можно перенести на другое устройство. */
export function exportProgress(drafts = false): Promise<string> {
  return invoke<string>("progress_export", { drafts });
}

export interface BackupInfo {
  lessons: number;
  days: number;
  drafts: number;
  skipped: number;
}

export async function restoreBackup(text: string, drafts: boolean) {
  const [view, info] = await invoke<[ProgressView, BackupInfo]>("progress_restore", { text, drafts, today: today() });
  progress.view = view;
  if (view.problem) throw new Error(view.problem);
  return info;
}

/** Прибавляет прогресс из кода, собранного на другом устройстве. */
export async function importProgress(text: string): Promise<void> {
  progress.view = await invoke<ProgressView>("progress_import", { text, today: today() });
}

/** Сколько достижений получено. */
export function earnedCount(): number {
  return progress.view.achievements.filter((achievement) => achievement.day !== null).length;
}
