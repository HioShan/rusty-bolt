//! Прогресс ученика: что пройдено, в какие дни шли занятия, какая сейчас серия
//! дней, насколько заржавел Rusty и какие достижения получены.
//!
//! Здесь только расчёты: ни файлов, ни часов. Файлом занимается `store.rs`, а
//! сегодняшний день приходит снаружи, из интерфейса: стандартная библиотека Rust
//! не знает часового пояса устройства, а окно приложения знает. Поэтому любой
//! расчёт отсюда можно проверить тестом с какой угодно датой.
//!
//! Главное правило: прогресс только растёт. Пройденный урок остаётся пройденным,
//! день с занятием — днём с занятием, достижение — полученным. Поэтому прогресс
//! с двух устройств можно сложить (`Progress::merge`) и ничего не потерять.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::lesson::LessonCard;
use crate::library::AchievementText;

// --- День ------------------------------------------------------------------

/// День календаря. В файле и в интерфейсе записан как «2026-12-08».
///
/// Порядок полей важен: дни сравниваются сначала по году, потом по месяцу,
/// потом по числу. Это сравнение Rust выводит сам (`PartialOrd`, `Ord`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Day {
    year: u32,
    month: u32,
    day: u32,
}

/// Високосный ли год: в таком году в феврале 29 дней.
fn is_leap(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Сколько дней в месяце.
fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Day {
    /// Читает день из текста вида «2026-12-08».
    pub fn parse(text: &str) -> Result<Day, String> {
        let wrong = || format!("«{text}» — не день: нужна запись вида «2026-12-08»");

        let parts: Vec<&str> = text.split('-').collect();
        let [year, month, day] = parts.as_slice() else {
            return Err(wrong());
        };
        // В каждой части — только цифры: 4, 2 и 2.
        let digits = |part: &str, count: usize| part.len() == count && part.bytes().all(|byte| byte.is_ascii_digit());
        if !digits(year, 4) || !digits(month, 2) || !digits(day, 2) {
            return Err(wrong());
        }
        let year: u32 = year.parse().map_err(|_| wrong())?;
        let month: u32 = month.parse().map_err(|_| wrong())?;
        let day: u32 = day.parse().map_err(|_| wrong())?;

        // Счёт дней ниже начинается с 1970 года, более ранние даты приложению не нужны.
        if year < 1970 || !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
            return Err(wrong());
        }
        Ok(Day { year, month, day })
    }

    /// Порядковый номер дня: сколько дней прошло с 1 января 1970 года.
    ///
    /// По номерам удобно считать: разность двух номеров — это сколько дней между
    /// датами, даже если между ними конец месяца или года.
    pub fn number(self) -> i64 {
        let mut days: i64 = 0;
        for year in 1970..self.year {
            days += if is_leap(year) { 366 } else { 365 };
        }
        for month in 1..self.month {
            days += i64::from(days_in_month(self.year, month));
        }
        days + i64::from(self.day) - 1
    }
}

impl fmt::Display for Day {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

// Эти два блока нужны библиотеке serde: с ними день сам превращается в текст
// при записи в файл и обратно при чтении.
impl TryFrom<String> for Day {
    type Error = String;

    fn try_from(text: String) -> Result<Day, String> {
        Day::parse(&text)
    }
}

impl From<Day> for String {
    fn from(day: Day) -> String {
        day.to_string()
    }
}

// --- Что хранится ------------------------------------------------------------

/// Запись о пройденном уроке.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LessonRecord {
    /// Когда урок пройден впервые.
    pub first_day: Day,
    /// Когда урок пройден в последний раз.
    pub last_day: Day,
    /// Сколько раз урок пройден до итога.
    pub times: u32,
    /// Лучший результат: сколько упражнений решено с первой попытки.
    pub best: u32,
    /// Сколько в уроке было упражнений, когда его проходили в последний раз.
    pub exercises: u32,
}

/// Место, на котором урок закрыли, не дойдя до итога.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    /// Число, которым были перемешаны варианты ответов. С тем же числом урок
    /// откроется точно таким же, и сохранённые ответы встанут на свои места.
    pub seed: u64,
    /// Отпечаток урока (`Lesson::stamp`). Если урок с тех пор изменился,
    /// сохранённое место к нему уже не подходит.
    pub stamp: u64,
    /// Номер экрана, на котором остановились. Счёт с нуля.
    pub index: usize,
    /// Сколько в уроке экранов.
    pub screens: usize,
    /// Что ученик успел ответить. Эти данные понимает только интерфейс
    /// (src/lib/lesson/progress.ts); Rust хранит их как есть.
    pub state: serde_json::Value,
}

const REVIEW_DAYS: [i64; 5] = [1, 3, 7, 14, 30];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ReviewMark {
    day: Day,
    level: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReviewView {
    pub remaining: i64,
    pub level: usize,
}

/// Независимая от прохождений оценка. При пересдаче заменяется целиком.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Placement {
    pub revision: u64,
    pub known: BTreeSet<String>,
}

