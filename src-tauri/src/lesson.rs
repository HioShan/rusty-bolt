//! Урок: как он записан в файле, что из него получает интерфейс и как проверяются ответы.
//!
//! Уроки записаны в формате TOML. Структуры ниже задают поля файла.
//! Библиотека serde превращает текст файла в структуры, описанные ниже, и сообщает
//! об ошибке, если в файле чего-то не хватает или есть лишнее.
//!
//! В этом файле три части:
//! 1. «Как урок записан в файле» — структуры с пометкой `Deserialize`.
//! 2. «Что видит интерфейс» — структуры с пометкой `Serialize`. В них нет верных
//!    ответов: интерфейс только показывает экраны, а проверяет ответы Rust.
//! 3. Проверка урока на ошибки и проверка ответов ученика.

use std::hash::{DefaultHasher, Hash, Hasher};

use serde::{Deserialize, Serialize};

use crate::compare::{self, Difference};

/// Этим значком в коде упражнения «Заполни пропуск» отмечено пропущенное слово.
pub const GAP: &str = "___";

// ---------------------------------------------------------------------------
// 1. Как урок записан в файле
// ---------------------------------------------------------------------------

/// Настроение маскота на экране.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Mood {
    #[default]
    Idle,
    Happy,
    Sad,
    Surprised,
    Thinking,
    Sleeping,
}

/// Сверено ли содержание урока с источниками.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Ещё не проверен.
    #[default]
    Draft,
    /// Проверен.
    Checked,
}

/// Источник, на который опирается урок: название и ссылка.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub title: String,
    pub url: String,
}

/// Урок целиком.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    /// Короткое имя урока латиницей. По нему урок находят.
    pub id: String,
    pub season: u32,
    pub number: u32,
    pub title: String,
    /// Главная мысль урока одной фразой.
    pub idea: String,
    #[serde(default)]
    pub status: Status,
    /// Это мини-проект сезона: урок, где ученик по шагам пишет целую программу.
    /// По умолчанию — нет.
    #[serde(default)]
    pub project: bool,
    #[serde(rename = "source", default)]
    pub sources: Vec<Source>,
    #[serde(rename = "screen")]
    pub screens: Vec<Screen>,
}

/// Один экран урока. Какой это экран, говорит поле `kind` в файле.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Screen {
    /// Крючок: с чего начинается урок.
    Hook(Page),
    /// Шаг объяснения.
    Explain(Page),
    /// Рубрика с диалогом.
    Rubric(Rubric),
    /// Упражнение: выбрать один вариант.
    Choice(Choice),
    /// Упражнение: расставить строки кода по порядку.
    Order(Order),
    /// Упражнение: вставить пропущенное слово.
    Fill(Fill),
    /// Упражнение: написать программу самому.
    Write(Write),
    /// Упражнение: найти строку с ошибкой.
    Spot(Spot),
    /// Итог урока.
    Summary(Summary),
}

/// Экран с текстом и, если нужно, с примером кода.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub title: String,
    pub text: String,
    /// Пример кода. Это всегда целая программа: её проверяет компилятор.
    #[serde(default)]
    pub code: Option<String>,
    /// Что программа печатает на экране.
    #[serde(default)]
    pub output: Option<String>,
    /// Настоящий текст ошибки компилятора. Поле есть только у примера, который
    /// намеренно не компилируется: так урок показывает, как выглядит ошибка.
    #[serde(default)]
    pub error: Option<String>,
    /// Номера строк кода, которые надо подсветить. Счёт с единицы.
    #[serde(default)]
    pub highlight: Vec<usize>,
    /// Номера строк в ответе компилятора (error), которые надо подсветить. Счёт с единицы.
    /// Так урок разбирает сообщение об ошибке по частям.
    #[serde(default)]
    pub error_highlight: Vec<usize>,
    /// Что видно в окне терминала: команды и ответы на них. Это не код на Rust,
    /// компилятор его не проверяет. Текст копируется из настоящего терминала.
    #[serde(default)]
    pub terminal: Option<String>,
    /// Текст под примером кода.
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub mood: Mood,
    /// Схема из нескольких шагов со стрелками между ними.
    #[serde(rename = "step", default)]
    pub steps: Vec<Step>,
    /// Состояние учебной схемы после каждой отмеченной строки.
    #[serde(rename = "frame", default)]
    pub frames: Vec<MemoryFrame>,
    pub slice_demo: Option<String>,
}

/// Один кадр описывает одну строку String и действующие заимствования.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryFrame {
    pub line: usize,
    pub source: String,
    pub caption: String,
    pub owner: Option<String>,
    pub value: Option<String>,
    pub moved: Option<String>,
    #[serde(default)]
    pub readers: Vec<String>,
    pub writer: Option<String>,
}

impl MemoryFrame {
    fn valid(&self, code: &str) -> bool {
        let line = self.line.checked_sub(1).and_then(|i| code.lines().nth(i));
        let has_owner = self.owner.is_some();
        let borrowing = !self.readers.is_empty() || self.writer.is_some();
        line.map(str::trim) == Some(self.source.as_str())
            && !self.source.is_empty() && !self.caption.trim().is_empty()
            && has_owner == self.value.is_some()
            && (!borrowing || has_owner)
            && (self.readers.is_empty() || self.writer.is_none())
            && self.owner.iter().chain(&self.moved).chain(&self.readers).chain(&self.writer)
                .all(|name| !name.trim().is_empty())
    }
}

/// Один шаг схемы.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub title: String,
    pub text: String,
}

/// Какая это рубрика.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RubricKind {
    /// Вопросы новичка.
    Questions,
    /// Спор понятий.
    Debate,
    /// Переводим компилятор.
    Compiler,
}

/// Кто говорит реплику в диалоге.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Speaker {
    Rusty,
    Novice,
}

/// Одна реплика диалога.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Say {
    pub who: Speaker,
    pub text: String,
}

/// Рубрика: заголовок и диалог.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rubric {
    pub rubric: RubricKind,
    pub title: String,
    #[serde(rename = "say")]
    pub lines: Vec<Say>,
}

/// Упражнение «выбери вариант». На нём построены «Выбор ответа»,
/// «Что выведет программа», «Побудь компилятором» и «Переведи компилятор».
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    /// Название вида упражнения. Если не указано, будет «Выбор ответа».
    #[serde(default)]
    pub label: Option<String>,
    pub question: String,
    #[serde(default)]
    pub code: Option<String>,
    /// Что печатает программа из `code`. Верный вариант должен совпадать с этим текстом.
    #[serde(default)]
    pub output: Option<String>,
    /// Компилируется ли код. По умолчанию — да.
    #[serde(default = "yes")]
    pub compiles: bool,
    /// Настоящий текст ошибки компилятора, если код не компилируется.
    #[serde(default)]
    pub error: Option<String>,
    /// Показать ответ компилятора сразу, до ответа ученика. Так устроено упражнение
    /// «Переведи компилятор»: ученик читает сообщение и объясняет, что оно значит.
    /// По умолчанию — нет: в «Побудь компилятором» сообщение было бы подсказкой.
    #[serde(default)]
    pub show_error: bool,
    /// Объяснение, которое ученик видит после верного ответа.
    pub explain: String,
    #[serde(rename = "option")]
    pub options: Vec<ChoiceOption>,
}

/// Один вариант ответа.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChoiceOption {
    pub text: String,
    #[serde(default)]
    pub correct: bool,
    /// Почему этот вариант неверный. Показывается, если ученик выбрал его.
    #[serde(default)]
    pub why: Option<String>,
}

/// Упражнение «Собери код»: строки записаны в верном порядке, приложение их перемешивает.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Order {
    #[serde(default)]
    pub label: Option<String>,
    pub question: String,
    pub lines: Vec<String>,
    /// Строки — это команды терминала, а не код на Rust: компилятор их не проверяет.
    /// Нужно в уроках про терминал. По умолчанию — нет.
    #[serde(default)]
    pub commands: bool,
    #[serde(default)]
    pub output: Option<String>,
    /// Подсказка после неверного ответа.
    #[serde(default)]
    pub hint: Option<String>,
    pub explain: String,
}

/// Упражнение «Заполни пропуск»: в коде есть значок `___`, вместо него надо выбрать слово.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fill {
    #[serde(default)]
    pub label: Option<String>,
    pub question: String,
    pub code: String,
    /// В поле `code` — команда терминала, а не код на Rust: компилятор её не проверяет.
    /// Нужно в уроках про терминал. По умолчанию — нет.
    #[serde(default)]
    pub commands: bool,
    pub options: Vec<String>,
    pub answer: String,
    #[serde(default)]
    pub output: Option<String>,
    #[serde(default)]
    pub hint: Option<String>,
    pub explain: String,
}

