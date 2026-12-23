// Одна запись на нерешённый вопрос. Число означает, в скольких заходах
// первая попытка была неудачной. Повторные нажатия «Проверить» его не меняют.
export type Miss = { id: string; rounds: number };

export function readMisses(data: unknown): Miss[] {
  if (!Array.isArray(data)) return [];
  const items = new Map<string, Miss>();
  for (const entry of data) {
    // В 1.1.0 в этом же списке лежали строки без счётчика.
    const item = typeof entry === "string" ? { id: entry, rounds: 1 } : entry;
    if (typeof item?.id === "string" && Number.isSafeInteger(item.rounds) && item.rounds > 0) {
      items.set(item.id, { id: item.id, rounds: item.rounds });
    }
  }
  return [...items.values()];
}

export function afterAttempt(items: Miss[], id: string, correct: boolean, tries: number) {
  if (tries !== 1) return items;
  const previous = items.find(item => item.id === id);
  if (!previous && correct) return items;
  const rest = items.filter(item => item.id !== id);
  if (!correct) rest.push({ id, rounds: (previous?.rounds ?? 0) + 1 });
  return rest;
}

type Task = { id: string; lesson: string; screen: { kind: string } };

// Сначала разбираем чаще повторяющиеся ошибки. При равном числе
// неудачных заходов выше окажется тема с большим числом разных заданий.
export function focusTopics<T extends Task>(tasks: T[], missed: Miss[]) {
  const available = new Map(tasks.map(task => [task.id, task]));
  const topics = new Map<string, { lesson: string; rounds: number; pending: T[] }>();
  for (const item of [...missed].sort((a, b) => b.rounds - a.rounds)) {
    const task = available.get(item.id);
    if (!task) continue;
    const topic = topics.get(task.lesson) ?? { lesson: task.lesson, rounds: 0, pending: [] as T[] };
    topic.rounds += item.rounds;
    topic.pending.push(task);
    topics.set(task.lesson, topic);
  }
  return [...topics.values()].sort((a, b) => b.rounds - a.rounds || b.pending.length - a.pending.length);
}

export function focusRound<T extends Task>(pending: T[], tasks: T[], completed: boolean) {
  const round = pending.slice(0, 3);
  // Пока урок не завершён, не показываем незнакомые задания из его конца.
  if (!completed || !round.length) return round;
  const others = tasks.filter(task => task.lesson === round[0].lesson && !pending.some(item => item.id === task.id));
  while (round.length < 3 && others.length > 0) {
    const different = others.findIndex(task => !round.some(item => item.screen.kind === task.screen.kind));
    round.push(others.splice(Math.max(0, different), 1)[0]);
  }
  return round;
}
