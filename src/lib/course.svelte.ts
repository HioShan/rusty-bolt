import { settings } from "./settings.svelte";
// Курс: сезоны и уроки.
//
// Список сезонов и уроков приходит из части приложения на Rust один раз, при
// запуске. Какие уроки пройдены, знает прогресс (src/lib/progress.svelte.ts).
import { listLessons, listSeasons, type LessonCard, type Season } from "$lib/lesson/api";
import { progress } from "$lib/progress.svelte";

/** Сезон вместе со своими уроками. */
export interface SeasonWithLessons extends Season {
  lessons: LessonCard[];
}

/**
 * Урок в списке: пройден, начат и брошен посередине, следующий по порядку
 * или ещё впереди.
 */
export type LessonState = "done" | "known" | "started" | "now" | "next";

export const course = $state({
  /** Сезоны, в которых уже есть уроки. */
  seasons: [] as SeasonWithLessons[],
  /** Все уроки подряд, по порядку курса. */
  lessons: [] as LessonCard[],
  /** Пришёл ли уже список из Rust. */
  ready: false,
  /** Текст ошибки, если список получить не удалось. */
  problem: "",
});

// Запрос к Rust. Хранится, чтобы не отправлять его дважды.
let loading: Promise<void> | undefined;

/** Загружает список сезонов и уроков. Повторные вызовы ничего не делают. */
export function loadCourse(): Promise<void> {
  loading ??= (async () => {
    try {
      const [seasons, lessons] = await Promise.all([listSeasons(), listLessons()]);
      course.lessons = lessons;
      course.seasons = seasons
        .map((season) => ({ ...season, lessons: lessons.filter((lesson) => lesson.season === season.number) }))
        // Сезоны, для которых уроки ещё не написаны, не показываем.
        .filter((season) => season.lessons.length > 0);
    } catch (error) {
      course.problem = String(error);
    }
    course.ready = true;
  })();
  return loading;
}

/** Пройден ли урок. */
export function isDone(id: string): boolean {
  return progress.view.lessons[id] !== undefined;
}

/** Брошен ли урок посередине: открывали, ушли дальше первого экрана и не дошли до итога. */
export function isStarted(id: string): boolean {
  return (progress.view.places[id]?.index ?? 0) > 0;
}

// Предыдущие темы сезона 0. Ветки терминала и комментариев независимы от переменных.
const requires: Record<number, number[]> = {
  1: [], 2: [1], 3: [1], 4: [1], 5: [4], 6: [4], 7: [5, 6], 8: [1], 9: [1, 2, 3, 4, 5, 6, 7, 8],
};

export function prerequisites(lesson: LessonCard): LessonCard[] {
  if (lesson.season === 1) {
    // После теста мини-проект остаётся добровольным.
    return course.lessons.filter(item => lesson.number === 1
      ? item.season === 0 && !item.project
      : item.season === 1 && item.number === lesson.number - 1);
  }
  const numbers = lesson.season === 0 ? requires[lesson.number] ?? [] : [];
  return course.lessons.filter(item => item.season === 0 && numbers.includes(item.number));
}

export function familiar(id: string): boolean {
  return isDone(id) || !!progress.view.known?.includes(id);
}

export function missing(lesson: LessonCard): LessonCard[] {
  return prerequisites(lesson).filter(item => !familiar(item.id));
}

/** Рекомендация учитывает тест. Мини-проект остаётся доступен на карте. */
export function nextLesson(): LessonCard | null {
  return course.lessons.find(lesson => !familiar(lesson.id) && !missing(lesson).length &&
    !(lesson.season === 0 && lesson.project && prerequisites(lesson).some(item => !isDone(item.id)))) ?? null;
}

/**
 * Урок, брошенный посередине: первый такой по порядку курса. Если таких нет — пусто.
 * Уже пройденные уроки не считаются: заглянуть в старый урок и уйти — не значит его бросить.
 */
export function startedLesson(): LessonCard | null {
  return course.lessons.find((lesson) => isStarted(lesson.id) && !isDone(lesson.id)) ?? null;
}

/** Сколько уроков пройдено. Считаются только уроки, которые есть в курсе сейчас. */
export function doneCount(): number {
  return course.lessons.filter((lesson) => isDone(lesson.id)).length;
}

/** В каком состоянии урок: начат, пройден, следующий по порядку или впереди. */
export function lessonState(id: string): LessonState {
  // «Пройден» важнее «начат»: пройденный урок остаётся пройденным, даже если
  // его открыли ещё раз и не дошли до конца.
  if (isDone(id)) return "done";
  if (isStarted(id)) return "started";
  if (familiar(id)) return "known";
  return nextLesson()?.id === id ? "now" : "next";
}

/** «1 упражнение», «3 упражнения», «6 упражнений» — слово зависит от числа. */
export function exercisesText(count: number): string {
  if (settings.language === "en") return count + (count === 1 ? " exercise" : " exercises");
  return `${count} ${plural(count, "упражнение", "упражнения", "упражнений")}`;
}

/** «1 день», «3 дня», «6 дней». */
export function daysText(count: number): string {
  if (settings.language === "en") return count + (count === 1 ? " day" : " days");
  return `${count} ${plural(count, "день", "дня", "дней")}`;
}

/** Выбирает форму слова по числу: 1 урок, 2 урока, 5 уроков. */
export function plural(count: number, one: string, few: string, many: string): string {
  const lastTwo = count % 100;
  const last = count % 10;
  if (lastTwo >= 11 && lastTwo <= 14) return many;
  if (last === 1) return one;
  if (last >= 2 && last <= 4) return few;
  return many;
}