/// Упражнение «Напиши код»: ученик набирает программу сам.
///
/// Ответ сравнивается с образцом по кусочкам: пробелы, переносы строк и комментарии
/// значения не имеют (как именно — в файле compare.rs). Упражнение можно пропустить:
/// тогда ученик сразу видит образец.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Write {
    /// Требуется отдельная строка с // перед первой командой внутри main.
    /// Пустая строка разрешает ученику выбрать текст самостоятельно.
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
    pub question: String,
    /// Заготовка: код, который уже стоит в поле, когда ученик открывает упражнение.
    /// Нужна в мини-проекте: программа растёт по шагам, и каждый шаг начинается
    /// с того, чем закончился предыдущий. Заготовка обязана компилироваться.
    #[serde(default)]
    pub start: Option<String>,
    /// Образец: программа, которую должен написать ученик.
    pub answer: String,
    /// Другие программы, которые тоже считаются верным ответом.
    #[serde(rename = "accept", default)]
    pub accepts: Vec<Accept>,
    /// Что печатает образец. То же самое обязаны печатать и остальные верные программы.
    #[serde(default)]
    pub output: Option<String>,
    /// Подсказка, которая добавляется к сообщению о первом отличии от образца.
    #[serde(default)]
    pub hint: Option<String>,
    pub explain: String,
}

// Отладочное представление участвует в отпечатке урока. Для упражнений
// без нового поля оставляем прежнюю строку, чтобы не потерять черновики.
impl std::fmt::Debug for Write {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut fields = f.debug_struct("Write");
        if let Some(comment) = &self.comment {
            fields.field("comment", comment);
        }
        fields.field("label", &self.label)
            .field("question", &self.question)
            .field("start", &self.start)
            .field("answer", &self.answer)
            .field("accepts", &self.accepts)
            .field("output", &self.output)
            .field("hint", &self.hint)
            .field("explain", &self.explain)
            .finish()
    }
}

/// Ещё одна программа, которая считается верным ответом в упражнении «Напиши код».
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Accept {
    pub code: String,
    /// Что сказать ученику вместо обычного объяснения: чем его программа отличается от образца.
    #[serde(default)]
    pub note: Option<String>,
}

/// Упражнение «Найди ошибку»: в программе одна ошибка, ученик отмечает строку,
/// на которую укажет компилятор.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spot {
    #[serde(default)]
    pub label: Option<String>,
    pub question: String,
    /// Программа с ошибкой. Она не компилируется.
    pub code: String,
    /// Номер строки с ошибкой, счёт с единицы.
    pub line: usize,
    /// Настоящий ответ компилятора. Он должен указывать на ту же строку:
    /// это проверяется при чтении урока.
    pub error: String,
    /// Объяснение, которое ученик видит после верного ответа.
    pub explain: String,
    /// Подсказка после неверного ответа.
    #[serde(default)]
    pub hint: Option<String>,
}

/// Итог урока. Главную мысль и источники он берёт из шапки урока.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Summary {
    /// Факт или шутка по теме.
    pub fact: String,
}

/// Значение по умолчанию для поля `compiles`.
fn yes() -> bool {
    true
}

// ---------------------------------------------------------------------------
// 2. Что видит интерфейс
// ---------------------------------------------------------------------------

/// Карточка урока для списка на главном экране.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LessonCard {
    pub id: String,
    pub season: u32,
    pub number: u32,
    pub title: String,
    pub idea: String,
    /// Сколько в уроке упражнений.
    pub exercises: usize,
    /// Сколько из них — «Напиши код».
    pub writing: usize,
    /// Это мини-проект сезона.
    pub project: bool,
}

/// Урок в том виде, в каком его получает интерфейс.
#[derive(Debug, Clone, Serialize)]
pub struct LessonView {
    pub id: String,
    pub season: u32,
    pub number: u32,
    pub title: String,
    /// Прошёл ли урок вторую проверку.
    pub checked: bool,
    pub screens: Vec<ScreenView>,
}

/// Крючок это или шаг объяснения.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PageRole {
    Hook,
    Explain,
}

/// Вариант ответа без пометки, верный ли он.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OptionView {
    /// Номер варианта в файле урока. Его интерфейс присылает на проверку.
    pub id: usize,
    pub text: String,
}

/// Экран урока для интерфейса.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ScreenView {
    Page {
        role: PageRole,
        title: String,
        text: String,
        code: Option<String>,
        output: Option<String>,
        /// Что ответил компилятор, если пример намеренно не компилируется.
        error: Option<String>,
        highlight: Vec<usize>,
        /// Какие строки ответа компилятора подсветить.
        error_highlight: Vec<usize>,
        /// Что видно в окне терминала: команды и ответы на них.
        terminal: Option<String>,
        note: Option<String>,
        mood: Mood,
        steps: Vec<Step>,
        frames: Vec<MemoryFrame>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        execution: Vec<crate::execution::Frame>,
        slice_demo: Option<String>,
    },
    Rubric {
        rubric: RubricKind,
        title: String,
        lines: Vec<Say>,
    },
    Choice {
        label: String,
        question: String,
        code: Option<String>,
        /// Варианты — это то, что программа печатает на экране.
        /// Интерфейс показывает такие варианты тем же шрифтом, что и код.
        printed: bool,
        /// Ответ компилятора, который видно ещё до ответа ученика («Переведи компилятор»).
        /// В остальных упражнениях его здесь нет: он приходит только после верного ответа.
        error: Option<String>,
        options: Vec<OptionView>,
    },
    Order {
        label: String,
        question: String,
        /// Строки кода, уже перемешанные.
        lines: Vec<String>,
    },
    Fill {
        label: String,
        question: String,
        code: String,
        options: Vec<String>,
    },
    /// Образца здесь нет: он приходит только с результатом проверки.
    Write {
        label: String,
        question: String,
        /// Заготовка: с этого кода ученик начинает.
        start: Option<String>,
    },
    /// Какая строка с ошибкой, здесь не сказано: это знает только проверка.
    Spot {
        label: String,
        question: String,
        code: String,
    },
    Summary {
        idea: String,
        fact: String,
        sources: Vec<Source>,
    },
}

/// Ответ ученика, который интерфейс присылает на проверку.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Answer {
    /// Номер выбранного варианта.
    Choice { option: usize },
    /// Строки кода в том порядке, в каком их расставил ученик.
    Order { lines: Vec<String> },
    /// Слово, которое ученик вставил в пропуск.
    Fill { word: String },
    /// Программа, которую ученик написал сам.
    Write { code: String },
    /// Номер строки, которую ученик отметил как ошибочную. Счёт с единицы.
    Spot { line: usize },
    /// Ученик решил не писать программу и просит показать образец.
    Skip,
}

/// Результат проверки ответа.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Verdict {
    /// Первое несовпадение в собранной программе. Правильную строку не выдаём.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub misplaced: Option<usize>,
    pub correct: bool,
    /// Объяснение после верного ответа или подсказка после неверного.
    pub message: String,
    /// Для перевода подсказки при смене языка сохраняем отличие отдельно от текста.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub difference: Option<compare::Difference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// Настоящий текст ошибки компилятора. Показывается после верного ответа
    /// в упражнении «Побудь компилятором».
    pub error: Option<String>,
    /// Что печатает программа из упражнения. Показывается после верного ответа.
    pub output: Option<String>,
    /// Образец из упражнения «Напиши код». Приходит, только если упражнение пропущено.
    pub sample: Option<String>,
    /// Упражнение пропущено: ответа не было, ученик попросил показать образец.
    pub skipped: bool,
}

/// Пример кода из урока, который можно проверить настоящим компилятором.
#[derive(Debug, Clone, PartialEq)]
pub struct Example {
    /// Номер экрана в уроке, счёт с единицы.
    pub screen: usize,
    pub code: String,
    /// Должен ли код компилироваться.
    pub compiles: bool,
    /// Что программа должна напечатать.
    pub output: Option<String>,
    /// Какой текст должен быть в сообщении компилятора, если код не компилируется.
    pub error: Option<String>,
}

// ---------------------------------------------------------------------------
// 3. Проверка урока и проверка ответов
// ---------------------------------------------------------------------------

impl Lesson {
    /// Читает урок из текста файла и сразу проверяет, что в нём нет ошибок.
    pub fn parse(text: &str) -> Result<Lesson, String> {
        let mut lesson: Lesson = toml::from_str(text).map_err(|error| error.to_string())?;
        lesson.tidy();
        lesson.validate()?;
        Ok(lesson)
    }

    /// Подставляем только готовые фрагменты из урока. Код ученика не меняем.
    /// Объяснения переводит интерфейс, в том числе у сохранённых ответов.
    pub fn parse_english(mut source: toml::Value, json: &str) -> Result<Self, String> {
        type Words = std::collections::BTreeMap<String, String>;
        fn apply(node: &mut toml::Value, key: &str, words: &Words) {
            match node {
                toml::Value::Table(fields) => {
                    for (name, value) in fields.iter_mut() {
                        apply(value, name, words);
                    }
                }
                toml::Value::Array(items) => {
                    for item in items {
                        apply(item, key, words);
                    }
                }
                toml::Value::String(text) if matches!(key, "code" | "answer" | "output"
                    | "error" | "start" | "comment" | "lines" | "source" | "value"
                    | "options" | "terminal" | "text" | "slice_demo") => {
                    if let Some(local) = words.get(text.trim()) {
                        let indent = &text[..text.len() - text.trim_start().len()];
                        *text = format!("{indent}{local}");
                    }
                }
                _ => {}
            }
        }
        let words: Words = serde_json::from_str(json).map_err(|e| e.to_string())?;
        apply(&mut source, "", &words);
        let mut lesson: Lesson = source.try_into().map_err(|e: toml::de::Error| e.to_string())?;
        lesson.tidy();
        lesson.validate()?;
        Ok(lesson)
    }