/// Всё, что приложение помнит об ученике. Так прогресс лежит в файле.
///
/// `#[serde(default)]`: если какого-то поля в файле нет (файл от старой версии),
/// оно просто будет пустым.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub placement: Option<Placement>,
    /// Первый ответ в плановом повторении каждого урока.
    pub reviews: BTreeMap<String, ReviewMark>,
    /// Пройденные уроки: имя урока → запись о нём.
    pub lessons: BTreeMap<String, LessonRecord>,
    /// Дни, в которые был пройден хотя бы один урок.
    ///
    /// Хранится список дней, а не счётчик серии: списки с двух устройств
    /// складываются без конфликтов, а серию всегда можно посчитать заново.
    pub days: BTreeSet<Day>,
    /// Полученные достижения: имя достижения → день, когда оно получено.
    pub achievements: BTreeMap<String, Day>,
    /// Уроки, брошенные посередине: имя урока → место.
    pub places: BTreeMap<String, Place>,
    /// Последние общие версии черновиков для текущей пары устройств.
    pub shared_places: BTreeMap<String, u64>,
}

// --- Серия дней и ржавчина ---------------------------------------------------

/// Серия дней: сколько дней подряд идут занятия.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Streak {
    /// Текущая серия. Она жива, если последнее занятие было сегодня или вчера:
    /// сегодняшний день ещё не кончился, и урок можно успеть пройти.
    pub current: u32,
    /// Самая длинная серия за всё время.
    pub best: u32,
    /// Было ли занятие сегодня.
    pub today: bool,
    /// Сколько дней прошло с последнего занятия: 0 — занимались сегодня,
    /// 1 — вчера. Пусто, если занятий ещё не было.
    pub gap: Option<u32>,
}

/// Считает серию дней по списку дней с занятиями.
pub fn streak(days: &BTreeSet<Day>, today: Day) -> Streak {
    // Самая длинная серия: идём по дням от старых к новым и считаем, сколько
    // их идёт подряд. BTreeSet всегда отдаёт дни по порядку.
    let mut best = 0;
    let mut run = 0;
    let mut previous: Option<Day> = None;
    for &day in days {
        let next_in_row = previous.is_some_and(|earlier| day.number() - earlier.number() == 1);
        run = if next_in_row { run + 1 } else { 1 };
        best = best.max(run);
        previous = Some(day);
    }

    // Последний день с занятием. Дни «из будущего» не считаем: они появляются,
    // если на устройстве переводили часы.
    let last = days.range(..=today).next_back().copied();
    let gap = last.map(|day| (today.number() - day.number()) as u32);

    // Текущая серия: от последнего дня назад, пока дни идут подряд.
    let mut current = 0;
    if let Some(last) = last {
        if gap.is_some_and(|gap| gap <= 1) {
            let mut expected = last.number();
            for day in days.range(..=last).rev() {
                if day.number() != expected {
                    break;
                }
                current += 1;
                expected -= 1;
            }
        }
    }

    Streak { current, best, today: gap == Some(0), gap }
}

/// Уровень ржавчины Rusty: от 0 (блестит) до 3 (совсем ржавый).
///
/// Ржавчина — только внешний вид. Она ничего не отнимает и сходит за один урок.
///
/// - занимались сегодня — 0, блестит;
/// - вчера — 1, ржавый только кончик;
/// - дальше с каждым пропущенным днём ржавчины больше, и через неделю — 3;
/// - занятий ещё не было — 1: новый Rusty выглядит обычно.
pub fn rust_level(gap: Option<u32>) -> f32 {
    match gap {
        None => 1.0,
        Some(0) => 0.0,
        Some(days) => (1.0 + (days as f32 - 1.0) / 3.0).min(3.0),
    }
}

// --- Урок пройден ------------------------------------------------------------

/// Что интерфейс сообщает, когда ученик дошёл до итога урока.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Report {
    /// Имя урока.
    pub lesson: String,
    /// Сегодняшний день по часам устройства: «2026-12-08».
    pub today: String,
    /// Сколько в уроке упражнений.
    pub exercises: u32,
    /// Сколько из них решено с первой попытки.
    pub first_try: u32,
    /// Сколько программ ученик написал сам в «Напиши код», не пропуская упражнение.
    pub written: u32,
}

/// Что изменилось от того, что урок пройден.
#[derive(Debug, Clone, PartialEq)]
pub struct Finished {
    /// Достижения, полученные только что. Имена, по порядку из файла достижений.
    pub earned: Vec<String>,
    /// Какой была серия дней до этого урока.
    pub streak_before: Streak,
}

impl Progress {
    fn schedule(&self, lesson: &str, record: &LessonRecord, today: Day) -> ReviewView {
        let mark = self.reviews.get(lesson).filter(|m| m.day >= record.last_day);
        let day = mark.map_or(record.last_day, |m| m.day);
        let level = mark.map_or(0, |m| usize::from(m.level)).min(REVIEW_DAYS.len() - 1);
        ReviewView { remaining: day.number() + REVIEW_DAYS[level] - today.number(), level }
    }

    pub fn review_answer(&mut self, lesson: &str, today: Day, correct: bool) -> bool {
        let Some(record) = self.lessons.get(lesson) else { return false };
        let schedule = self.schedule(lesson, record, today);
        if schedule.remaining > 0 {
            return false;
        }
        let level = if correct { (schedule.level + 1).min(REVIEW_DAYS.len() - 1) } else { 0 };
        self.reviews.insert(lesson.to_string(), ReviewMark { day: today, level: level as u8 });
        true
    }

