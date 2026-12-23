import type { ExerciseScreen } from "./api";
import { afterAttempt, readMisses, type Miss } from "./focus";

// В журнал попадает только номер задания и его вопрос. Код ученика не копируется.
const key = "rusty-bolt.review";
function read(): Miss[] {
  try {
    const data = JSON.parse(localStorage.getItem(key) ?? "[]");
    return readMisses(data);
  } catch {
    // Если журнал недоступен, тренироваться всё равно можно.
  }
  return [];
}

export const review = $state({ missed: read(), warning: "" });

export function taskId(lesson: string, index: number, screen: ExerciseScreen) {
  return JSON.stringify([lesson, index, screen.kind, screen.question]);
}

function save(items: Miss[]) {
  review.missed = items;
  try {
    localStorage.setItem(key, JSON.stringify(items));
    review.warning = "";
  } catch {
    review.warning = "Список ошибок сохранится только до закрытия приложения.";
  }
}

export function recordAttempt(id: string, correct: boolean, tries: number) {
  const updated = afterAttempt(review.missed, id, correct, tries);
  if (updated !== review.missed) save(updated);
}

export function clearReview() {
  save([]);
}