    /// Убирает лишние пустые строки по краям текстов и кода.
    fn tidy(&mut self) {
        fn trim(text: &mut String) {
            *text = text.trim().to_string();
        }
        // У кода отступ в начале первой строки важен, поэтому слева убираем только пустые строки.
        fn trim_code(code: &mut String) {
            *code = code.trim_end().trim_start_matches('\n').to_string();
        }
        fn trim_code_if_any(code: &mut Option<String>) {
            if let Some(code) = code {
                trim_code(code);
            }
        }

        trim(&mut self.title);
        trim(&mut self.idea);
        for screen in &mut self.screens {
            match screen {
                Screen::Hook(page) | Screen::Explain(page) => {
                    trim(&mut page.title);
                    trim(&mut page.text);
                    trim_code_if_any(&mut page.code);
                    trim_code_if_any(&mut page.output);
                    trim_code_if_any(&mut page.error);
                    trim_code_if_any(&mut page.terminal);
                    if let Some(note) = &mut page.note {
                        trim(note);
                    }
                }
                Screen::Rubric(rubric) => {
                    for line in &mut rubric.lines {
                        trim(&mut line.text);
                    }
                }
                Screen::Choice(choice) => {
                    trim(&mut choice.question);
                    trim(&mut choice.explain);
                    trim_code_if_any(&mut choice.code);
                    trim_code_if_any(&mut choice.output);
                    trim_code_if_any(&mut choice.error);
                }
                Screen::Order(order) => {
                    trim(&mut order.question);
                    trim(&mut order.explain);
                    trim_code_if_any(&mut order.output);
                }
                Screen::Fill(fill) => {
                    trim(&mut fill.question);
                    trim(&mut fill.explain);
                    trim_code(&mut fill.code);
                    trim_code_if_any(&mut fill.output);
                }
                Screen::Write(write) => {
                    trim(&mut write.question);
                    trim(&mut write.explain);
                    trim_code(&mut write.answer);
                    trim_code_if_any(&mut write.start);
                    trim_code_if_any(&mut write.output);
                    for accept in &mut write.accepts {
                        trim_code(&mut accept.code);
                    }
                }
                Screen::Spot(spot) => {
                    trim(&mut spot.question);
                    trim(&mut spot.explain);
                    trim_code(&mut spot.code);
                    trim_code(&mut spot.error);
                }
                Screen::Summary(summary) => trim(&mut summary.fact),
            }
        }
    }

    /// Проверяет, что урок составлен правильно. Возвращает описание первой найденной ошибки.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() || !self.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(format!(
                "id «{}»: допустимы только латинские буквы, цифры и дефис",
                self.id
            ));
        }
        if self.title.is_empty() || self.idea.is_empty() {
            return Err("у урока должны быть название (title) и главная мысль (idea)".to_string());
        }
        if self.sources.is_empty() {
            return Err("у урока должен быть хотя бы один источник (source)".to_string());
        }
        if !matches!(self.screens.last(), Some(Screen::Summary(_))) {
            return Err("последним экраном урока должен быть итог (kind = \"summary\")".to_string());
        }
        if let Some(problem) = markup_problem(&self.idea) {
            return Err(format!("главная мысль (idea): {problem}"));
        }

        for (index, screen) in self.screens.iter().enumerate() {
            // Людям привычнее считать экраны с единицы.
            let number = index + 1;
            let problem = match screen {
                Screen::Hook(page) | Screen::Explain(page) => page.problem(),
                Screen::Rubric(rubric) => rubric.problem(),
                Screen::Choice(choice) => choice.problem(),
                Screen::Order(order) => order.problem(),
                Screen::Fill(fill) => fill.problem(),
                Screen::Write(write) => write.problem(),
                Screen::Spot(spot) => spot.problem(),
                Screen::Summary(summary) => summary.fact.is_empty().then(|| "пустой факт (fact)".to_string()),
            }
            .or_else(|| markup_problem_in(screen.texts()));
            if let Some(problem) = problem {
                return Err(format!("экран {number}: {problem}"));
            }
        }
        Ok(())
    }

    /// Сколько в уроке упражнений.
    pub fn exercise_count(&self) -> usize {
        self.screens
            .iter()
            .filter(|screen| {
                matches!(
                    screen,
                    Screen::Choice(_) | Screen::Order(_) | Screen::Fill(_) | Screen::Write(_) | Screen::Spot(_)
                )
            })
            .count()
    }

    /// Отпечаток урока: число, которое меняется, когда меняется сам урок.
    ///
    /// По нему приложение понимает, подходит ли к уроку сохранённое место
    /// «на чём остановился»: если урок с тех пор исправили, место уже не годится.
    pub fn stamp(&self) -> u64 {
        // Берём урок целиком в виде текста, каким его печатает `{:?}`, и
        // сворачиваем этот текст в одно число. Разный текст — разное число.
        let mut hasher = DefaultHasher::new();
        format!("{self:?}").hash(&mut hasher);
        hasher.finish()
    }

    /// Карточка урока для списка.
    pub fn card(&self) -> LessonCard {
        LessonCard {
            id: self.id.clone(),
            season: self.season,
            number: self.number,
            title: self.title.clone(),
            idea: self.idea.clone(),
            exercises: self.exercise_count(),
            writing: self.screens.iter().filter(|screen| matches!(screen, Screen::Write(_))).count(),
            project: self.project,
        }
    }

    /// Готовит урок для интерфейса: убирает верные ответы и перемешивает варианты.
    ///
    /// `seed` — число, от которого зависит, как именно всё перемешается.
    /// Одинаковое число даёт одинаковый результат, это удобно для проверок.
    pub fn view(&self, seed: u64) -> LessonView {
        let mut dice = Dice::new(seed);
        let screens = self
            .screens
            .iter()
            .enumerate()
            .map(|(index, screen)| match screen {
                Screen::Hook(page) => page.view(PageRole::Hook, Vec::new()),
                Screen::Explain(page) => page.view(PageRole::Explain, crate::execution::steps(&self.id, index)),
                Screen::Rubric(rubric) => ScreenView::Rubric {
                    rubric: rubric.rubric,
                    title: rubric.title.clone(),
                    lines: rubric.lines.clone(),
                },
                Screen::Choice(choice) => {
                    let mut options: Vec<OptionView> = choice
                        .options
                        .iter()
                        .enumerate()
                        .map(|(id, option)| OptionView { id, text: option.text.clone() })
                        .collect();
                    dice.shuffle(&mut options);
                    ScreenView::Choice {
                        label: choice.label.clone().unwrap_or_else(|| "Выбор ответа".to_string()),
                        question: choice.question.clone(),
                        code: choice.code.clone(),
                        printed: choice.output.is_some(),
                        error: if choice.show_error { choice.error.clone() } else { None },
                        options,
                    }
                }
                Screen::Order(order) => {
                    let mut lines = order.lines.clone();
                    // Перемешиваем, пока порядок не станет отличаться от верного.
                    // Число попыток ограничено на случай, если строки одинаковые.
                    for _ in 0..20 {
                        dice.shuffle(&mut lines);
                        if lines != order.lines {
                            break;
                        }
                    }
                    ScreenView::Order {
                        label: order.label.clone().unwrap_or_else(|| "Собери код".to_string()),
                        question: order.question.clone(),
                        lines,
                    }
                }
                Screen::Fill(fill) => {
                    let mut options = fill.options.clone();
                    dice.shuffle(&mut options);
                    ScreenView::Fill {
                        label: fill.label.clone().unwrap_or_else(|| "Заполни пропуск".to_string()),
                        question: fill.question.clone(),
                        code: fill.code.clone(),
                        options,
                    }
                }
                Screen::Write(write) => ScreenView::Write {
                    label: write.label.clone().unwrap_or_else(|| "Напиши код".to_string()),
                    question: write.question.clone(),
                    start: write.start.clone(),
                },
                Screen::Spot(spot) => ScreenView::Spot {
                    label: spot.label.clone().unwrap_or_else(|| "Найди ошибку".to_string()),
                    question: spot.question.clone(),
                    code: spot.code.clone(),
                },
                Screen::Summary(summary) => ScreenView::Summary {
                    idea: self.idea.clone(),
                    fact: summary.fact.clone(),
                    sources: self.sources.clone(),
                },
            })
            .collect();

        LessonView {
            id: self.id.clone(),
            season: self.season,
            number: self.number,
            title: self.title.clone(),
            checked: self.status == Status::Checked,
            screens,
        }
    }

    /// Проверяет ответ ученика на экране с номером `screen` (счёт с нуля).
    pub fn check(&self, screen: usize, answer: &Answer) -> Result<Verdict, String> {
        let Some(exercise) = self.screens.get(screen) else {
            return Err(format!("в уроке «{}» нет экрана с номером {screen}", self.id));
        };

        match (exercise, answer) {
            (Screen::Choice(choice), Answer::Choice { option }) => {
                let Some(chosen) = choice.options.get(*option) else {
                    return Err(format!("в упражнении нет варианта с номером {option}"));
                };
                if chosen.correct {
                    Ok(Verdict {
                        error: choice.error.clone(),
                        ..verdict(true, &choice.explain, "", &choice.output)
                    })
                } else {
                    let why = chosen.why.as_deref().unwrap_or("Этот вариант не подходит. Попробуй ещё раз.");
                    Ok(verdict(false, "", why, &None))
                }
            }
            (Screen::Order(order), Answer::Order { lines }) => {
                let mut result = verdict(
                    *lines == order.lines,
                    &order.explain,
                    order.hint.as_deref().unwrap_or("Порядок пока не тот. Попробуй ещё раз."),
                    &order.output,
                );
                result.misplaced = lines.iter().zip(&order.lines).position(|(a, b)| a != b).map(|i| i + 1);
                Ok(result)
            }
            (Screen::Fill(fill), Answer::Fill { word }) => Ok(verdict(
                *word == fill.answer,
                &fill.explain,
                fill.hint.as_deref().unwrap_or("Это слово сюда не подходит. Попробуй другое."),
                &fill.output,
            )),
            (Screen::Write(write), Answer::Write { code }) => Ok(write.judge(code)),
            (Screen::Write(write), Answer::Skip) => Ok(write.give_up()),
            (Screen::Spot(spot), Answer::Spot { line }) => {
                if *line == 0 || *line > spot.code.lines().count() {
                    return Err(format!("в программе нет строки с номером {line}"));
                }
                if *line == spot.line {
                    // Ответ компилятора показываем только теперь: иначе он был бы подсказкой.
                    Ok(Verdict { error: Some(spot.error.clone()), ..verdict(true, &spot.explain, "", &None) })
                } else {
                    let hint = spot.hint.as_deref().unwrap_or("В этой строке всё в порядке. Посмотри на другие.");
                    Ok(verdict(false, "", hint, &None))
                }
            }
            _ => Err("ответ не подходит к этому экрану".to_string()),
        }
    }

    /// Все примеры кода урока в виде, готовом для проверки компилятором.
    pub fn examples(&self) -> Vec<Example> {
        let mut examples = Vec::new();
        for (index, screen) in self.screens.iter().enumerate() {
            let example = match screen {
                // Пример с текстом ошибки (error) намеренно не компилируется.
                Screen::Hook(page) | Screen::Explain(page) => page.code.as_ref().map(|code| Example {
                    screen: index + 1,
                    code: code.clone(),
                    compiles: page.error.is_none(),
                    output: page.output.clone(),
                    error: page.error.clone(),
                }),
                Screen::Choice(choice) => choice.code.as_ref().map(|code| Example {
                    screen: index + 1,
                    code: code.clone(),
                    compiles: choice.compiles,
                    output: choice.output.clone(),
                    error: choice.error.clone(),
                }),
                // Команды терминала — не код на Rust, компилятору их показывать незачем.
                Screen::Order(order) => (!order.commands).then(|| Example {
                    screen: index + 1,
                    code: order.lines.join("\n"),
                    compiles: true,
                    output: order.output.clone(),
                    error: None,
                }),
                Screen::Fill(fill) => (!fill.commands).then(|| Example {
                    screen: index + 1,
                    code: fill.code.replace(GAP, &fill.answer),
                    compiles: true,
                    output: fill.output.clone(),
                    error: None,
                }),
                Screen::Write(write) => {
                    // Образец и все остальные верные программы обязаны компилироваться
                    // и печатать одно и то же. Здесь их несколько, поэтому добавляем сами.
                    for code in write.programs() {
                        examples.push(Example {
                            screen: index + 1,
                            code: code.to_string(),
                            compiles: true,
                            output: write.output.clone(),
                            error: None,
                        });
                    }
                    // Заготовка — тоже целая программа. Печатает она не то, что образец,
                    // поэтому проверяем только то, что она компилируется.
                    write.start.as_ref().map(|start| Example {
                        screen: index + 1,
                        code: start.clone(),
                        compiles: true,
                        output: None,
                        error: None,
                    })
                }
                // Программа с ошибкой: компилятор обязан ответить именно этим текстом.
                Screen::Spot(spot) => Some(Example {
                    screen: index + 1,
                    code: spot.code.clone(),
                    compiles: false,
                    output: None,
                    error: Some(spot.error.clone()),
                }),
                Screen::Rubric(_) | Screen::Summary(_) => None,
            };
            examples.extend(example);
        }
        examples
    }
}

