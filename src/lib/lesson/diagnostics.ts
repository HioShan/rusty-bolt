// Показываем первое сообщение rustc. Указатель берём только из его блока,
// чтобы не приписать первой ошибке место второй или соседнего предупреждения.
export function firstDiagnostic(stderr: string) {
  const block = stderr.replaceAll("\r\n", "\n").split(/^(?=(?:error(?:\[E\d{4}\])?|warning): )/m)
    .find(text => /^error(?:\[E\d{4}\])?: /.test(text));
  if (!block) return null;
  const header = /^error(?:\[(E\d{4})\])?: (.+)/.exec(block);
  const position = /^\s*--> .+:(\d+):(\d+)\s*$/m.exec(block);
  if (!header || !position) return null;
  const line = Number(position[1]);
  const source = block.split("\n").find(row => row.trimStart().startsWith(line + " |"));
  return { id: header[1] ?? "", line, column: Number(position[2]), source: source?.split(/\| (.*)/)[1]?.trim() ?? "" };
}

// Короткие подсказки к сообщениям из курса. Полный текст остаётся под разбором.
const tips: Record<string, [string, string]> = {
  E0308: [
    "Типы не совпали. Найди expected и found. Первый тип нужен в этом месте, второй получился у выражения.",
    "The types differ. Compare expected with found. The first is the type needed here, the second is the type your expression produced.",
  ],
  E0384: [
    "Ты присваиваешь новое значение неизменяемой переменной. Найди её объявление. Если значение должно меняться, проверь, есть ли mut после let.",
    "You’re assigning to an immutable variable again. Find its declaration. If it should change, check for mut after let.",
  ],
  E0382: [
    "Значение уже перемещено. Найди, кому оно досталось. Если нужно только чтение, проверь, можно ли передать ссылку.",
    "This value has already moved. Find its new owner. If you only need to read it, see whether you can pass a reference.",
  ],
  E0425: [
    "Компилятор не нашёл это имя здесь. Сверь написание и регистр. Если это переменная, проверь, где она объявлена и доступна ли она в этом месте.",
    "Rust can’t find this name here. Check spelling and capitalization. For a variable, check where it was declared and whether it’s in scope here.",
  ],
  E0499: [
    "Две изменяемые ссылки пересекаются. Посмотри, где заканчивается работа с первой. Можно ли создать вторую после этого места?",
    "Two mutable borrows overlap. Find the last use of the first one. Could the second borrow start after that?",
  ],
  E0502: [
    "Чтение и изменение пересеклись. Найди последнее использование первой ссылки и проверь, можно ли закончить работу с ней до следующего заимствования.",
    "A shared and a mutable borrow overlap. Find the last use of the first reference. Could you finish using it before the next borrow?",
  ],
  E0609: [
    "У этого типа нет такого поля. Сверь имя после точки со списком полей и проверь тип значения перед точкой.",
    "This type has no field by that name. Compare the name after the dot with the fields and check the type of the value before the dot.",
  ],
  E0765: [
    "Строка не закрыта. Начни с отмеченной кавычки и найди парную ей. Проверь, не стоит ли перед закрывающей кавычкой обратная косая черта.",
    "The string is unfinished. Start at the marked quote and find its partner. Check for a backslash just before the closing quote.",
  ],
};

export function diagnosticTip(id: string, english: boolean) {
  const pair = tips[id];
  return pair?.[english ? 1 : 0] ?? (english
    ? "Look at the underlined code and the line just above it. Fix the first error, then check again."
    : "Посмотри на подчёркнутый участок и строку перед ним. Исправь первую ошибку и повтори проверку.");
}
