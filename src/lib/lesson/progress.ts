// Что ученик успел сделать на экране с упражнением.
//
// Эти данные хранит экран урока, а не само упражнение. Поэтому можно вернуться
// на предыдущий экран, перечитать объяснение и прийти обратно: выбор не пропадёт.
import type { Answer, ExerciseScreen, Screen, Verdict } from "./api";

export interface Progress {
  english?: boolean;
  alternate?: { code: string; given: string | null };
  /** «Выбор ответа»: номер выбранного варианта. «Найди ошибку»: номер отмеченной строки. */
  option: number | null;
  /** Варианты или строки, которые уже проверены и оказались неверными. */
  rejected: number[];
  /** «Заполни пропуск»: слово, вставленное в пропуск. */
  word: string | null;
  /** «Собери код»: номера строк в том порядке, в каком их поставил ученик. */
  picked: number[];
  /** «Напиши код»: то, что ученик набрал. */
  code: string;
  /**
   * «Напиши код» с заготовкой: код, который стоял в поле в начале шага.
   * Пусто, если ученик пишет с чистого листа.
   */
  given: string | null;
  /** Результат последней проверки. Пусто, пока ответ не проверен. */
  verdict: Verdict | null;
  /** Сколько раз ученик нажимал «Проверить». */
  tries: number;
}

/**
 * Чистый лист: ученик на этом экране ещё ничего не делал.
 * Если у упражнения «Напиши код» есть заготовка, в поле сразу стоит она.
 */
export function blankProgress(screen?: Screen): Progress {
  const given = screen?.kind === "write" ? screen.start : null;
  return { option: null, rejected: [], word: null, picked: [], code: given ?? "", given, verdict: null, tries: 0 };
}

/**
 * Мини-проект: программа растёт по шагам. Если ученик сам написал прошлый шаг,
 * следующий начинается с его собственного кода — с его комментариями и отступами, —
 * а не с образца из урока. Вызывается при переходе на экран с номером `to`.
 */
export function carryOver(screens: Screen[], progress: Progress[], to: number): void {
  const screen = screens[to];
  const mine = progress[to];
  if (screen?.kind !== "write" || screen.start === null) return;
  // Шаг уже начат: то, что ученик набрал, не трогаем.
  if (mine.tries > 0 || mine.verdict !== null || mine.code !== mine.given) return;
  // Ищем предыдущий шаг «Напиши код».
  for (let index = to - 1; index >= 0; index -= 1) {
    if (screens[index].kind !== "write") continue;
    const before = progress[index];
    // Пропущенный шаг ученик не писал: тогда остаётся заготовка из урока.
    if (before.verdict?.correct === true) {
      mine.code = before.code;
      mine.given = before.code;
    }
    return;
  }
}

/**
 * Восстанавливает сохранённые ответы брошенного урока. `saved` пришло из файла
 * прогресса, поэтому сначала проверяем, что это действительно список записей
 * нужной длины. Если что-то не так, возвращает `null`: урок начнётся с начала.
 */
export function restoreProgress(saved: unknown, screens: number): Progress[] | null {
  if (!Array.isArray(saved) || saved.length !== screens) return null;
  const restored: Progress[] = [];
  for (const item of saved) {
    if (typeof item !== "object" || item === null) return null;
    // Берём чистый лист и кладём поверх то, что сохранено. Если в новой версии
    // приложения у записи появится новое поле, оно возьмётся из чистого листа.
    const entry: Progress = { ...blankProgress(), ...(item as Partial<Progress>) };
    if (entry.alternate && (typeof entry.alternate.code !== "string" ||
        (entry.alternate.given !== null && typeof entry.alternate.given !== "string"))) delete entry.alternate;
    const sound =
      (entry.option === null || typeof entry.option === "number") &&
      Array.isArray(entry.rejected) &&
      (entry.word === null || typeof entry.word === "string") &&
      Array.isArray(entry.picked) &&
      typeof entry.code === "string" &&
      (entry.given === null || typeof entry.given === "string") &&
      typeof entry.tries === "number";
    if (!sound) return null;
    restored.push(entry);
  }
  return restored;
}

/** Упражнение ли это. На остальных экранах проверять нечего. */
export function isExercise(screen: Screen): screen is ExerciseScreen {
  return (
    screen.kind === "choice" || screen.kind === "order" || screen.kind === "fill" || screen.kind === "write" || screen.kind === "spot"
  );
}

/**
 * Собирает ответ для отправки на проверку.
 * Возвращает `null`, если ученик ещё не закончил: не выбрал вариант или расставил не все строки.
 */
export function answerOf(screen: Screen, progress: Progress): Answer | null {
  if (screen.kind === "choice") {
    return progress.option === null ? null : { kind: "choice", option: progress.option };
  }
  if (screen.kind === "spot") {
    return progress.option === null ? null : { kind: "spot", line: progress.option };
  }
  if (screen.kind === "fill") {
    return progress.word === null ? null : { kind: "fill", word: progress.word };
  }
  if (screen.kind === "order") {
    if (progress.picked.length !== screen.lines.length) return null;
    return { kind: "order", lines: progress.picked.map((index) => screen.lines[index]) };
  }
  if (screen.kind === "write") {
    // Пустое поле и поле из одних пробелов — ещё не ответ. Нетронутая заготовка — тоже.
    const code = progress.code.trim();
    if (code === "" || code === (progress.given ?? "").trim()) return null;
    return { kind: "write", code: progress.code };
  }
  return null;
}

/** Убирает результат неверной проверки, чтобы ученик мог попробовать ещё раз. */
export function retry(screen: Screen, progress: Progress): void {
  if ((screen.kind === "choice" || screen.kind === "spot") && progress.option !== null) {
    // Неверный вариант (или строку) запоминаем: он останется на экране зачёркнутым.
    progress.rejected = [...progress.rejected, progress.option];
    progress.option = null;
  }
  if (screen.kind === "fill") {
    progress.word = null;
  }
  // В «Собери код» строки остаются на местах: переставить две проще, чем собирать заново.
  // В «Напиши код» набранное тоже остаётся: исправить одно место проще, чем писать заново.
  progress.verdict = null;
}
