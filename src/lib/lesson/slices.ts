// Каждая клетка занимает столько столбцов, сколько байтов нужно символу.
export function layout(value: string) {
  const encoder = new TextEncoder();
  let length = 0;
  const cells = Array.from(value, char => {
    const start = length;
    length += encoder.encode(char).length;
    return { char, start, end: length };
  });
  return { cells, length };
}

export function readSlice(row: ReturnType<typeof layout>, start: number, end: number) {
  if (start > end) return {
    error: "Начало правее конца. Сдвинь одну из границ.",
    englishError: "The start is past the end. Move either boundary.",
  };
  for (const cell of row.cells) {
    for (const edge of [start, end]) {
      if (cell.start < edge && edge < cell.end) {
        return {
          error: `Позиция ${edge} внутри «${cell.char}». Выбери ${cell.start} или ${cell.end}.`,
          englishError: `Position ${edge} is inside “${cell.char}”. Choose ${cell.start} or ${cell.end}.`,
        };
      }
    }
  }
  const text = row.cells.filter(c => c.start >= start && c.end <= end).map(c => c.char).join("");
  return { text };
}
