//! Сравнение кода, который написал ученик, с образцом.
//!
//! Сравнивать тексты буква в букву нельзя: один поставит четыре пробела отступа,
//! другой — два, третий напишет всё в одну строку. Для Rust это одна и та же
//! программа. Поэтому оба текста сначала делятся на кусочки — слова, числа, знаки,
//! тексты в кавычках, — а пробелы, переносы строк и комментарии отбрасываются.
//! Потом сравниваются уже цепочки кусочков.
//!
//! Это сравнение с образцом, а не настоящая проверка компилятором: другая
//! правильная программа с образцом не совпадёт. Об этом ученику сказано прямо
//! на экране упражнения.

/// Кусочек кода: слово, число, знак или текст в кавычках.
#[derive(Debug, Clone)]
pub struct Piece {
    pub text: String,
    /// Номер строки, в которой кусочек начинается. Счёт с единицы.
    pub line: usize,
}

/// Два кусочка равны, если у них одинаковый текст. В какой строке они стоят, неважно:
/// программа в одну строку и та же программа в три строки — одна и та же программа.
/// Обычно сравнение пишет сам компилятор (пометка `derive(PartialEq)`), но он
/// сравнил бы и номера строк, поэтому здесь оно написано руками.
impl PartialEq for Piece {
    fn eq(&self, other: &Piece) -> bool {
        self.text == other.text
    }
}

/// Чем код ученика отличается от образца.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Difference {
    /// На одном и том же месте стоят разные кусочки.
    Changed { line: usize, got: String, want: String },
    /// Код ученика закончился раньше образца. `after` — последний кусочек ученика.
    Missing { after: Option<String>, want: String },
    /// В коде ученика есть лишнее: образец уже закончился.
    Extra { line: usize, got: String },
}

/// Знаки из двух и трёх символов, которые в Rust пишутся слитно: `==` — это не два `=`.
/// Длинные стоят раньше коротких, чтобы `..=` не распался на `..` и `=`.
const JOINED: [&str; 16] = [
    "..=", "==", "!=", "<=", ">=", "&&", "||", "->", "=>", "::", "..", "+=", "-=", "*=", "/=", "%=",
];

/// Делит код на кусочки. Пробелы, переносы строк и комментарии пропускает.
pub fn pieces(code: &str) -> Vec<Piece> {
    scan(code, &mut None)
}

/// При проверке комментария используем тот же разбор, что и при сравнении кода.
/// Так две черты в строке или внутри блочного комментария не считаются ответом.
pub fn opening_comment(code: &str) -> Option<String> {
    let mut comment = None;
    scan(code, &mut comment);
    comment
}