/// Собирает результат проверки: объяснение при верном ответе, подсказка при неверном.
/// Вывод программы показываем только после верного ответа, чтобы не подсказывать заранее.
fn verdict(correct: bool, explain: &str, hint: &str, output: &Option<String>) -> Verdict {
    Verdict {
        misplaced: None,
        correct,
        message: if correct { explain } else { hint }.to_string(),
        error: None,
        output: if correct { output.clone() } else { None },
        sample: None,
        difference: None,
        hint: None,
        skipped: false,
    }
}

/// Кусочек кода в том виде, в каком он попадёт в сообщение ученику.
/// Обычно это оформление «код». Но если в самом кусочке есть обратная кавычка —
/// значок, которым это оформление включается, — она сломала бы разметку. Тогда
/// кусочек берётся в обычные кавычки, а значок заменяется его названием.
fn quoted(piece: &str) -> String {
    if piece.contains('`') {
        format!("«{}»", piece.replace('`', "[обратная кавычка]"))
    } else {
        format!("`{piece}`")
    }
}

/// Проверяет значки оформления в тексте: `код` и **важное**.
/// Каждый значок должен стоять парой — открыть и закрыть. `None` — всё в порядке.
fn markup_problem(text: &str) -> Option<String> {
    if text.matches('`').count() % 2 != 0 {
        return Some(format!("непарный значок ` в тексте «{text}»"));
    }
    if text.matches("**").count() % 2 != 0 {
        return Some(format!("непарные звёздочки ** в тексте «{text}»"));
    }
    None
}

/// Первая найденная ошибка оформления среди нескольких текстов.
fn markup_problem_in<'a>(texts: impl IntoIterator<Item = &'a str>) -> Option<String> {
    texts.into_iter().find_map(markup_problem)
}

impl Screen {
    /// Все тексты экрана, в которых может встретиться оформление: `код` и **важное**.
    /// Код и вывод программ сюда не входят: они показываются как есть.
    fn texts(&self) -> Vec<&str> {
        match self {
            Screen::Hook(page) | Screen::Explain(page) => {
                let mut texts = vec![page.text.as_str()];
                texts.extend(page.note.as_deref());
                texts
            }
            Screen::Rubric(rubric) => rubric.lines.iter().map(|line| line.text.as_str()).collect(),
            Screen::Choice(choice) => {
                let mut texts = vec![choice.question.as_str(), choice.explain.as_str()];
                texts.extend(choice.options.iter().filter_map(|option| option.why.as_deref()));
                // Если варианты — это вывод программы, они показываются буква в букву,
                // и значки в них ничего не оформляют. В остальных упражнениях оформление работает.
                if choice.output.is_none() {
                    texts.extend(choice.options.iter().map(|option| option.text.as_str()));
                }
                texts
            }
            Screen::Order(order) => {
                let mut texts = vec![order.question.as_str(), order.explain.as_str()];
                texts.extend(order.hint.as_deref());
                texts
            }
            Screen::Fill(fill) => {
                let mut texts = vec![fill.question.as_str(), fill.explain.as_str()];
                texts.extend(fill.hint.as_deref());
                texts
            }
            Screen::Write(write) => {
                let mut texts = vec![write.question.as_str(), write.explain.as_str()];
                texts.extend(write.hint.as_deref());
                texts.extend(write.accepts.iter().filter_map(|accept| accept.note.as_deref()));
                texts
            }
            Screen::Spot(spot) => {
                let mut texts = vec![spot.question.as_str(), spot.explain.as_str()];
                texts.extend(spot.hint.as_deref());
                texts
            }
            Screen::Summary(summary) => vec![summary.fact.as_str()],
        }
    }
}

impl Page {
    fn view(&self, role: PageRole, execution: Vec<crate::execution::Frame>) -> ScreenView {
        ScreenView::Page {
            role,
            title: self.title.clone(),
            text: self.text.clone(),
            code: self.code.clone(),
            output: self.output.clone(),
            error: self.error.clone(),
            highlight: self.highlight.clone(),
            error_highlight: self.error_highlight.clone(),
            terminal: self.terminal.clone(),
            note: self.note.clone(),
            mood: self.mood,
            steps: self.steps.clone(),
            frames: self.frames.clone(),
            execution,
            slice_demo: self.slice_demo.clone(),
        }
    }

