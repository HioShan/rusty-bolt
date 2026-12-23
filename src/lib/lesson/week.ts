// Считаем календарные дни по местной дате. В неделю со сменой времени
// между двумя полуночами может пройти 23 или 25 часов.
export function recentLessons(lessons: Record<string, { last_day: string }>, today: string) {
  const end = new Date(today + "T00:00:00Z");
  end.setUTCDate(end.getUTCDate() - 6);
  const start = end.toISOString().slice(0, 10);
  return Object.keys(lessons)
    .filter(id => lessons[id].last_day >= start && lessons[id].last_day <= today)
    .sort((a, b) => lessons[b].last_day.localeCompare(lessons[a].last_day) || b.localeCompare(a));
}

// У терминала нет отдельной программы в справочнике. Тренируем вывод
// на уже знакомом примере из предыдущего урока.
const projects: Record<string, string> = {
  "s0-03-terminal": "s0-02-compiler-errors",
  "s1-07-return": "workshop-orders",
  "s1-12-for": "workshop-inspection",
  "s1-17-mutable": "workshop-stamp",
  "s1-21-fields": "workshop-assembly",
};

export function weeklySample(id: string) {
  return projects[id] ?? id;
}

// Последнее задание с кодом обычно объединяет все шаги урока.
export function weeklyTasks<T extends { lesson: string; screen: { kind: string } }>(ids: string[], tasks: T[]) {
  return ids.flatMap(id => {
    const pool = tasks.filter(task => task.lesson === id);
    const task = pool.reverse().find(t => t.screen.kind === "write") ??
      pool.find(t => t.screen.kind === "spot") ?? pool[0];
    return task ? [task] : [];
  });
}
