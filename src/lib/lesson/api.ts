// Связь интерфейса с частью приложения на Rust.
//
// Интерфейс сам ничего не знает об уроках: он просит их у Rust через команды.
// Команды описаны в src-tauri/src/lib.rs, а данные, которые они возвращают, —
// в src-tauri/src/lesson.rs. Описания ниже повторяют те структуры на языке
// TypeScript, чтобы редактор и проверка `npm run check` ловили опечатки.
import { settings } from "$lib/settings.svelte";
import { invoke } from "@tauri-apps/api/core";
import type { Mood } from "$lib/mascot/moods";

/** Сезон курса: номер и название. */
export interface Season {
  number: number;
  title: string;
}

/** Карточка урока для списка на главном экране. */
export interface LessonCard {
  id: string;
  season: number;
  number: number;
  title: string;
  /** Главная мысль урока одной фразой. */
  idea: string;
  /** Сколько в уроке упражнений. */
  exercises: number;
  /** Сколько из них — «Напиши код». */
  writing: number;
  /** Это мини-проект сезона: урок, где по шагам пишут целую программу. */
  project: boolean;
}

/** Источник, на который опирается урок. */
export interface Source {
  title: string;
  url: string;
}

/** Один шаг схемы со стрелками. */
export interface Step {
  title: string;
  text: string;
}

/** Одна реплика диалога в рубрике. */
export interface Say {
  who: "rusty" | "novice";
  text: string;
}

/** Вариант ответа. Верный он или нет, интерфейс не знает. */
export interface OptionView {
  /** Номер варианта. Его интерфейс отправляет на проверку. */
  id: number;
  text: string;
}

/** Экран с текстом: крючок или шаг объяснения. */
export interface MemoryFrame {
  line: number;
  source: string;
  caption: string;
  owner: string | null;
  value: string | null;
  moved: string | null;
  readers: string[];
  writer: string | null;
}

export interface ExecutionFrame {
  line: number;
  action: "bind" | "assign" | "shadow" | "yes" | "no" | "print" | "break" | "next" | "end";
  values: [string, number][];
}

export interface PageScreen {
  execution?: ExecutionFrame[];
  kind: "page";
  role: "hook" | "explain";
  title: string;
  text: string;
  code: string | null;
  /** Что программа печатает на экране. */
  output: string | null;
  /** Что ответил компилятор, если пример намеренно не компилируется. */
  error: string | null;
  /** Номера строк кода, которые надо подсветить. Счёт с единицы. */
  highlight: number[];
  /** Номера строк в ответе компилятора, которые надо подсветить. Счёт с единицы. */
  error_highlight: number[];
  /** Что видно в окне терминала: команды и ответы на них. */
  terminal: string | null;
  /** Текст под примером кода. */
  note: string | null;
  mood: Mood;
  steps: Step[];
  frames: MemoryFrame[];
  slice_demo: string | null;
}

/** Рубрика с диалогом. */
export interface RubricScreen {
  kind: "rubric";
  rubric: "questions" | "debate" | "compiler";
  title: string;
  lines: Say[];
}

/** Упражнение: выбрать один вариант. */
export interface ChoiceScreen {
  kind: "choice";
  label: string;
  question: string;
  code: string | null;
  /** Варианты — это то, что программа печатает: показываем их шрифтом для кода. */
  printed: boolean;
  /**
   * Ответ компилятора, который видно ещё до ответа ученика, — в упражнении
   * «Переведи компилятор». В остальных он приходит только с верным ответом.
   */
  error: string | null;
  options: OptionView[];
}

/** Упражнение: расставить строки кода по порядку. Строки приходят перемешанными. */
export interface OrderScreen {
  kind: "order";
  label: string;
  question: string;
  lines: string[];
}

/** Упражнение: вставить слово на место пропуска `___`. */
export interface FillScreen {
  kind: "fill";
  label: string;
  question: string;
  code: string;
  options: string[];
}