fn scan(code: &str, comment: &mut Option<String>) -> Vec<Piece> {
    let chars: Vec<char> = code.chars().collect();
    let mut pieces: Vec<Piece> = Vec::new();
    let mut line = 1;
    let mut i = 0;

    // Собирает символы с места `from` до места `to` обратно в текст.
    let text = |from: usize, to: usize| chars[from..to].iter().collect::<String>();
    // Начинается ли с места `at` текст `word`.
    let starts = |at: usize, word: &str| word.chars().enumerate().all(|(n, c)| chars.get(at + n) == Some(&c));

    while i < chars.len() {
        let c = chars[i];

        if c == '\n' {
            line += 1;
            i += 1;
        } else if c.is_whitespace() {
            i += 1;
        } else if starts(i, "//") {
            let start = i;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            if comment.is_none() && pieces.len() == 5 && pieces[4].text == "{" && pieces[4].line < line
                && chars[..start].iter().rev().take_while(|&&ch| ch != '\n').all(|ch| ch.is_whitespace())
            {
                let note = text(start + 2, i);
                let body = note.trim();
                if !body.is_empty() && !note.starts_with(['/', '!']) {
                    *comment = Some(body.to_string());
                }
            }
        } else if starts(i, "/*") {
            // Комментарий до значка */. Он может занимать несколько строк.
            i += 2;
            while i < chars.len() && !starts(i, "*/") {
                if chars[i] == '\n' {
                    line += 1;
                }
                i += 1;
            }
            i = (i + 2).min(chars.len());
        } else if c == '"' {
            // Текст в кавычках — один кусочек, вместе с кавычками. Внутри него
            // важен каждый пробел: это то, что программа напечатает.
            let (from, first_line) = (i, line);
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                if chars[i] == '\n' {
                    line += 1;
                }
                // Символ после обратной косой черты кавычку не закрывает: "\"".
                if chars[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            i = (i + 1).min(chars.len());
            pieces.push(Piece { text: text(from, i), line: first_line });
        } else if c == '\'' {
            // Одинарная кавычка открывает либо один символ ('a', '\n'), либо
            // «время жизни» ('a без закрывающей кавычки).
            let from = i;
            if chars.get(i + 1) == Some(&'\\') {
                i += 2;
                while i < chars.len() && chars[i] != '\'' {
                    i += 1;
                }
                i = (i + 1).min(chars.len());
            } else if chars.get(i + 2) == Some(&'\'') {
                i += 3;
            } else {
                i += 1;
                while i < chars.len() && is_word(chars[i]) {
                    i += 1;
                }
            }
            pieces.push(Piece { text: text(from, i), line });
        } else if is_word(c) {
            // Слово или число: буквы, цифры и подчёркивания подряд.
            let from = i;
            while i < chars.len() && is_word(chars[i]) {
                i += 1;
            }
            pieces.push(Piece { text: text(from, i), line });
        } else if let Some(sign) = JOINED.iter().find(|sign| starts(i, sign)) {
            pieces.push(Piece { text: sign.to_string(), line });
            i += sign.chars().count();
        } else {
            // Любой другой знак — сам по себе.
            pieces.push(Piece { text: c.to_string(), line });
            i += 1;
        }
    }
    pieces
}

/// Может ли символ быть частью слова или числа.
fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Сколько кусочков с начала у двух программ совпадает.
pub fn common_start(written: &[Piece], sample: &[Piece]) -> usize {
    written.iter().zip(sample).take_while(|(mine, theirs)| mine == theirs).count()
}

/// Первое отличие кода ученика от образца. `None` — отличий нет.
pub fn difference(written: &[Piece], sample: &[Piece]) -> Option<Difference> {
    let same = common_start(written, sample);
    match (written.get(same), sample.get(same)) {
        (None, None) => None,
        (Some(mine), Some(theirs)) => Some(Difference::Changed {
            line: mine.line,
            got: mine.text.clone(),
            want: theirs.text.clone(),
        }),
        (None, Some(theirs)) => Some(Difference::Missing {
            after: written.last().map(|piece| piece.text.clone()),
            want: theirs.text.clone(),
        }),
        (Some(mine), None) => Some(Difference::Extra { line: mine.line, got: mine.text.clone() }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Только тексты кусочков, без номеров строк.
    fn texts(code: &str) -> Vec<String> {
        pieces(code).into_iter().map(|piece| piece.text).collect()
    }

    const HELLO: &str = "fn main() {\n    println!(\"Привет!\");\n}";

    #[test]
    fn splits_code_into_pieces() {
        assert_eq!(
            texts(HELLO),
            vec!["fn", "main", "(", ")", "{", "println", "!", "(", "\"Привет!\"", ")", ";", "}"]
        );
    }

    #[test]
    fn remembers_lines() {
        let lines: Vec<usize> = pieces(HELLO).iter().map(|piece| piece.line).collect();
        assert_eq!(lines, vec![1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 3]);
    }

    #[test]
    fn spaces_and_comments_do_not_matter() {
        let one_line = "fn main(){println!(\"Привет!\");}";
        let wide = "fn  main ( ) {\n\n  // печатаем\n  println ! (\"Привет!\") ; /* всё */\n}\n";
        assert_eq!(texts(one_line), texts(HELLO));
        assert_eq!(texts(wide), texts(HELLO));
        assert_eq!(difference(&pieces(wide), &pieces(HELLO)), None);
        // Кусочки равны, даже когда стоят в разных строках.
        assert_eq!(pieces(one_line), pieces(HELLO));
    }

    #[test]
    fn text_in_quotes_is_compared_exactly() {
        // Внутри кавычек пробел и регистр букв — это уже другая программа.
        assert_ne!(texts("println!(\"Привет !\");"), texts("println!(\"Привет!\");"));
        assert_ne!(texts("println!(\"привет!\");"), texts("println!(\"Привет!\");"));
        // Два слэша внутри кавычек — не комментарий.
        assert_eq!(texts("\"a // b\" ;"), vec!["\"a // b\"", ";"]);
        // Кавычка после обратной косой черты текст не закрывает.
        assert_eq!(texts(r#""a \" b";"#), vec![r#""a \" b""#, ";"]);
    }

    #[test]
    fn joined_signs_stay_together() {
        assert_eq!(texts("a == b"), vec!["a", "==", "b"]);
        assert_ne!(texts("a = = b"), texts("a == b"));
        assert_eq!(texts("fn f() -> i32"), vec!["fn", "f", "(", ")", "->", "i32"]);
        assert_eq!(texts("1..=5"), vec!["1", "..=", "5"]);
    }

    #[test]
    fn single_quotes_open_a_char_or_a_lifetime() {
        assert_eq!(texts("let c = 'a';"), vec!["let", "c", "=", "'a'", ";"]);
        assert_eq!(texts(r"'\n'"), vec![r"'\n'"]);
        assert_eq!(texts("&'a str"), vec!["&", "'a", "str"]);
    }

    #[test]
    fn finds_the_first_difference() {
        let sample = pieces(HELLO);
        // Пропущен восклицательный знак.
        let no_bang = pieces("fn main() {\n    println(\"Привет!\");\n}");
        assert_eq!(
            difference(&no_bang, &sample),
            Some(Difference::Changed { line: 2, got: "(".to_string(), want: "!".to_string() })
        );
        // Код оборвался.
        let short = pieces("fn main() {");
        assert_eq!(
            difference(&short, &sample),
            Some(Difference::Missing { after: Some("{".to_string()), want: "println".to_string() })
        );
        // В конце лишняя скобка.
        let long = pieces("fn main() {\n    println!(\"Привет!\");\n}\n}");
        assert_eq!(difference(&long, &sample), Some(Difference::Extra { line: 4, got: "}".to_string() }));
    }

    #[test]
    fn unfinished_text_does_not_break_anything() {
        // Кавычку открыли и не закрыли, файл закончился.
        assert_eq!(texts("println!(\"Привет"), vec!["println", "!", "(", "\"Привет"]);
        assert_eq!(texts("'"), vec!["'"]);
        assert_eq!(texts("/* не закрыт"), Vec::<String>::new());
        assert_eq!(texts("\"a\\"), vec!["\"a\\"]);
    }
}