    /// Что не так с этим экраном. `None` — всё в порядке.
    fn problem(&self) -> Option<String> {
        if self.title.is_empty() || self.text.is_empty() {
            return Some("нужны заголовок (title) и текст (text)".to_string());
        }
        let line_count = self.code.as_ref().map_or(0, |code| code.lines().count());
        if let Some(tag) = &self.slice_demo {
            let example = format!("let tag = String::from({tag:?});");
            if tag.is_empty() || tag.len() > 8 || !self.code.as_deref().unwrap_or_default().contains(&example) {
                return Some("для схемы нужна бирка из примера длиной от 1 до 8 байтов".into());
            }
        }
        if !self.frames.is_empty() {
            if self.frames.len() < 2 || self.error.is_some() {
                return Some("для схемы нужны исполняемый пример и хотя бы два шага".into());
            }
            for frame in &self.frames {
                if !frame.valid(self.code.as_deref().unwrap_or_default()) {
                    return Some(format!("проверь схему владения на строке {}", frame.line));
                }
            }
        }
        if self.output.is_some() && self.code.is_none() {
            return Some("указан вывод программы (output), но нет кода (code)".to_string());
        }
        if self.error.is_some() && self.code.is_none() {
            return Some("указан текст ошибки (error), но нет кода (code)".to_string());
        }
        // Программа, которая не компилируется, ничего напечатать не может.
        if self.error.is_some() && self.output.is_some() {
            return Some("у примера не может быть сразу и ошибки компилятора (error), и вывода (output)".to_string());
        }
        if let Some(line) = self.highlight.iter().find(|&&line| line == 0 || line > line_count) {
            return Some(format!("подсвечена строка {line}, а в коде строк: {line_count}"));
        }
        let error_lines = self.error.as_ref().map_or(0, |error| error.lines().count());
        if let Some(line) = self.error_highlight.iter().find(|&&line| line == 0 || line > error_lines) {
            return Some(format!(
                "в ответе компилятора подсвечена строка {line} (error_highlight), а строк в нём: {error_lines}"
            ));
        }
        if self.terminal.as_ref().is_some_and(|terminal| terminal.is_empty()) {
            return Some("окно терминала (terminal) пустое".to_string());
        }
        None
    }
}

impl Rubric {
    fn problem(&self) -> Option<String> {
        if self.title.is_empty() || self.lines.is_empty() {
            return Some("у рубрики должны быть заголовок (title) и хотя бы одна реплика (say)".to_string());
        }
        self.lines
            .iter()
            .any(|line| line.text.is_empty())
            .then(|| "в диалоге есть пустая реплика".to_string())
    }
}

impl Choice {
    fn problem(&self) -> Option<String> {
        if self.question.is_empty() || self.explain.is_empty() {
            return Some("нужны вопрос (question) и объяснение (explain)".to_string());
        }
        if self.options.len() < 2 {
            return Some("нужно хотя бы два варианта ответа (option)".to_string());
        }
        let correct: Vec<&ChoiceOption> = self.options.iter().filter(|option| option.correct).collect();
        if correct.len() != 1 {
            return Some(format!("верный вариант должен быть ровно один, а их {}", correct.len()));
        }
        if self.code.is_none() && (self.output.is_some() || self.error.is_some() || !self.compiles) {
            return Some("поля output, error и compiles имеют смысл только вместе с кодом (code)".to_string());
        }
        if self.compiles && self.error.is_some() {
            return Some("указан текст ошибки (error), но не сказано, что код не компилируется (compiles = false)".to_string());
        }
        if !self.compiles && (self.error.is_none() || self.output.is_some()) {
            return Some("для кода, который не компилируется, нужен текст ошибки (error) и не нужен вывод (output)".to_string());
        }
        if self.show_error && self.error.is_none() {
            return Some("сказано показать ответ компилятора (show_error), но текста ошибки (error) нет".to_string());
        }
        // В упражнении «Что выведет программа» верный вариант обязан совпадать с настоящим выводом.
        if let Some(output) = &self.output {
            if correct[0].text != *output {
                return Some(format!(
                    "верный вариант «{}» не совпадает с выводом программы «{output}»",
                    correct[0].text
                ));
            }
        }
        None
    }
}

impl Order {
    fn problem(&self) -> Option<String> {
        if self.question.is_empty() || self.explain.is_empty() {
            return Some("нужны вопрос (question) и объяснение (explain)".to_string());
        }
        if self.lines.len() < 2 {
            return Some("нужно хотя бы две строки кода (lines)".to_string());
        }
        if self.commands && self.output.is_some() {
            return Some("у команд терминала (commands) не бывает вывода программы (output)".to_string());
        }
        // Если все строки одинаковые, их нельзя перемешать так, чтобы порядок изменился.
        self.lines
            .iter()
            .all(|line| *line == self.lines[0])
            .then(|| "все строки одинаковые, расставлять нечего".to_string())
    }
}

impl Fill {
    fn problem(&self) -> Option<String> {
        if self.question.is_empty() || self.explain.is_empty() {
            return Some("нужны вопрос (question) и объяснение (explain)".to_string());
        }
        if self.code.matches(GAP).count() != 1 {
            return Some(format!("в коде должен быть ровно один пропуск {GAP}"));
        }
        if self.commands && self.output.is_some() {
            return Some("у команд терминала (commands) не бывает вывода программы (output)".to_string());
        }
        if self.options.len() < 2 {
            return Some("нужно хотя бы два слова на выбор (options)".to_string());
        }
        if self.options.iter().filter(|option| **option == self.answer).count() != 1 {
            return Some(format!("верное слово «{}» должно встречаться среди вариантов ровно один раз", self.answer));
        }
        None
    }
}

impl Spot {
    fn problem(&self) -> Option<String> {
        if self.question.is_empty() || self.explain.is_empty() {
            return Some("нужны вопрос (question) и объяснение (explain)".to_string());
        }
        let lines = self.code.lines().count();
        if self.line == 0 || self.line > lines {
            return Some(format!("строки с номером {} (line) в программе нет: в ней строк — {lines}", self.line));
        }
        if self.error.is_empty() {
            return Some("нужен настоящий ответ компилятора (error)".to_string());
        }
        // Компилятор пишет место ошибки так: «--> main.rs:2:5» — файл, строка, символ.
        // Если он показывает на другую строку, чем записано в уроке, верный ответ
        // ученика не совпал бы с тем, что он увидит в ответе компилятора.
        let place = format!("--> main.rs:{}:", self.line);
        if !self.error.contains(&place) {
            return Some(format!(
                "ответ компилятора (error) должен указывать на строку {}: в нём нет «{place}»",
                self.line
            ));
        }
        None
    }
}

impl Write {
    /// Образец и остальные программы, которые считаются верным ответом.
    fn programs(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.answer.as_str()).chain(self.accepts.iter().map(|accept| accept.code.as_str()))
    }

    fn problem(&self) -> Option<String> {
        if self.question.is_empty() || self.explain.is_empty() {
            return Some("нужны вопрос (question) и объяснение (explain)".to_string());
        }
        let sample = compare::pieces(&self.answer);
        if sample.is_empty() {
            return Some("нужен образец программы (answer)".to_string());
        }
        if self.programs().any(|program| self.comment_problem(program).is_some()) {
            return Some("в образце или одном из вариантов нет требуемого комментария".to_string());
        }
        // Заготовка, которая уже совпадает с образцом, не оставляет ученику работы.
        if let Some(start) = &self.start {
            let given = compare::pieces(start);
            if given.is_empty() {
                return Some("заготовка (start) пустая: уберите поле или впишите в него код".to_string());
            }
            if given == sample {
                return Some("заготовка (start) совпадает с образцом (answer): ученику нечего дописывать".to_string());
            }
        }
        // Вторая программа, которая по кусочкам совпадает с образцом или с другой
        // такой же, ничего не добавляет: скорее всего, это ошибка при переписывании.
        let mut seen = vec![sample];
        for accept in &self.accepts {
            let pieces = compare::pieces(&accept.code);
            if pieces.is_empty() {
                return Some("в списке верных программ (accept) есть пустая".to_string());
            }
            if seen.contains(&pieces) {
                return Some("в списке верных программ (accept) есть повтор".to_string());
            }
            seen.push(pieces);
        }
        None
    }

    fn comment_problem(&self, code: &str) -> Option<String> {
        let expected = self.comment.as_deref()?;
        let found = compare::opening_comment(code);
        if expected.is_empty() {
            if found.is_none() {
                return Some("Над первой командой внутри `main` добавь отдельную строку с `//` и своим текстом.".into());
            }
        } else if found.as_deref() != Some(expected) {
            return Some(format!("В начале `main` на отдельной строке нужен комментарий `// {expected}`."));
        }
        None
    }

    /// Проверяет программу ученика: сравнивает её с образцом и с остальными верными программами.
    fn judge(&self, code: &str) -> Verdict {
        let written = compare::pieces(code);
        let sample = compare::pieces(&self.answer);

        if let Some(message) = self.comment_problem(code) {
            return verdict(false, "", &message, &None);
        }
        if written == sample {
            return verdict(true, &self.explain, "", &self.output);
        }
        if let Some(accept) = self.accepts.iter().find(|accept| compare::pieces(&accept.code) == written) {
            // У такой программы может быть своя заметка: чем она отличается от образца.
            return verdict(true, accept.note.as_deref().unwrap_or(&self.explain), "", &self.output);
        }

        // Не совпало ни с чем. Показываем первое отличие от той программы,
        // на которую ответ ученика похож больше всего: у них самое длинное общее начало.
        let closest = self
            .programs()
            .map(compare::pieces)
            .max_by_key(|program| compare::common_start(&written, program))
            .unwrap_or(sample);

        let difference = compare::difference(&written, &closest);
        let mut message = match difference.as_ref() {
            Some(Difference::Changed { line, got, want }) => format!(
                "Программа отличается от образца. Первое отличие — в строке {line}: у тебя {}, а в образце на этом месте {}.",
                quoted(&got),
                quoted(&want)
            ),
            Some(Difference::Missing { after: Some(after), want }) => format!(
                "Программа обрывается раньше образца: после {} в образце идёт {}.",
                quoted(&after),
                quoted(&want)
            ),
            Some(Difference::Missing { after: None, .. }) => {
                "Поле пока пустое. Напиши программу и нажми «Проверить».".to_string()
            }
            Some(Difference::Extra { line, got }) => format!(
                "В строке {line} есть лишнее: {}. В образце программа на этом месте уже закончилась.",
                quoted(&got)
            ),
            // Сюда попасть нельзя: совпадение уже проверено выше.
            None => "Программа отличается от образца.".to_string(),
        };
        if let Some(hint) = &self.hint {
            message.push_str("\n\n");
            message.push_str(hint);
        }
        Verdict {
            difference,
            hint: self.hint.clone(),
            ..verdict(false, "", &message, &None)
        }
    }

    /// Ученик пропустил упражнение: показываем образец, его вывод и объяснение.
    fn give_up(&self) -> Verdict {
        Verdict {
            misplaced: None,
            correct: false,
            message: self.explain.clone(),
            error: None,
            output: self.output.clone(),
            sample: Some(self.answer.clone()),
            difference: None,
            hint: None,
            skipped: true,
        }
    }
}

