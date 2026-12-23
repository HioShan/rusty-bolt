import type { Progress } from "./progress";
import type { LessonView, PageScreen, Screen, Verdict } from "./api";
import { settings } from "../settings.svelte";
import labels from "../../../content/en/labels.json";

type Dictionary = Record<string, string>;
const lessons = import.meta.glob<Dictionary>("../../../content/en/s*-*.json", {
  eager: true, import: "default",
});

// Варианты, код и ответы остаются на своих местах при смене языка.
export function hasEnglish(id: string) {
  return Object.hasOwn(lessons, `../../../content/en/${id}.json`);
}

export function lessonText(id: string, value: string) {
  if (settings.language !== "en" || !hasEnglish(id)) return value;
  const words = lessons[`../../../content/en/${id}.json`];
  const key = value.trim();
  if (Object.hasOwn(words, key)) return words[key];
  return Object.hasOwn(labels, key) ? labels[key as keyof typeof labels] : value;
}

// Переводим целый образец, сохраняя отступ в начале строки «Собери код».
export function englishExample(id: string, value: string) {
  const words = lessons[`../../../content/en/${id}.json`];
  if (!words || !Object.hasOwn(words, value.trim())) return value;
  return value.slice(0, value.length - value.trimStart().length) + words[value.trim()];
}

// Сохраняем ввод отдельно от образца. Старые сохранения содержат русские заготовки.
export function switchExamples(id: string, screen: Screen, work: Progress, english: boolean) {
  if (!!work.english === english || !hasEnglish(id)) return;
  const words = lessons[`../../../content/en/${id}.json`];
  const convert = (value: string) => english ? englishExample(id, value)
    : Object.keys(words).find(key => words[key] === value) ?? value;
  if (screen.kind === "write") {
    const given = screen.start;
    const previous = work.alternate;
    work.alternate = { code: work.code, given: work.given };
    work.given = previous ? previous.given : given;
    work.code = work.verdict?.correct ? convert(work.code) : previous?.code ?? given ?? "";
    if (work.verdict && !work.verdict.correct && !work.verdict.skipped) work.verdict = null;
  }
  if (work.verdict) {
    for (const key of ["output", "sample", "error"] as const) {
      const value = work.verdict[key];
      if (value) work.verdict[key] = convert(value);
    }
  }
  work.english = english;
}

// Сравнение выполняет Rust. Не разбираем русский текст и не меняем код ученика.
export function verdictText(id: string, verdict: Verdict) {
  const diff = verdict.difference;
  if (!diff || settings.language !== "en" || !hasEnglish(id)) {
    return lessonText(id, verdict.message);
  }
  const quote = (part: string) => part.includes("`")
    ? "“" + part.replaceAll("`", "[backtick]") + "”"
    : "`" + part + "`";
  let message: string;
  switch (diff.kind) {
    case "changed":
      message = `The first difference is on line ${diff.line}. You wrote ${quote(diff.got)} where the example uses ${quote(diff.want)}.`;
      break;
    case "missing":
      message = diff.after === null
        ? "The editor is empty. Write your program and select Check."
        : `Your program ends early. The example has ${quote(diff.want)} after ${quote(diff.after)}.`;
      break;
    case "extra":
      message = `There’s an extra ${quote(diff.got)} on line ${diff.line}. The example ends just before it.`;
      break;
  }
  return verdict.hint ? message + "\n\n" + lessonText(id, verdict.hint) : message;
}

export function localScreen(id: string, screen: PageScreen): PageScreen;
export function localScreen(id: string, screen: Screen): Screen;
export function localScreen(id: string, screen: Screen): Screen {
  if (settings.language !== "en" || !hasEnglish(id)) return screen;
  const translate = (value: string) => lessonText(id, value);
  const example = (value: string) => englishExample(id, value);
  const optional = (value: string | null) => value === null ? null : example(value);
  const text = <U extends { text: string }>(item: U) => ({ ...item, text: translate(item.text) });
  const title = <U extends { title: string }>(item: U) => ({ ...item, title: translate(item.title) });
  switch (screen.kind) {
    case "page":
      return { ...title(text(screen)), note: screen.note && translate(screen.note),
        code: optional(screen.code), output: optional(screen.output),
        terminal: optional(screen.terminal), error: optional(screen.error),
        frames: screen.frames.map(frame => ({ ...frame, source: example(frame.source), value: optional(frame.value), caption: translate(frame.caption) })),
        steps: screen.steps.map(step => title(text(step))) };
    case "rubric":
      return { ...title(screen), lines: screen.lines.map(text) };
    case "summary":
      return { ...screen, idea: translate(screen.idea), fact: translate(screen.fact),
        sources: screen.sources.map(title) };
    case "choice":
      return { ...screen, label: translate(screen.label), question: translate(screen.question),
        code: optional(screen.code), error: optional(screen.error), options: screen.options.map(text) };
    case "order":
      return { ...screen, label: translate(screen.label), question: translate(screen.question),
        lines: screen.lines.map(example) };
    case "write":
      return { ...screen, label: translate(screen.label), question: translate(screen.question),
        start: optional(screen.start) };
    case "fill":
      return { ...screen, label: translate(screen.label), question: translate(screen.question),
        code: example(screen.code), options: screen.options.map(example) };
    case "spot":
      return { ...screen, label: translate(screen.label), question: translate(screen.question),
        code: example(screen.code) };
  }
}

export function localLesson(lesson: LessonView): LessonView {
  if (settings.language !== "en" || !hasEnglish(lesson.id)) return lesson;
  return { ...lesson, title: lessonText(lesson.id, lesson.title),
    screens: lesson.screens.map(screen => localScreen(lesson.id, screen)) };
}
