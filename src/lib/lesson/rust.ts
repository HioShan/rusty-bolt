// Раскраска кода на Rust.
//
// Это не настоящий разбор языка, а простая разметка одной строки: где ключевое
// слово, где текст в кавычках, где комментарий. Её хватает, чтобы код в уроке
// читался легче. Что код правильный, проверяет не она, а настоящий компилятор.

/** Вид кусочка кода. От него зависит цвет. */
export type TokenKind = "plain" | "keyword" | "macro" | "function" | "string" | "numeric" | "comment";

/** Кусочек строки кода. */
export interface Token {
  kind: TokenKind;
  text: string;
}

/** Ключевые слова Rust — слова, у которых в языке особый смысл. */
const KEYWORDS = new Set([
  "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
  "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
  "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true",
  "type", "unsafe", "use", "where", "while",
]);

// Шаблоны для поиска. Значок `y` означает «искать ровно с указанного места».
const WORD = /[\p{L}_][\p{L}\p{N}_]*/uy;
const NUMBER = /\d[\d_]*(\.\d[\d_]*)?/y;
const STRING = /"(?:[^"\\]|\\.)*"?/y;
// Один символ в одинарных кавычках: 'a' или '\n'.
const CHAR = /'(?:[^'\\]|\\.)'/y;

/** Пробует шаблон в строке `line` начиная с места `at`. Возвращает найденный текст или `null`. */
function match(pattern: RegExp, line: string, at: number): string | null {
  pattern.lastIndex = at;
  const found = pattern.exec(line);
  return found ? found[0] : null;
}

/** Делит строку кода на раскрашенные кусочки. */
export function tokenize(line: string): Token[] {
  const tokens: Token[] = [];

  // Добавляет кусочек. Соседние кусочки одного вида склеивает.
  function push(kind: TokenKind, text: string) {
    const last = tokens[tokens.length - 1];
    if (last && last.kind === kind) {
      last.text += text;
    } else {
      tokens.push({ kind, text });
    }
  }

  let i = 0;
  while (i < line.length) {
    // Комментарий: от двух косых черт до конца строки.
    if (line.startsWith("//", i)) {
      push("comment", line.slice(i));
      break;
    }

    const text = match(STRING, line, i) ?? match(CHAR, line, i);
    if (text) {
      push("string", text);
      i += text.length;
      continue;
    }

    const number = match(NUMBER, line, i);
    if (number) {
      push("numeric", number);
      i += number.length;
      continue;
    }

    const word = match(WORD, line, i);
    if (word) {
      const after = i + word.length;
      if (line[after] === "!" && line[after + 1] !== "=") {
        // Слово с восклицательным знаком — макрос: println!
        push("macro", word + "!");
        i = after + 1;
      } else {
        if (KEYWORDS.has(word)) push("keyword", word);
        else if (line[after] === "(") push("function", word);
        else push("plain", word);
        i = after;
      }
      continue;
    }

    // Всё остальное: пробелы, скобки, знаки.
    push("plain", line[i]);
    i += 1;
  }

  return tokens;
}
