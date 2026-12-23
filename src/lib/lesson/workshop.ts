// Ученик меняет только функцию. Одинаковые вызовы добавляются для ПК и Playground.
export const workshop = {
  id: "workshop-orders",
  title: "Практика · Счёт мастерской",
  code: "fn invoice(count: i32, price: i32) -> i32 {\n    0\n}",
  cases: [[1, 8], [3, 4], [5, 0], [2, 17]].map(([count, price]) => ({
    call: `invoice(${count}, ${price})`,
    label: `${count} × ${price} + 3`,
    expected: count * price + 3,
  })),
};

export function inspectionNumbers(size: number, step: number) {
  return Array.from({ length: size }, (_, i) => i + 1).filter(id => id % step === 0);
}

export const inspection = {
  id: "workshop-inspection",
  title: "Практика · Контроль партии",
  code: "fn inspect(size: i32, step: i32) -> i32 {\n    let mut count = 0;\n    // Добавь цикл и проверку здесь\n    count\n}",
  cases: [[2, 3], [9, 3], [10, 4], [5, 1]].map(([size, step]) => ({
    call: `inspect(${size}, ${step})`,
    englishLabel: `Batch of ${size}, step ${step}`,
    label: `Партия ${size}, шаг ${step}`,
    expected: inspectionNumbers(size, step).length,
  })),
};

export const stamping = {
  id: "workshop-stamp",
  title: "Практика · Штамп на бирке",
  code: 'fn stamp(tag: &mut String) {\n    // Допиши штамп здесь\n}',
  cases: stampCases(["А", "Б-2", "", "Ящик 7"]),
};

export const englishStamping = {
  ...stamping,
  cases: stampCases(["A", "B-2", "", "Box 7"]),
};

function stampCases(tags: string[]) {
  return tags.map(text => ({
    call: `let mut tag = String::from("${text}");\n    stamp(&mut tag);\n    println!("{tag}");`,
    label: text || "Пустая бирка",
    englishLabel: text || "Empty tag",
    expected: text + "-OK",
  }));
}

export function fits(diameter: number, length: number) {
  return diameter === 6 && length === 20;
}

export const assembly = {
  id: "workshop-assembly",
  title: "Практика · Сборка болта",
  code: `struct Bolt {
    diameter: i32,
    length: i32,
}

fn fits(bolt: Bolt) -> bool {
    false
}`,
  cases: [[6, 25], [6, 20], [8, 20], [4, 15]].map(([diameter, length]) => ({
    call: `fits(Bolt { diameter: ${diameter}, length: ${length} })`,
    label: `${diameter} × ${length} мм`,
    englishLabel: `${diameter} × ${length} mm`,
    expected: String(fits(diameter, length)),
  })),
};

export const practices = [workshop, inspection, stamping, assembly];
type Practice = (typeof practices)[number];

export function programFor(code: string, task: Practice = workshop) {
  const calls = task.cases.map(({ call }) => task.id === stamping.id ? `    ${call}` :
    `    let result = ${call};\n    println!("{result}");`
  );
  return code + "\n\nfn main() {\n" + calls.join("\n") + "\n}";
}

export function checkResults(stdout: string, task: Practice = workshop, english = false) {
  const lines = stdout.replace(/\r\n/g, "\n").replace(/\n$/, "").split("\n");
  const rows = task.cases.map((item, index) => {
    const { expected } = item;
    const label = english && "englishLabel" in item ? item.englishLabel : item.label;
    const actual = lines[index];
    return { label, expected, actual, correct: String(expected) === actual };
  });
  const extra = lines.length > rows.length;
  return { rows, extra, passed: !extra && rows.every(row => row.correct) };
}