    /// Записывает, что урок пройден, и выдаёт новые достижения.
    ///
    /// `course` — все уроки курса: по ним видно, пройден ли сезон целиком.
    /// `known` — имена достижений, которые есть в приложении.
    pub fn finish_lesson(&mut self, report: &Report, course: &[LessonCard], known: &[AchievementText]) -> Result<Finished, String> {
        let today = Day::parse(&report.today)?;
        let streak_before = streak(&self.days, today);

        match self.lessons.get_mut(&report.lesson) {
            Some(record) => {
                record.last_day = record.last_day.max(today);
                record.times += 1;
                record.best = record.best.max(report.first_try);
                record.exercises = report.exercises;
            }
            None => {
                let record = LessonRecord {
                    first_day: today,
                    last_day: today,
                    times: 1,
                    best: report.first_try,
                    exercises: report.exercises,
                };
                self.lessons.insert(report.lesson.clone(), record);
            }
        }
        self.days.insert(today);
        // Урок дошёл до итога: место «на чём остановился» больше не нужно.
        self.places.remove(&report.lesson);

        let facts = Facts { today, course, report: Some(report), gap_before: streak_before.gap };
        let earned = self.award(&facts, known);
        Ok(Finished { earned, streak_before })
    }

    /// Проверяет все достижения и записывает те, условие которых выполнено.
    /// Возвращает имена только что полученных.
    pub fn award(&mut self, facts: &Facts, known: &[AchievementText]) -> Vec<String> {
        let mut earned = Vec::new();
        for achievement in known {
            if self.achievements.contains_key(&achievement.id) {
                continue;
            }
            if self.holds(&achievement.id, facts) == Some(true) {
                self.achievements.insert(achievement.id.clone(), facts.today);
                earned.push(achievement.id.clone());
            }
        }
        earned
    }

    /// Выполнено ли условие достижения `id`. Пусто, если такого достижения нет.
    ///
    /// Названия и описания достижений лежат в `content/<язык>/achievements.toml`.
    /// Здесь — только условия. Описание в файле должно говорить то же, что условие.
    pub fn holds(&self, id: &str, facts: &Facts) -> Option<bool> {
        let report = facts.report;
        let streak = streak(&self.days, facts.today);
        // Серия считается по лучшей: достижение не пропадёт, если прогресс пришёл
        // с другого устройства, где серия уже кончилась.
        let streak_of = |days: u32| streak.current.max(streak.best) >= days;

        let holds = match id {
            // Пройден хотя бы один урок.
            "first-lesson" => !self.lessons.is_empty(),
            // Все упражнения урока — с первой попытки.
            "clean-run" => report.is_some_and(|report| report.exercises > 0 && report.first_try == report.exercises),
            // Программа в «Напиши код» написана самостоятельно.
            "own-code" => report.is_some_and(|report| report.written > 0),
            "streak-3" => streak_of(3),
            "streak-7" => streak_of(7),
            "streak-30" => streak_of(30),
            // Два разных урока за один день.
            "two-a-day" => self.lessons.values().filter(|record| record.last_day == facts.today).count() >= 2,
            // Уже пройденный урок пройден ещё раз.
            "again" => self.lessons.values().any(|record| record.times >= 2),
            // Занятие после перерыва в неделю или дольше.
            "comeback" => report.is_some() && facts.gap_before.is_some_and(|gap| gap >= 7),
            // «project-0», «project-1» и так далее: мини-проект сезона пройден только что,
            // и ни один его шаг не пропущен — все программы ученик написал сам.
            _ if id.starts_with("project-") => {
                let season: u32 = id.strip_prefix("project-")?.parse().ok()?;
                report.is_some_and(|report| {
                    facts.course.iter().any(|lesson| {
                        lesson.project
                            && lesson.season == season
                            && lesson.id == report.lesson
                            && lesson.writing > 0
                            && report.written as usize >= lesson.writing
                    })
                })
            }
            _ => {
                // «season-0», «season-1» и так далее: пройдены все уроки сезона.
                let season: u32 = id.strip_prefix("season-")?.parse().ok()?;
                let mut lessons = facts.course.iter().filter(|lesson| lesson.season == season).peekable();
                // Сезон без уроков пройти нельзя.
                lessons.peek().is_some() && lessons.all(|lesson| self.lessons.contains_key(&lesson.id))
            }
        };
        Some(holds)
    }

