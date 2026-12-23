// Оформление текста урока.
//
// В файлах уроков текст пишется просто, с тремя правилами:
//   - пустая строка начинает новый абзац;
//   - `так` выделяется код;
//   - **так** выделяется важное слово.
// Функция ниже разбирает такой текст на кусочки, а RichText.svelte их рисует.

/** Кусочек текста с пометками, как его показать. */
export interface Piece {
  text: string;
  /** Показать шрифтом для кода. */
  code: boolean;
  /** Показать жирным. */
  bold: boolean;
}

/** Разбирает текст на абзацы, а каждый абзац — на кусочки. */
export function paragraphs(text: string): Piece[][] {
  return text
    .split(/\n\s*\n/)
    .map((paragraph) => paragraph.trim())
    .filter((paragraph) => paragraph !== "")
    .map(pieces);
}

/**
 * Делит текст на первый абзац и всё остальное.
 * На экране урока первый абзац стоит в окне со словами Rusty, остальное — под ним.
 */
export function splitLead(text: string): { lead: string; rest: string } {
  const parts = text
    .split(/\n\s*\n/)
    .map((paragraph) => paragraph.trim())
    .filter((paragraph) => paragraph !== "");
  return { lead: parts[0] ?? "", rest: parts.slice(1).join("\n\n") };
}

/** Разбирает один абзац на кусочки. */
function pieces(paragraph: string): Piece[] {
  // Перенос строки внутри абзаца — это просто пробел.
  const text = paragraph.replace(/\s*\n\s*/g, " ");

  const result: Piece[] = [];
  let bold = false;
  let plain = "";

  // Складывает накопленный обычный текст в результат.
  function flush() {
    if (plain !== "") {
      result.push({ text: plain, code: false, bold });
      plain = "";
    }
  }

  let i = 0;
  while (i < text.length) {
    if (text.startsWith("**", i)) {
      // Две звёздочки включают и выключают жирный шрифт.
      flush();
      bold = !bold;
      i += 2;
    } else if (text[i] === "`") {
      // Код идёт до следующего такого же значка.
      const end = text.indexOf("`", i + 1);
      if (end === -1) {
        // Закрывающего значка нет: показываем как обычный символ.
        plain += text[i];
        i += 1;
      } else {
        flush();
        result.push({ text: text.slice(i + 1, end), code: true, bold });
        i = end + 1;
      }
    } else {
      plain += text[i];
      i += 1;
    }
  }
  flush();
  return result;
}