/// «Игральная кость»: выдаёт числа, которые выглядят случайными.
///
/// В стандартной библиотеке Rust нет случайных чисел. Чтобы не подключать ради
/// перемешивания вариантов отдельную библиотеку, здесь записан короткий известный
/// способ под названием xorshift: число несколько раз сдвигается и смешивается само с собой.
struct Dice {
    state: u64,
}

impl Dice {
    fn new(seed: u64) -> Dice {
        // Способ не работает с нулём, поэтому ноль заменяем на любое другое число.
        Dice { state: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed } }
    }

    /// Следующее число.
    fn roll(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }

    /// Перемешивает список: идёт с конца и меняет каждый элемент местами со случайным из оставшихся.
    fn shuffle<T>(&mut self, items: &mut [T]) {
        for last in (1..items.len()).rev() {
            let other = (self.roll() % (last as u64 + 1)) as usize;
            items.swap(last, other);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Маленький урок для проверок: по одному экрану каждого вида.
    const SAMPLE: &str = r#"
id = "test-lesson"
season = 0
number = 1
title = "Пробный урок"
idea = "Главная мысль"

[[source]]
title = "Книга"
url = "https://example.org"

[[screen]]
kind = "hook"
title = "Начало"
text = "Текст"
code = '''
fn main() {
    println!("Привет");
}
'''
output = '''
Привет
'''
highlight = [2]

[[screen]]
kind = "rubric"
rubric = "questions"
title = "Вопросы"

[[screen.say]]
who = "novice"
text = "Вопрос?"

[[screen.say]]
who = "rusty"
text = "Ответ."

[[screen]]
kind = "choice"
question = "Что выведет программа?"
code = '''
fn main() {
    println!("Да");
}
'''
output = "Да"
explain = "Потому что."

[[screen.option]]
text = "Нет"
why = "Не то."

[[screen.option]]
text = "Да"
correct = true

[[screen]]
kind = "order"
question = "Собери"
lines = ["fn main() {", "}"]
explain = "Так."

[[screen]]
kind = "fill"
question = "Вставь"
code = '''
fn main() {
    ___!("Привет");
}
'''
options = ["println", "main"]
answer = "println"
explain = "Печатает println."

[[screen]]
kind = "write"
question = "Напиши программу"
answer = '''
fn main() {
    println!("Привет");
}
'''
output = "Привет"
hint = "Вспомни рамку."
explain = "Рамка и команда."

[[screen.accept]]
code = '''
fn main() {
    println!("Привет")
}
'''
note = "Без точки с запятой тоже работает."

[[screen]]
kind = "summary"
fact = "Факт"
"#;

    fn sample() -> Lesson {
        Lesson::parse(SAMPLE).expect("пробный урок должен читаться")
    }

    #[test]
    fn reads_a_lesson() {
        let lesson = sample();
        assert_eq!(lesson.title, "Пробный урок");
        assert_eq!(lesson.status, Status::Draft);
        assert_eq!(lesson.screens.len(), 7);
        assert_eq!(lesson.exercise_count(), 4);
    }

    #[test]
    fn trims_code_but_keeps_indentation() {
        let lesson = sample();
        let Screen::Hook(page) = &lesson.screens[0] else {
            panic!("первым должен быть крючок");
        };
        assert_eq!(page.code.as_deref(), Some("fn main() {\n    println!(\"Привет\");\n}"));
        assert_eq!(page.output.as_deref(), Some("Привет"));
    }

    #[test]
    fn rejects_unknown_fields() {
        // Опечатка в названии поля: «titel» вместо «title».
        let broken = SAMPLE.replace("title = \"Начало\"", "titel = \"Начало\"");
        assert!(Lesson::parse(&broken).is_err());
    }

    #[test]
    fn rejects_two_correct_options() {
        let broken = SAMPLE.replace("why = \"Не то.\"", "correct = true");
        let error = Lesson::parse(&broken).unwrap_err();
        assert!(error.contains("экран 3"), "{error}");
    }

    #[test]
    fn rejects_correct_option_that_differs_from_output() {
        let broken = SAMPLE.replace("output = \"Да\"", "output = \"Нет\"");
        let error = Lesson::parse(&broken).unwrap_err();
        assert!(error.contains("не совпадает с выводом"), "{error}");
    }

    #[test]
    fn rejects_lesson_without_summary() {
        let broken = SAMPLE.replace("[[screen]]\nkind = \"summary\"\nfact = \"Факт\"\n", "");
        assert_ne!(broken, SAMPLE);
        let error = Lesson::parse(&broken).unwrap_err();
        assert!(error.contains("итог"), "{error}");
    }

    #[test]
    fn page_with_compiler_error_is_an_example_that_must_not_compile() {
        // В крючке пробного урока меняем вывод программы на текст ошибки компилятора.
        let with_error = SAMPLE.replacen("output = '''\nПривет\n'''", "error = '''\nerror: что-то не так\n'''", 1);
        assert_ne!(with_error, SAMPLE);
        let lesson = Lesson::parse(&with_error).expect("урок с ошибкой компилятора в объяснении должен читаться");
        let example = &lesson.examples()[0];
        assert!(!example.compiles);
        assert_eq!(example.error.as_deref(), Some("error: что-то не так"));
        assert_eq!(example.output, None);

        // Интерфейс получает текст ошибки вместе с экраном: это часть объяснения, а не ответ.
        match &lesson.view(1).screens[0] {
            ScreenView::Page { error, .. } => assert_eq!(error.as_deref(), Some("error: что-то не так")),
            other => panic!("первый экран должен быть крючком, а не {other:?}"),
        }
    }

    #[test]
    fn page_can_highlight_lines_of_the_compiler_answer() {
        let with_error = SAMPLE.replacen(
            "output = '''\nПривет\n'''",
            "error = '''\nerror: что-то не так\n --> main.rs:2:5\n'''\nerror_highlight = [2]",
            1,
        );
        let lesson = Lesson::parse(&with_error).unwrap();
        match &lesson.view(1).screens[0] {
            ScreenView::Page { error_highlight, .. } => assert_eq!(error_highlight, &vec![2]),
            other => panic!("первый экран должен быть крючком, а не {other:?}"),
        }
        // Строки с таким номером в ответе компилятора нет.
        let broken = with_error.replacen("error_highlight = [2]", "error_highlight = [3]", 1);
        let error = Lesson::parse(&broken).unwrap_err();
        assert!(error.contains("экран 1") && error.contains("error_highlight"), "{error}");
    }

    #[test]
    fn terminal_commands_are_not_given_to_the_compiler() {
        let all = sample().examples().len();
        // «Собери код» и «Заполни пропуск» из команд терминала: компилировать в них нечего.
        let commands = SAMPLE
            .replacen("lines = [\"fn main() {\", \"}\"]", "lines = [\"rustc main.rs\", \"./main\"]\ncommands = true", 1)
            .replacen("code = '''\nfn main() {\n    ___!(\"Привет\");\n}\n'''", "code = \"___ main.rs\"\ncommands = true", 1);
        let lesson = Lesson::parse(&commands).unwrap();
        assert_eq!(lesson.examples().len(), all - 2);
        // Проверка ответов работает как обычно.
        let right = vec!["rustc main.rs".to_string(), "./main".to_string()];
        assert!(lesson.check(3, &Answer::Order { lines: right }).unwrap().correct);
        assert!(lesson.check(4, &Answer::Fill { word: "println".to_string() }).unwrap().correct);
    }

    #[test]
    fn page_can_show_a_terminal_window() {
        // Окно терминала — не код на Rust: в примеры для компилятора оно не попадает.
        let with_terminal = SAMPLE.replacen("highlight = [2]", "highlight = [2]\nterminal = '''\n$ ./main\nПривет\n'''", 1);
        assert_ne!(with_terminal, SAMPLE);
        let lesson = Lesson::parse(&with_terminal).unwrap();
        assert_eq!(lesson.examples().len(), sample().examples().len());
        match &lesson.view(1).screens[0] {
            ScreenView::Page { terminal, .. } => assert_eq!(terminal.as_deref(), Some("$ ./main\nПривет")),
            other => panic!("первый экран должен быть крючком, а не {other:?}"),
        }
    }

    #[test]
    fn rejects_page_with_both_output_and_compiler_error() {
        let broken = SAMPLE.replacen("highlight = [2]", "highlight = [2]\nerror = \"error: что-то не так\"", 1);
        assert_ne!(broken, SAMPLE);
        let error = Lesson::parse(&broken).unwrap_err();
        assert!(error.contains("экран 1"), "{error}");
    }

    #[test]
    fn view_hides_answers_and_keeps_option_ids() {
        let lesson = sample();
        let view = lesson.view(7);
        let ScreenView::Choice { options, label, .. } = &view.screens[2] else {
            panic!("третьим должен быть выбор ответа");
        };
        assert_eq!(label, "Выбор ответа");
        // Варианты могут стоять в любом порядке, но номера у них прежние.
        let mut ids: Vec<usize> = options.iter().map(|option| option.id).collect();
        ids.sort();
        assert_eq!(ids, vec![0, 1]);
        let yes = options.iter().find(|option| option.text == "Да").unwrap();
        assert_eq!(yes.id, 1);
        // В том, что уходит в интерфейс, нет ни слова «correct», ни объяснений.
        let json = format!("{:?}", view.screens[2]);
        assert!(!json.contains("correct") && !json.contains("Потому что"));
    }

    #[test]
    fn order_lines_are_never_shown_in_the_right_order() {
        let lesson = sample();
        for seed in 1..200 {
            let view = lesson.view(seed);
            let ScreenView::Order { lines, .. } = &view.screens[3] else {
                panic!("четвёртым должно быть «Собери код»");
            };
            assert_eq!(lines, &vec!["}".to_string(), "fn main() {".to_string()]);
        }
    }

    #[test]
    fn checks_choice() {
        let lesson = sample();
        let right = lesson.check(2, &Answer::Choice { option: 1 }).unwrap();
        assert!(right.correct);
        assert_eq!(right.message, "Потому что.");
        let wrong = lesson.check(2, &Answer::Choice { option: 0 }).unwrap();
        assert!(!wrong.correct);
        assert_eq!(wrong.message, "Не то.");
    }

    #[test]
    fn checks_order_and_fill() {
        let lesson = sample();
        let lines = vec!["fn main() {".to_string(), "}".to_string()];
        assert!(lesson.check(3, &Answer::Order { lines }).unwrap().correct);
        let reversed = vec!["}".to_string(), "fn main() {".to_string()];
        let mismatch = lesson.check(3, &Answer::Order { lines: reversed }).unwrap();
        assert!(!mismatch.correct);
        assert_eq!(mismatch.misplaced, Some(1));
        assert!(mismatch.output.is_none());
        let later = vec!["fn main() {".into(), "fn main() {".into()];
        assert_eq!(lesson.check(3, &Answer::Order { lines: later }).unwrap().misplaced, Some(2));

        assert!(lesson.check(4, &Answer::Fill { word: "println".to_string() }).unwrap().correct);
        assert!(!lesson.check(4, &Answer::Fill { word: "main".to_string() }).unwrap().correct);
    }

    #[test]
    fn shows_program_output_only_after_the_right_answer() {
        let broken = SAMPLE.replace(
            "lines = [\"fn main() {\", \"}\"]",
            "lines = [\"fn main() {\", \"}\"]\noutput = \"Вывод\"",
        );
        let lesson = Lesson::parse(&broken).unwrap();
        let right = vec!["fn main() {".to_string(), "}".to_string()];
        assert_eq!(lesson.check(3, &Answer::Order { lines: right }).unwrap().output.as_deref(), Some("Вывод"));
        let wrong = vec!["}".to_string(), "fn main() {".to_string()];
        assert_eq!(lesson.check(3, &Answer::Order { lines: wrong }).unwrap().output, None);
        // В упражнении «Что выведет программа» вывод тоже приходит вместе с верным ответом.
        assert_eq!(lesson.check(2, &Answer::Choice { option: 1 }).unwrap().output.as_deref(), Some("Да"));
        assert_eq!(lesson.check(2, &Answer::Choice { option: 0 }).unwrap().output, None);
    }

    #[test]
    fn compiler_answer_is_shown_in_advance_only_when_asked() {
        // Делаем из «Что выведет программа» упражнение с кодом, который не компилируется.
        let hidden = SAMPLE.replacen("output = \"Да\"", "compiles = false\nerror = \"error: что-то не так\"", 1);
        assert_ne!(hidden, SAMPLE);
        let lesson = Lesson::parse(&hidden).unwrap();
        // Обычно ответ компилятора до верного ответа ученику не показывают: это подсказка.
        let ScreenView::Choice { error, .. } = &lesson.view(7).screens[2] else {
            panic!("третьим должен быть выбор ответа");
        };
        assert_eq!(*error, None);

        // С пометкой show_error ответ компилятора приходит сразу, вместе с экраном.
        let shown = hidden.replacen("compiles = false", "compiles = false\nshow_error = true", 1);
        let lesson = Lesson::parse(&shown).unwrap();
        let ScreenView::Choice { error, .. } = &lesson.view(7).screens[2] else {
            panic!("третьим должен быть выбор ответа");
        };
        assert_eq!(error.as_deref(), Some("error: что-то не так"));

        // Показывать нечего, если текста ошибки нет.
        let broken = SAMPLE.replacen("output = \"Да\"", "output = \"Да\"\nshow_error = true", 1);
        let error = Lesson::parse(&broken).unwrap_err();
        assert!(error.contains("экран 3") && error.contains("show_error"), "{error}");
    }

    #[test]
    fn marks_options_that_are_program_output() {
        let view = sample().view(7);
        let ScreenView::Choice { printed, .. } = &view.screens[2] else {
            panic!("третьим должен быть выбор ответа");
        };
        assert!(*printed);
    }

    #[test]
    fn rejects_unpaired_markup() {
        // Значок кода открыт и не закрыт.
        let broken = SAMPLE.replace("text = \"Ответ.\"", "text = \"Команда `println! печатает.\"");
        let error = Lesson::parse(&broken).unwrap_err();
        assert!(error.contains("экран 2") && error.contains("непарный"), "{error}");
        // Звёздочки открыты и не закрыты.
        let broken = SAMPLE.replace("explain = \"Так.\"", "explain = \"**Так.\"");
        let error = Lesson::parse(&broken).unwrap_err();
        assert!(error.contains("экран 4") && error.contains("звёздочки"), "{error}");
    }

    #[test]
    fn refuses_answer_of_the_wrong_kind() {
        let lesson = sample();
        assert!(lesson.check(0, &Answer::Choice { option: 0 }).is_err());
        assert!(lesson.check(2, &Answer::Fill { word: "Да".to_string() }).is_err());
        assert!(lesson.check(99, &Answer::Choice { option: 0 }).is_err());
    }

    #[test]
    fn examples_are_whole_programs() {
        let lesson = sample();
        let examples = lesson.examples();
        // Четыре примера и две программы из «Напиши код»: образец и ещё одна верная.
        assert_eq!(examples.len(), 6);
        assert_eq!(examples[4].code, "fn main() {\n    println!(\"Привет\");\n}");
        assert_eq!(examples[5].code, "fn main() {\n    println!(\"Привет\")\n}");
        assert_eq!(examples[5].output.as_deref(), Some("Привет"));
        // В упражнении с пропуском на место пропуска подставлено верное слово.
        assert_eq!(examples[3].code, "fn main() {\n    println!(\"Привет\");\n}");
        assert_eq!(examples[2].code, "fn main() {\n}");
    }

    /// Ответ на упражнение «Напиши код» в пробном уроке. Оно стоит шестым, счёт с нуля — 5.
    fn write(code: &str) -> Verdict {
        sample().check(5, &Answer::Write { code: code.to_string() }).unwrap()
    }

    #[test]
    fn written_code_may_be_laid_out_differently() {
        let exact = write("fn main() {\n    println!(\"Привет\");\n}");
        assert!(exact.correct);
        assert_eq!(exact.message, "Рамка и команда.");
        assert_eq!(exact.output.as_deref(), Some("Привет"));
        // Образец после верного ответа не нужен: программа ученика уже на экране.
        assert_eq!(exact.sample, None);
        assert!(!exact.skipped);

        // Всё в одну строку, с комментарием и без отступов — та же программа.
        assert!(write("fn main(){println!(\"Привет\");} // готово").correct);
        assert!(write("fn main()\n{\nprintln!(\"Привет\");\n}\n\n").correct);
    }

    #[test]
    fn other_accepted_program_gets_its_own_note() {
        let other = write("fn main() {\n    println!(\"Привет\")\n}");
        assert!(other.correct);
        assert_eq!(other.message, "Без точки с запятой тоже работает.");
        assert_eq!(other.output.as_deref(), Some("Привет"));
    }

    #[test]
    fn written_code_with_a_mistake_points_at_the_first_difference() {
        // Пропущен восклицательный знак.
        let wrong = write("fn main() {\n    println(\"Привет\");\n}");
        assert!(!wrong.correct);
        assert_eq!(
            wrong.message,
            "Программа отличается от образца. Первое отличие — в строке 2: у тебя `(`, а в образце на этом месте `!`.\n\nВспомни рамку."
        );
        assert_eq!(wrong.output, None);
        assert_eq!(wrong.sample, None);
        let feedback = serde_json::to_value(&wrong).unwrap();
        assert_eq!(feedback["hint"], "Вспомни рамку.");
        assert_eq!(feedback["difference"], serde_json::json!({
            "kind": "changed", "line": 2, "got": "(", "want": "!"
        }));

        // Другой текст в кавычках.
        let other_text = write("fn main() {\n    println!(\"привет\");\n}");
        assert!(other_text.message.contains("у тебя `\"привет\"`, а в образце на этом месте `\"Привет\"`"));

        // Программа не дописана.
        let short = write("fn main() {");
        assert!(short.message.starts_with("Программа обрывается раньше образца: после `{` в образце идёт `println`."));

        // Лишняя скобка в конце.
        let long = write("fn main() {\n    println!(\"Привет\");\n}\n}");
        assert!(long.message.starts_with("В строке 4 есть лишнее: `}`."));

        // Пустое поле и поле из одних пробелов.
        assert!(write("  \n ").message.starts_with("Поле пока пустое."));

        // Значок оформления в ответе не ломает разметку сообщения.
        let tick = write("fn main() {\n    `");
        assert!(tick.message.contains("у тебя «[обратная кавычка]»"), "{}", tick.message);
        assert_eq!(markup_problem(&tick.message), None);
    }

    #[test]
    fn mistake_is_compared_with_the_closest_program() {
        // Без точки с запятой и с лишней скобкой: ближе всего вторая верная программа.
        let wrong = write("fn main() {\n    println!(\"Привет\")\n}\n}");
        assert!(wrong.message.starts_with("В строке 4 есть лишнее"), "{}", wrong.message);
    }

    #[test]
    fn skipping_shows_the_sample() {
        let skipped = sample().check(5, &Answer::Skip).unwrap();
        assert!(!skipped.correct);
        assert!(skipped.skipped);
        assert_eq!(skipped.sample.as_deref(), Some("fn main() {\n    println!(\"Привет\");\n}"));
        assert_eq!(skipped.output.as_deref(), Some("Привет"));
        assert_eq!(skipped.message, "Рамка и команда.");
        // Пропустить можно только «Напиши код».
        assert!(sample().check(2, &Answer::Skip).is_err());
    }

    #[test]
    fn view_of_written_exercise_has_no_sample() {
        let view = sample().view(7);
        let shown = format!("{:?}", view.screens[5]);
        assert!(shown.contains("Напиши код") && !shown.contains("println"), "{shown}");
    }

    #[test]
    fn written_exercise_can_begin_with_given_code() {
        let with_start = SAMPLE.replacen(
            "kind = \"write\"\nquestion = \"Напиши программу\"",
            "kind = \"write\"\nquestion = \"Напиши программу\"\nstart = \'\'\'\nfn main() {\n}\n\'\'\'",
            1,
        );
        assert_ne!(with_start, SAMPLE);
        let lesson = Lesson::parse(&with_start).unwrap();

        // Заготовку интерфейс получает сразу, а образца по-прежнему не видит.
        let shown = format!("{:?}", lesson.view(7).screens[5]);
        assert!(shown.contains("fn main() {\\n}") && !shown.contains("println"), "{shown}");

        // Заготовка — ещё один пример для компилятора: она обязана компилироваться.
        let starts: Vec<Example> = lesson.examples().into_iter().filter(|example| example.code == "fn main() {\n}").collect();
        assert!(starts.iter().any(|example| example.screen == 6 && example.compiles && example.output.is_none()), "{starts:?}");
        // И она считается упражнением «Напиши код» в карточке урока.
        assert_eq!(lesson.card().writing, 1);
        assert!(!lesson.card().project);
    }

    #[test]
    fn rejects_given_code_that_is_already_the_answer() {
        let broken = SAMPLE.replacen(
            "kind = \"write\"\nquestion = \"Напиши программу\"",
            "kind = \"write\"\nquestion = \"Напиши программу\"\nstart = \"fn main() { println!(\\\"Привет\\\"); }\"",
            1,
        );
        assert_ne!(broken, SAMPLE);
        let error = Lesson::parse(&broken).unwrap_err();
        assert!(error.contains("экран 6") && error.contains("заготовка"), "{error}");
    }

    #[test]
    fn lesson_can_be_marked_as_a_project() {
        let project = SAMPLE.replacen("idea = \"Главная мысль\"", "idea = \"Главная мысль\"\nproject = true", 1);
        assert_ne!(project, SAMPLE);
        assert!(Lesson::parse(&project).unwrap().card().project);
    }

    #[test]
    fn rejects_repeated_accepted_program() {
        // Вторая программа отличается от образца только пробелами: это повтор.
        let broken = SAMPLE.replace("    println!(\"Привет\")\n}", "    println!( \"Привет\" );\n}");
        assert_ne!(broken, SAMPLE);
        let error = Lesson::parse(&broken).unwrap_err();
        assert!(error.contains("экран 6") && error.contains("повтор"), "{error}");
    }

    #[test]
    fn shuffle_keeps_all_items() {
        let mut dice = Dice::new(42);
        let mut items = vec![1, 2, 3, 4, 5, 6];
        dice.shuffle(&mut items);
        items.sort();
        assert_eq!(items, vec![1, 2, 3, 4, 5, 6]);
    }

    /// Урок с упражнением «Найди ошибку»: в строке 2 нет точки с запятой.
    fn lesson_with_spot(line: usize) -> Result<Lesson, String> {
        let spot = format!(
            r#"
[[screen]]
kind = "spot"
question = "В какой строке ошибка?"
code = '''
fn main() {{
    println!("Раз")
    println!("Два");
}}
'''
line = {line}
error = '''
error: expected `;`, found `println`
 --> main.rs:2:20
'''
explain = "В конце строки 2 нет точки с запятой."

[[screen]]
kind = "summary"
"#
        );
        Lesson::parse(&SAMPLE.replace("[[screen]]\nkind = \"summary\"", &spot))
    }

    #[test]
    fn spot_exercise_hides_the_line_and_checks_it() {
        let lesson = lesson_with_spot(2).unwrap();
        let at = lesson.screens.len() - 2;
        assert!(matches!(lesson.screens[at], Screen::Spot(_)));

        // Интерфейс получает код, но не номер строки и не ответ компилятора.
        let view = serde_json::to_string(&lesson.view(1).screens[at]).unwrap();
        assert!(view.contains("\"kind\":\"spot\""));
        assert!(!view.contains("expected"));
        assert!(!view.contains("\"line\""));

        let wrong = lesson.check(at, &Answer::Spot { line: 3 }).unwrap();
        assert!(!wrong.correct);
        assert_eq!(wrong.error, None);

        let right = lesson.check(at, &Answer::Spot { line: 2 }).unwrap();
        assert!(right.correct);
        assert!(right.error.unwrap().contains("main.rs:2:20"));

        // Строки с таким номером в программе нет.
        assert!(lesson.check(at, &Answer::Spot { line: 9 }).is_err());
        assert!(lesson.check(at, &Answer::Spot { line: 0 }).is_err());
    }

    #[test]
    fn spot_exercise_must_agree_with_the_compiler() {
        // В уроке записана строка 3, а компилятор показывает на строку 2.
        let problem = lesson_with_spot(3).unwrap_err();
        assert!(problem.contains("должен указывать на строку 3"), "{problem}");
        // Строки 7 в программе нет.
        assert!(lesson_with_spot(7).unwrap_err().contains("в программе нет"));
    }

    #[test]
    fn spot_exercise_is_an_example_that_must_not_compile() {
        let lesson = lesson_with_spot(2).unwrap();
        let example = lesson.examples().into_iter().last().unwrap();
        assert!(!example.compiles);
        assert!(example.error.unwrap().contains("expected `;`"));
        assert_eq!(lesson.exercise_count(), sample().exercise_count() + 1);
    }
}
