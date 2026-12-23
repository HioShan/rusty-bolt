import type { ExerciseScreen } from "./api";

// В журнал попадает только номер задания и его вопрос. Код ученика не копируется.
const key = "rusty-bolt.review";
function read(): string[] {
  try {
    const data = JSON.parse(localStorage.getItem(key) ?? "[]");
    if (Array.isArray(data)) return data.filter((entry) => typeof entry === "string");
  } catch {
    // Если журнал недоступен, тренироваться всё равно можно.
  }
  return [];
}

export const review = $state({ missed: read(), warning: "" });

export function taskId(lesson: string, index: number, screen: ExerciseScreen) {
  return JSON.stringify([lesson, index, screen.kind, screen.question]);
}

function save(items: string[]) {
  review.missed = items;
  try {
    localStorage.setItem(key, JSON.stringify(items));
    review.warning = "";
  } catch {
    review.warning = "Список ошибок сохранится только до закрытия приложения.";
  }
}

export function recordAttempt(id: string, correct: boolean, tries: number) {
  if (!correct && !review.missed.includes(id)) save([...review.missed, id]);
  // Исправление сразу после подсказки ещё не означает, что тема запомнилась.
  if (correct && tries === 1 && review.missed.includes(id)) save(review.missed.filter((item) => item !== id));
}

export function clearReview() {
  save([]);
}