/** Упражнение: написать программу самому. Образца здесь нет: его знает только Rust. */
export interface WriteScreen {
  kind: "write";
  label: string;
  question: string;
  /** Заготовка: код, который уже стоит в поле. Пусто — ученик пишет с чистого листа. */
  start: string | null;
}

/**
 * Упражнение: отметить строку, в которой компилятор найдёт ошибку.
 * Какая это строка, здесь не сказано: это знает только Rust.
 */
export interface SpotScreen {
  kind: "spot";
  label: string;
  question: string;
  code: string;
}

/** Итог урока. */
export interface SummaryScreen {
  kind: "summary";
  idea: string;
  fact: string;
  sources: Source[];
}

/** Экран с упражнением. */
export type ExerciseScreen = ChoiceScreen | OrderScreen | FillScreen | WriteScreen | SpotScreen;

/** Любой экран урока. Какой именно — говорит поле `kind`. */
export type Screen = PageScreen | RubricScreen | ExerciseScreen | SummaryScreen;

/** Урок целиком. */
export interface LessonView {
  id: string;
  season: number;
  number: number;
  title: string;
  /** Сверено ли содержание урока с источниками. */
  checked: boolean;
  screens: Screen[];
}

/** Ответ ученика, который уходит на проверку. */
export type Answer =
  | { kind: "choice"; option: number }
  | { kind: "order"; lines: string[] }
  | { kind: "fill"; word: string }
  | { kind: "write"; code: string }
  // Номер строки с ошибкой, счёт с единицы.
  | { kind: "spot"; line: number }
  // Ученик пропускает «Напиши код» и просит показать образец.
  | { kind: "skip" };

/** Результат проверки ответа. */
export interface Verdict {
  misplaced?: number;
  difference?:
    | { kind: "changed"; line: number; got: string; want: string }
    | { kind: "missing"; after: string | null; want: string }
    | { kind: "extra"; line: number; got: string };
  hint?: string;
  correct: boolean;
  /** Объяснение после верного ответа или подсказка после неверного. */
  message: string;
  /** Настоящий текст ошибки компилятора, если код из упражнения не компилируется. */
  error: string | null;
  /** Что печатает программа из упражнения. */
  output: string | null;
  /** Образец из «Напиши код». Приходит, только если упражнение пропущено. */
  sample: string | null;
  /** Упражнение пропущено: ученик попросил показать образец. */
  skipped: boolean;
}

/** Значок, которым в коде отмечен пропуск. Такой же записан в lesson.rs. */
export const GAP = "___";

/** Просит у Rust сезоны курса с названиями. */
export function listSeasons(): Promise<Season[]> {
  return invoke<Season[]>("season_list");
}

/** Просит у Rust список уроков. */
export function listLessons(): Promise<LessonCard[]> {
  return invoke<LessonCard[]>("lesson_list");
}

/** Урок вместе с местом, на котором его бросили в прошлый раз. */
export interface Opened {
  lesson: LessonView;
  /** Пусто, если урок открыт с начала. */
  place: {
    /** Номер экрана, счёт с нуля. */
    index: number;
    /** Что ученик успел ответить: то, что интерфейс сам отдал на хранение. */
    state: unknown;
  } | null;
}

/**
 * Просит у Rust урок с именем `id`.
 * `resume` — продолжить с места, на котором урок бросили: тогда варианты ответов
 * стоят так же, как в прошлый раз.
 */
export function openLesson(id: string, resume: boolean): Promise<Opened> {
  return invoke<Opened>("lesson_open", { id, resume });
}

/** Отправляет в Rust ответ на экране `screen` (счёт с нуля) и получает результат проверки. */
export function checkAnswer(id: string, screen: number, answer: Answer): Promise<Verdict> {
  return invoke<Verdict>("lesson_check", { id, screen, answer, english: settings.language === "en" });
}