    /// Прибавляет прогресс с другого устройства. Ничего не теряется: списки
    /// складываются, а там, где запись об одном и том же, берётся лучшее.
    pub fn merge(&mut self, other: &Progress) {
        // Даже при одинаковом времени оба устройства выберут один и тот же результат.
        if other.placement > self.placement {
            self.placement.clone_from(&other.placement);
        }
        for (id, theirs) in &other.lessons {
            match self.lessons.get_mut(id) {
                Some(ours) => {
                    // Количество упражнений берём у того, кто проходил урок позже.
                    if theirs.last_day > ours.last_day {
                        ours.exercises = theirs.exercises;
                    }
                    ours.first_day = ours.first_day.min(theirs.first_day);
                    ours.last_day = ours.last_day.max(theirs.last_day);
                    // Не сумма: иначе повторный перенос того же прогресса удвоил бы счёт.
                    ours.times = ours.times.max(theirs.times);
                    ours.best = ours.best.max(theirs.best);
                }
                None => {
                    self.lessons.insert(id.clone(), theirs.clone());
                }
            }
        }
        // Если устройства разошлись в ответах за один день, повторим тему раньше.
        for (id, &mark) in &other.reviews {
            if self.lessons.contains_key(id) {
                let current = self.reviews.entry(id.clone()).or_insert(mark);
                if mark.day > current.day || (mark.day == current.day && mark.level < current.level) {
                    *current = mark;
                }
            }
        }
        self.days.extend(other.days.iter().copied());
        for (id, &day) in &other.achievements {
            let ours = self.achievements.entry(id.clone()).or_insert(day);
            *ours = (*ours).min(day);
        }
        // Места в брошенных уроках остаются свои: они нужны только на этом устройстве.
    }

    /// Принимает отметки из прежней версии приложения: там хранилось только
    /// «имя урока → день, когда он пройден впервые».
    pub fn adopt_marks(&mut self, marks: &BTreeMap<String, String>) {
        for (id, day) in marks {
            // Запись с непонятной датой пропускаем: остальные от этого не пострадают.
            let Ok(day) = Day::parse(day) else { continue };
            self.days.insert(day);
            self.lessons.entry(id.clone()).or_insert(LessonRecord {
                first_day: day,
                last_day: day,
                times: 1,
                best: 0,
                exercises: 0,
            });
        }
    }

    /// Собирает то, что показывает интерфейс.
    pub fn view(&self, today: Day, known: &[AchievementText]) -> ProgressView {
        let streak = streak(&self.days, today);
        ProgressView {
            known: self.placement.as_ref().map(|test| test.known.clone()),
            reviews: self.lessons.iter()
                .map(|(id, record)| (id.clone(), self.schedule(id, record, today)))
                .collect(),
            lessons: self.lessons.clone(),
            days: self.days.iter().copied().collect(),
            streak,
            rust: rust_level(streak.gap),
            achievements: known
                .iter()
                .map(|text| AchievementView {
                    id: text.id.clone(),
                    title: text.title.clone(),
                    about: text.about.clone(),
                    day: self.achievements.get(&text.id).copied(),
                })
                .collect(),
            places: self
                .places
                .iter()
                .map(|(id, place)| (id.clone(), PlaceMark { index: place.index, screens: place.screens }))
                .collect(),
            problem: None,
        }
    }
}

/// То, по чему проверяются условия достижений.
#[derive(Debug, Clone, Copy)]
pub struct Facts<'a> {
    /// Сегодняшний день.
    pub today: Day,
    /// Все уроки курса.
    pub course: &'a [LessonCard],
    /// Отчёт о только что пройденном уроке. Пусто, если проверка идёт не после урока.
    pub report: Option<&'a Report>,
    /// Сколько дней прошло с прошлого занятия до этого урока.
    pub gap_before: Option<u32>,
}

// --- Что получает интерфейс --------------------------------------------------

/// Достижение для экрана: название, описание и день, когда оно получено.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AchievementView {
    pub id: String,
    pub title: String,
    /// За что оно даётся.
    pub about: String,
    /// Когда получено. Пусто — ещё не получено.
    pub day: Option<Day>,
}

/// Пометка «этот урок брошен на таком-то экране».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PlaceMark {
    pub index: usize,
    pub screens: usize,
}

/// Прогресс в том виде, в каком его показывает интерфейс.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProgressView {
    pub known: Option<BTreeSet<String>>,
    pub reviews: BTreeMap<String, ReviewView>,
    pub lessons: BTreeMap<String, LessonRecord>,
    /// Дни с занятиями, от старых к новым.
    pub days: Vec<Day>,
    pub streak: Streak,
    /// Уровень ржавчины Rusty, от 0 до 3.
    pub rust: f32,
    /// Все достижения по порядку: и полученные, и те, что ещё впереди.
    pub achievements: Vec<AchievementView>,
    /// Уроки, брошенные посередине.
    pub places: BTreeMap<String, PlaceMark>,
    /// Почему прогресс не сохраняется в файл. Пусто, если всё в порядке.
    pub problem: Option<String>,
}

// --- Перенос на другое устройство -------------------------------------------

/// Слово, по которому приложение узнаёт свой код прогресса.
const EXPORT_MARK: &str = "rusty-bolt";

/// Прогресс в виде, пригодном для переноса: с пометкой, чьё это.
#[derive(Debug, Serialize, Deserialize)]
struct Parcel {
    app: String,
    progress: Progress,
}

impl Progress {
    /// Превращает прогресс в текст, который можно перенести на другое устройство.
    pub fn export(&self) -> Result<String, String> {
        self.backup(false)
    }

    /// Черновики с кодом попадают только в явно выбранную полную копию.
    pub fn backup(&self, drafts: bool) -> Result<String, String> {
        let mut progress = self.clone();
        if !drafts {
            progress.places.clear();
        }
        progress.shared_places.clear();
        let parcel = Parcel { app: EXPORT_MARK.to_string(), progress };
        let text = serde_json::to_string(&parcel).map_err(|error| format!("не получилось собрать код прогресса: {error}"))?;
        if text.len() > 2 * 1024 * 1024 {
            return Err("Для передачи доступно до 2 МБ.".into());
        }
        Ok(text)
    }

