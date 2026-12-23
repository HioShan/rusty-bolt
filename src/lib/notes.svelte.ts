// Замечания к урокам: «тут ошибка» или «тут непонятно».
//
// У приложения нет сервера, поэтому замечание никуда не отправляется само.
// Оно сохраняется на этом устройстве (localStorage, как и настройки). В
// настройках все замечания можно скопировать одним текстом — и передать тому,
// кто правит уроки, — или открыть с ними заявку на GitHub.
import { tr } from "$lib/language";
import { today } from "$lib/progress.svelte";

/** О чём замечание. */
export type NoteKind = "mistake" | "unclear" | "exercise" | "other";

/** Виды замечаний с названиями для экрана. */
export const NOTE_KINDS: { id: NoteKind; name: string; english: string }[] = [
  { id: "mistake", name: "Тут ошибка", english: "Mistake" },
  { id: "unclear", name: "Непонятно", english: "Unclear explanation" },
  { id: "exercise", name: "Упражнение проверено неверно", english: "Answer graded incorrectly" },
  { id: "other", name: "Другое", english: "Other" },
];

/** Одно замечание: к какому месту урока оно относится и что в нём написано. */
export interface Note {
  /** Имя урока, например «s0-02-compiler-errors». По нему находят файл урока. */
  lesson: string;
  /** Название урока. */
  title: string;
  /** Номер экрана, счёт с единицы. */
  screen: number;
  /** Сколько в уроке экранов. */
  screens: number;
  /** Заголовок экрана или вопрос упражнения: по нему место видно без подсчёта. */
  heading: string;
  kind: NoteKind;
  /** Слова ученика. Могут быть пустыми. */
  text: string;
  /** День, когда замечание записано, в виде «2026-12-08». */
  day: string;
}

/** Под этим именем замечания лежат в памяти приложения. */
const KEY = "rusty-bolt.notes";

/** Куда отправляются заявки: страница проекта на GitHub. */
const REPOSITORY = "https://github.com/HioShan/rusty-bolt";

/** Читает сохранённые замечания. Если их нет или запись испорчена — пустой список. */
function load(): Note[] {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    if (!Array.isArray(saved)) return [];
    // Берём только записи, в которых есть главное: урок и номер экрана.
    return saved.filter((item) => typeof item?.lesson === "string" && typeof item?.screen === "number");
  } catch {
    return [];
  }
}

export const notes = $state({ list: load() });

function save() {
  try {
    localStorage.setItem(KEY, JSON.stringify(notes.list));
  } catch {
    // Память приложения недоступна: замечания проживут до закрытия приложения.
  }
}

/** Записывает новое замечание. День ставится сам. */
export function addNote(note: Omit<Note, "day">) {
  notes.list.push({ ...note, day: today() });
  save();
}

/** Удаляет замечание с номером `index` (счёт с нуля). */
export function removeNote(index: number) {
  notes.list.splice(index, 1);
  save();
}

/** Удаляет все замечания. */
export function clearNotes() {
  notes.list = [];
  save();
}

/** Название вида замечания. */
export function kindName(kind: NoteKind): string {
  const entry = NOTE_KINDS.find((item) => item.id === kind);
  return tr(entry?.name ?? "Другое", entry?.english ?? "Other");
}

/**
 * Все замечания одним текстом. Его можно вставить в письмо, в чат или в заявку.
 * В каждом замечании есть имя урока и номер экрана: по ним место находится точно.
 */
export function notesText(version: string): string {
  const head = `${tr("Замечания к урокам Rusty Bolt", "Rusty Bolt lesson feedback")}${version ? ` ${version}` : ""}`;
  const items = notes.list.map((note, index) => {
    const lines = [
      tr(`${index + 1}. Урок «${note.title}» (${note.lesson}), экран ${note.screen} из ${note.screens}`,
         `${index + 1}. ${note.title} (${note.lesson}), screen ${note.screen} of ${note.screens}`),
      `   ${tr("Экран", "Screen")}: ${note.heading}`,
      `   ${tr("Вид", "Category")}: ${kindName(note.kind)}`,
    ];
    if (note.text.trim() !== "") lines.push(`   ${tr("Замечание", "Comment")}: ${note.text.trim()}`);
    lines.push(`   ${tr("Записано", "Saved")}: ${note.day}`);
    return lines.join("\n");
  });
  return [head, ...items].join("\n\n");
}

/**
 * Адрес страницы «новая заявка» на GitHub с уже вписанными замечаниями.
 * Страницу открывает браузер системы; само приложение в сеть не выходит.
 */
export function issueUrl(version: string): string {
  // Адрес не может быть сколь угодно длинным, поэтому очень длинный текст обрезаем.
  // Полный текст всегда можно скопировать кнопкой и вставить в заявку самому.
  const LIMIT = 5000;
  let body = notesText(version);
  if (body.length > LIMIT) body = `${body.slice(0, LIMIT)}\n\n${tr("(Текст обрезан. Полный — по кнопке «Скопировать» в приложении.)", "(Shortened. Use Copy in the app for the full text.)")}`;
  const title = notes.list.length === 1
    ? tr(`Замечание к уроку «${notes.list[0].title}»`, `Feedback on ${notes.list[0].title}`)
    : tr("Замечания к урокам", "Lesson feedback");
  return `${REPOSITORY}/issues/new?title=${encodeURIComponent(title)}&body=${encodeURIComponent(body)}`;
}