    /// Читает прогресс из текста, собранного функцией `export`.
    pub fn import(text: &str) -> Result<Progress, String> {
        let mut progress = Self::read_backup(text)?;
        progress.places.clear();
        Ok(progress)
    }

    pub fn read_backup(text: &str) -> Result<Progress, String> {
        if text.len() > 2 * 1024 * 1024 {
            return Err("Для передачи доступно до 2 МБ.".into());
        }
        let wrong = "Это не похоже на код прогресса Rusty Bolt. Скопируй код целиком и вставь ещё раз.";
        let parcel: Parcel = serde_json::from_str(text.trim()).map_err(|_| wrong.to_string())?;
        if parcel.app != EXPORT_MARK {
            return Err(wrong.to_string());
        }
        let mut progress = parcel.progress;
        progress.shared_places.clear();
        Ok(progress)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> Day {
        Day::parse(text).unwrap()
    }

    fn days(texts: &[&str]) -> BTreeSet<Day> {
        texts.iter().map(|text| day(text)).collect()
    }

    /// Урок для проверок: в сезоне `season`.
    fn card(id: &str, season: u32) -> LessonCard {
        LessonCard { id: id.to_string(), season, number: 1, title: id.to_string(), idea: String::new(), exercises: 6, writing: 1, project: false }
    }

    /// Достижения для проверок: те же имена, что в настоящем файле.
    fn known() -> Vec<AchievementText> {
        ["first-lesson", "clean-run", "own-code", "streak-3", "streak-7", "streak-30", "two-a-day", "again", "comeback", "season-0"]
            .iter()
            .map(|id| AchievementText { id: id.to_string(), title: id.to_string(), about: id.to_string() })
            .collect()
    }

    /// Отчёт об уроке `lesson`, пройденном в день `today`: 6 упражнений, `first_try` с первой попытки.
    fn report(lesson: &str, today: &str, first_try: u32) -> Report {
        Report { lesson: lesson.to_string(), today: today.to_string(), exercises: 6, first_try, written: 0 }
    }

    #[test]
    fn reviews_follow_the_calendar_and_survive_transfer() {
        let mut p: Progress = serde_json::from_str("{}").unwrap();
        p.adopt_marks(&BTreeMap::from([("a".into(), "2028-02-28".into())]));
        assert!(!p.review_answer("a", day("2028-02-28"), true));
        assert!(p.review_answer("a", day("2028-02-29"), true));
        assert_eq!(p.view(day("2028-03-01"), &[]).reviews["a"].remaining, 2);
        let mut peer = Progress::import(&p.export().unwrap()).unwrap();
        assert!(peer.review_answer("a", day("2028-03-03"), false));
        assert!(!peer.review_answer("a", day("2028-03-03"), true));
        assert!(p.review_answer("a", day("2028-03-03"), true));
        assert_eq!(p.view(day("2028-03-03"), &[]).reviews["a"].remaining, 7);
        p.merge(&peer);
        peer.merge(&p);
        assert_eq!(p, peer);
        assert_eq!(p.view(day("2028-03-03"), &[]).reviews["a"].remaining, 1);
        assert_eq!(p.days.len(), 1);
    }

    #[test]
    fn reads_and_writes_a_day() {
        let parsed = day("2026-12-08");
        assert_eq!(parsed.to_string(), "2026-12-08");
        assert!(day("2026-12-08") < day("2026-12-09"));
        assert!(day("2026-12-31") < day("2027-01-01"));
    }

    #[test]
    fn rejects_text_that_is_not_a_day() {
        for wrong in ["", "сегодня", "2026-13-01", "2026-02-30", "2026-2-3", "2026-12-08 ", "26-12-08", "2026/12/08", "2026-+1-08", "1969-12-31"] {
            assert!(Day::parse(wrong).is_err(), "«{wrong}» принято за день");
        }
        // 29 февраля бывает только в високосном году.
        assert!(Day::parse("2028-02-29").is_ok());
        assert!(Day::parse("2027-02-29").is_err());
    }

    #[test]
    fn counts_days_between_dates() {
        assert_eq!(day("1970-01-01").number(), 0);
        assert_eq!(day("1970-01-02").number(), 1);
        // Через границу месяца и года.
        assert_eq!(day("2026-12-01").number() - day("2026-11-30").number(), 1);
        assert_eq!(day("2027-01-01").number() - day("2026-12-31").number(), 1);
        // Через 29 февраля високосного 2028 года.
        assert_eq!(day("2028-03-01").number() - day("2028-02-28").number(), 2);
        // 8 декабря 2026 года — это 20795-й день от начала счёта.
        assert_eq!(day("2026-12-08").number(), 20795);
    }

    #[test]
    fn no_days_means_no_streak() {
        let streak = streak(&BTreeSet::new(), day("2026-12-08"));
        assert_eq!(streak, Streak { current: 0, best: 0, today: false, gap: None });
    }

    #[test]
    fn streak_counts_days_in_a_row() {
        let practiced = days(&["2026-12-06", "2026-12-07", "2026-12-08"]);
        let streak = streak(&practiced, day("2026-12-08"));
        assert_eq!(streak, Streak { current: 3, best: 3, today: true, gap: Some(0) });
    }

    #[test]
    fn streak_is_alive_until_the_end_of_the_next_day() {
        let practiced = days(&["2026-12-06", "2026-12-07"]);
        // Вчера занимались, сегодня ещё нет: серия жива.
        let alive = streak(&practiced, day("2026-12-08"));
        assert_eq!(alive, Streak { current: 2, best: 2, today: false, gap: Some(1) });
        // Пропущен целый день: серия кончилась, но лучшая помнится.
        let over = streak(&practiced, day("2026-12-09"));
        assert_eq!(over, Streak { current: 0, best: 2, today: false, gap: Some(2) });
    }

    #[test]
    fn streak_remembers_the_longest_run() {
        let practiced = days(&["2026-11-01", "2026-11-02", "2026-11-03", "2026-11-04", "2026-12-07", "2026-12-08"]);
        let streak = streak(&practiced, day("2026-12-08"));
        assert_eq!(streak.current, 2);
        assert_eq!(streak.best, 4);
    }

    #[test]
    fn streak_crosses_month_and_year_borders() {
        let practiced = days(&["2026-12-30", "2026-12-31", "2027-01-01"]);
        assert_eq!(streak(&practiced, day("2027-01-01")).current, 3);
    }

    #[test]
    fn days_from_the_future_do_not_break_the_streak() {
        // На устройстве перевели часы назад: в списке есть «завтрашний» день.
        let practiced = days(&["2026-12-07", "2026-12-08", "2026-12-09"]);
        let streak = streak(&practiced, day("2026-12-08"));
        assert_eq!(streak.current, 2);
        assert!(streak.today);
    }

    #[test]
    fn rust_grows_with_missed_days_and_stops_at_three() {
        assert_eq!(rust_level(Some(0)), 0.0);
        assert_eq!(rust_level(Some(1)), 1.0);
        assert_eq!(rust_level(Some(4)), 2.0);
        assert_eq!(rust_level(Some(7)), 3.0);
        assert_eq!(rust_level(Some(365)), 3.0);
        // Новый ученик: Rusty выглядит обычно.
        assert_eq!(rust_level(None), 1.0);
        // Чем дольше перерыв, тем больше ржавчины.
        for gap in 1..10 {
            assert!(rust_level(Some(gap + 1)) >= rust_level(Some(gap)));
        }
    }

    #[test]
    fn finishing_a_lesson_is_remembered() {
        let mut progress = Progress::default();
        let course = [card("a", 0), card("b", 0)];
        progress.finish_lesson(&report("a", "2026-12-08", 4), &course, &known()).unwrap();

        let record = &progress.lessons["a"];
        assert_eq!(record.first_day, day("2026-12-08"));
        assert_eq!(record.times, 1);
        assert_eq!(record.best, 4);
        assert!(progress.days.contains(&day("2026-12-08")));
    }

    #[test]
    fn repeating_a_lesson_keeps_the_first_day_and_the_best_result() {
        let mut progress = Progress::default();
        let course = [card("a", 0), card("b", 0)];
        progress.finish_lesson(&report("a", "2026-12-08", 5), &course, &known()).unwrap();
        progress.finish_lesson(&report("a", "2026-12-10", 3), &course, &known()).unwrap();

        let record = &progress.lessons["a"];
        assert_eq!(record.first_day, day("2026-12-08"));
        assert_eq!(record.last_day, day("2026-12-10"));
        assert_eq!(record.times, 2);
        assert_eq!(record.best, 5);
    }

    #[test]
    fn finishing_a_lesson_forgets_the_place_in_it() {
        let mut progress = Progress::default();
        let place = Place { seed: 1, stamp: 2, index: 3, screens: 10, state: serde_json::Value::Null };
        progress.places.insert("a".to_string(), place);
        progress.finish_lesson(&report("a", "2026-12-08", 0), &[card("a", 0)], &known()).unwrap();
        assert!(progress.places.is_empty());
    }

    #[test]
    fn a_wrong_date_is_an_error_and_changes_nothing() {
        let mut progress = Progress::default();
        assert!(progress.finish_lesson(&report("a", "вчера", 0), &[card("a", 0)], &known()).is_err());
        assert_eq!(progress, Progress::default());
    }

    #[test]
    fn first_lesson_gives_the_first_achievement() {
        let mut progress = Progress::default();
        let course = [card("a", 0), card("b", 0)];
        let finished = progress.finish_lesson(&report("a", "2026-12-08", 4), &course, &known()).unwrap();
        assert_eq!(finished.earned, ["first-lesson"]);
        assert_eq!(progress.achievements["first-lesson"], day("2026-12-08"));
    }

    #[test]
    fn an_achievement_is_given_only_once() {
        let mut progress = Progress::default();
        let course = [card("a", 0), card("b", 0), card("c", 0)];
        progress.finish_lesson(&report("a", "2026-12-08", 4), &course, &known()).unwrap();
        let second = progress.finish_lesson(&report("b", "2026-12-20", 4), &course, &known()).unwrap();
        assert!(!second.earned.contains(&"first-lesson".to_string()));
        // День первого получения не меняется.
        assert_eq!(progress.achievements["first-lesson"], day("2026-12-08"));
    }

    #[test]
    fn all_exercises_from_the_first_try_is_a_clean_run() {
        let mut progress = Progress::default();
        let course = [card("a", 0), card("b", 0)];
        let finished = progress.finish_lesson(&report("a", "2026-12-08", 6), &course, &known()).unwrap();
        assert!(finished.earned.contains(&"clean-run".to_string()));
    }

    #[test]
    fn a_program_written_without_skipping_is_own_code() {
        let mut progress = Progress::default();
        let course = [card("a", 0), card("b", 0)];
        let mut wrote = report("a", "2026-12-08", 2);
        wrote.written = 1;
        let finished = progress.finish_lesson(&wrote, &course, &known()).unwrap();
        assert!(finished.earned.contains(&"own-code".to_string()));
    }

    #[test]
    fn three_days_in_a_row_is_a_streak_achievement() {
        let mut progress = Progress::default();
        let course = [card("a", 0), card("b", 0), card("c", 0), card("d", 0)];
        progress.finish_lesson(&report("a", "2026-12-06", 0), &course, &known()).unwrap();
        let second = progress.finish_lesson(&report("b", "2026-12-07", 0), &course, &known()).unwrap();
        assert!(!second.earned.contains(&"streak-3".to_string()));
        let third = progress.finish_lesson(&report("c", "2026-12-08", 0), &course, &known()).unwrap();
        assert!(third.earned.contains(&"streak-3".to_string()));
        assert_eq!(third.streak_before.current, 2);
    }

    #[test]
    fn two_lessons_in_one_day_and_a_repeated_lesson() {
        let mut progress = Progress::default();
        let course = [card("a", 0), card("b", 0), card("c", 0)];
        progress.finish_lesson(&report("a", "2026-12-08", 0), &course, &known()).unwrap();
        let second = progress.finish_lesson(&report("b", "2026-12-08", 0), &course, &known()).unwrap();
        assert!(second.earned.contains(&"two-a-day".to_string()));

        let again = progress.finish_lesson(&report("a", "2026-12-09", 0), &course, &known()).unwrap();
        assert!(again.earned.contains(&"again".to_string()));
    }

    #[test]
    fn the_same_lesson_twice_a_day_is_not_two_lessons() {
        let mut progress = Progress::default();
        let course = [card("a", 0), card("b", 0)];
        progress.finish_lesson(&report("a", "2026-12-08", 0), &course, &known()).unwrap();
        let again = progress.finish_lesson(&report("a", "2026-12-08", 0), &course, &known()).unwrap();
        assert!(!again.earned.contains(&"two-a-day".to_string()));
    }

    #[test]
    fn coming_back_after_a_week_is_rewarded() {
        let mut progress = Progress::default();
        let course = [card("a", 0), card("b", 0), card("c", 0)];
        progress.finish_lesson(&report("a", "2026-12-01", 0), &course, &known()).unwrap();
        // Через шесть дней — ещё не «перерыв в неделю».
        let soon = progress.clone().finish_lesson(&report("b", "2026-12-07", 0), &course, &known()).unwrap();
        assert!(!soon.earned.contains(&"comeback".to_string()));
        let later = progress.finish_lesson(&report("b", "2026-12-08", 0), &course, &known()).unwrap();
        assert!(later.earned.contains(&"comeback".to_string()));
    }

    #[test]
    fn a_whole_season_is_an_achievement() {
        let mut progress = Progress::default();
        // В сезоне 0 два урока, третий урок — из сезона 1.
        let course = [card("a", 0), card("b", 0), card("c", 1)];
        let first = progress.finish_lesson(&report("a", "2026-12-08", 0), &course, &known()).unwrap();
        assert!(!first.earned.contains(&"season-0".to_string()));
        let second = progress.finish_lesson(&report("b", "2026-12-09", 0), &course, &known()).unwrap();
        assert!(second.earned.contains(&"season-0".to_string()));
    }

    #[test]
    fn a_project_written_by_hand_is_an_achievement() {
        let mut known = known();
        known.push(AchievementText { id: "project-0".to_string(), title: String::new(), about: String::new() });
        // В проекте три шага «Напиши код».
        let project = LessonCard { writing: 3, project: true, ..card("p", 0) };
        let course = [card("a", 0), project];
        let earned = |progress: &mut Progress, report: &Report| {
            progress.finish_lesson(report, &course, &known).unwrap().earned.contains(&"project-0".to_string())
        };

        // Обычный урок проектом не считается, сколько бы программ в нём ни написали.
        let mut progress = Progress::default();
        assert!(!earned(&mut progress, &Report { written: 3, ..report("a", "2026-12-08", 0) }));
        // Один шаг проекта пропущен — достижения ещё нет.
        assert!(!earned(&mut progress, &Report { written: 2, ..report("p", "2026-12-08", 0) }));
        // Все шаги написаны самостоятельно.
        assert!(earned(&mut progress, &Report { written: 3, ..report("p", "2026-12-08", 0) }));
    }

    #[test]
    fn unknown_achievement_has_no_condition() {
        let progress = Progress::default();
        let facts = Facts { today: day("2026-12-08"), course: &[], report: None, gap_before: None };
        assert_eq!(progress.holds("no-such-thing", &facts), None);
        assert_eq!(progress.holds("season-х", &facts), None);
        // Сезон, в котором нет уроков, пройти нельзя.
        assert_eq!(progress.holds("season-5", &facts), Some(false));
    }

    #[test]
    fn merge_loses_nothing() {
        let course = [card("a", 0), card("b", 0), card("c", 0)];
        let mut phone = Progress::default();
        phone.finish_lesson(&report("a", "2026-12-05", 2), &course, &known()).unwrap();
        phone.finish_lesson(&report("b", "2026-12-06", 6), &course, &known()).unwrap();
        let mut computer = Progress::default();
        computer.finish_lesson(&report("a", "2026-12-07", 5), &course, &known()).unwrap();
        computer.finish_lesson(&report("c", "2026-12-08", 1), &course, &known()).unwrap();

        let mut both = computer.clone();
        both.merge(&phone);

        assert_eq!(both.lessons.len(), 3);
        // Урок «a» пройден на обоих устройствах: день — самый ранний, результат — лучший.
        assert_eq!(both.lessons["a"].first_day, day("2026-12-05"));
        assert_eq!(both.lessons["a"].last_day, day("2026-12-07"));
        assert_eq!(both.lessons["a"].best, 5);
        assert_eq!(both.days.len(), 4);
        assert_eq!(streak(&both.days, day("2026-12-08")).current, 4);
        // Достижение получено на обоих: остаётся более ранний день.
        assert_eq!(both.achievements["first-lesson"], day("2026-12-05"));
        assert!(both.achievements.contains_key("clean-run"));

        // Повторный перенос того же прогресса ничего не меняет.
        let once = both.clone();
        both.merge(&phone);
        assert_eq!(both, once);
        // И порядок, в котором складывают, не важен.
        let mut other_way = phone.clone();
        other_way.merge(&computer);
        assert_eq!(other_way.lessons, once.lessons);
        assert_eq!(other_way.days, once.days);
        assert_eq!(other_way.achievements, once.achievements);
    }

    #[test]
    fn adopts_marks_from_the_previous_version() {
        let mut progress = Progress::default();
        let marks = BTreeMap::from([
            ("a".to_string(), "2026-12-08".to_string()),
            ("b".to_string(), "какой-то день".to_string()),
        ]);
        progress.adopt_marks(&marks);
        assert_eq!(progress.lessons.len(), 1);
        assert_eq!(progress.lessons["a"].first_day, day("2026-12-08"));
        assert!(progress.days.contains(&day("2026-12-08")));

        // Запись о том же уроке, уже пройденном в новой версии, не портится.
        progress.lessons.get_mut("a").unwrap().best = 6;
        progress.adopt_marks(&marks);
        assert_eq!(progress.lessons["a"].best, 6);
    }

    #[test]
    fn export_and_import_give_the_same_progress() {
        let course = [card("a", 0), card("b", 0)];
        let mut progress = Progress::default();
        progress.finish_lesson(&report("a", "2026-12-08", 6), &course, &known()).unwrap();
        let place = Place { seed: 1, stamp: 2, index: 3, screens: 10, state: serde_json::Value::Null };
        progress.places.insert("b".to_string(), place);

        let text = progress.export().unwrap();
        let back = Progress::import(&format!("  {text}\n")).unwrap();
        assert_eq!(back.lessons, progress.lessons);
        assert_eq!(back.days, progress.days);
        assert_eq!(back.achievements, progress.achievements);
        // Место в брошенном уроке на другое устройство не едет.
        assert!(back.places.is_empty());
    }

    #[test]
    fn import_rejects_foreign_text() {
        assert!(Progress::import("").is_err());
        assert!(Progress::import("привет").is_err());
        assert!(Progress::import("{}").is_err());
        assert!(Progress::import(r#"{"app":"other","progress":{}}"#).is_err());
        // День с ошибкой — тоже отказ: такой прогресс не собирало это приложение.
        assert!(Progress::import(r#"{"app":"rusty-bolt","progress":{"days":["2026-99-99"]}}"#).is_err());
        assert!(Progress::import(r#"{"app":"rusty-bolt","progress":{}}"#).is_ok());
    }

    #[test]
    fn view_lists_all_achievements_with_days_of_the_earned_ones() {
        let course = [card("a", 0), card("b", 0)];
        let mut progress = Progress::default();
        progress.finish_lesson(&report("a", "2026-12-08", 0), &course, &known()).unwrap();

        let view = progress.view(day("2026-12-09"), &known());
        assert_eq!(view.achievements.len(), known().len());
        assert_eq!(view.achievements[0].id, "first-lesson");
        assert_eq!(view.achievements[0].day, Some(day("2026-12-08")));
        assert_eq!(view.achievements[1].day, None);
        // Вчера занимались, сегодня ещё нет: серия жива, Rusty чуть заржавел.
        assert_eq!(view.streak.current, 1);
        assert_eq!(view.rust, 1.0);
    }

    #[test]
    fn a_day_is_stored_as_text() {
        let json = serde_json::to_string(&day("2026-12-08")).unwrap();
        assert_eq!(json, r#""2026-12-08""#);
        assert_eq!(serde_json::from_str::<Day>(&json).unwrap(), day("2026-12-08"));
        assert!(serde_json::from_str::<Day>(r#""2026-13-40""#).is_err());
    }
}
