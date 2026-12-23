//! Библиотека уроков: все файлы из папки `content`, встроенные в приложение.
//!
//! Уроки лежат в репозитории как обычные текстовые файлы (папка `content` рядом
//! с `src-tauri`). При сборке вся папка целиком попадает внутрь приложения,
//! поэтому на телефоне и на компьютере уроки доступны без интернета и без
//! отдельных файлов рядом с программой.
//!
//! Кроме уроков в папке языка лежат два файла: `seasons.toml` с названиями
//! сезонов и `achievements.toml` с названиями и описаниями достижений.

use std::sync::OnceLock;

use include_dir::{include_dir, Dir};
use serde::{Deserialize, Serialize};

use crate::lesson::Lesson;

/// Папка `content`, встроенная в приложение во время сборки.
static CONTENT: Dir = include_dir!("$CARGO_MANIFEST_DIR/../content");

/// Язык исходной структуры курса.
const LANGUAGE: &str = "ru";

/// Имя файла с названиями сезонов. Это не урок, поэтому среди уроков он не читается.
const SEASONS_FILE: &str = "seasons.toml";

/// Имя файла с названиями достижений. Это тоже не урок.
const ACHIEVEMENTS_FILE: &str = "achievements.toml";

/// Сезон курса: номер и название. Так он записан в файле и так уходит в интерфейс.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Season {
    pub number: u32,
    pub title: String,
}

/// Файл `seasons.toml` целиком: список сезонов.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SeasonsFile {
    #[serde(rename = "season")]
    seasons: Vec<Season>,
}

/// Достижение: имя, название и описание. Так оно записано в файле.
///
/// Условие, за которое достижение даётся, записано не здесь, а в коде:
/// `Progress::holds` в файле `progress.rs`. Связывает их имя (`id`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AchievementText {
    pub id: String,
    /// Название достижения.
    pub title: String,
    /// За что оно даётся.
    pub about: String,
}

/// Файл `achievements.toml` целиком: список достижений.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AchievementsFile {
    #[serde(rename = "achievement")]
    achievements: Vec<AchievementText>,
}

/// Уроки читаются из файлов один раз, при первом обращении, и дальше хранятся здесь.
static LESSONS: OnceLock<Result<Vec<Lesson>, String>> = OnceLock::new();

/// Названия сезонов тоже читаются один раз.
static SEASONS: OnceLock<Result<Vec<Season>, String>> = OnceLock::new();

/// И достижения.
static ACHIEVEMENTS: OnceLock<Result<Vec<AchievementText>, String>> = OnceLock::new();

/// Все уроки по порядку: сначала по сезону, потом по номеру.
///
/// Если хотя бы один файл урока составлен с ошибкой, возвращает её описание.
pub fn lessons() -> Result<&'static [Lesson], String> {
    match LESSONS.get_or_init(|| load(false)) {
        Ok(lessons) => Ok(lessons),
        Err(error) => Err(error.clone()),
    }
}

/// Урок с данным `id`.
pub fn find(id: &str) -> Result<&'static Lesson, String> {
    lessons()?
        .iter()
        .find(|lesson| lesson.id == id)
        .ok_or_else(|| format!("урок «{id}» не найден"))
}

/// Сезоны курса по порядку номеров.
pub fn seasons() -> Result<&'static [Season], String> {
    match SEASONS.get_or_init(load_seasons) {
        Ok(seasons) => Ok(seasons),
        Err(error) => Err(error.clone()),
    }
}

/// Достижения в том порядке, в каком они записаны в файле.
pub fn achievements() -> Result<&'static [AchievementText], String> {
    match ACHIEVEMENTS.get_or_init(load_achievements) {
        Ok(achievements) => Ok(achievements),
        Err(error) => Err(error.clone()),
    }
}

/// Текст файла `name` из папки языка.
fn language_file(name: &str) -> Result<(String, &'static str), String> {
    let path = format!("{LANGUAGE}/{name}");
    let Some(file) = CONTENT.get_file(&path) else {
        return Err(format!("в папке content нет файла «{path}»"));
    };
    let Some(text) = file.contents_utf8() else {
        return Err(format!("{path}: файл должен быть текстом в кодировке UTF-8"));
    };
    Ok((path, text))
}

/// Читает файл с названиями достижений.
fn load_achievements() -> Result<Vec<AchievementText>, String> {
    let (path, text) = language_file(ACHIEVEMENTS_FILE)?;
    let parsed: AchievementsFile = toml::from_str(text).map_err(|error| format!("{path}: {error}"))?;

    let achievements = parsed.achievements;
    for (index, achievement) in achievements.iter().enumerate() {
        let id = &achievement.id;
        if achievements[..index].iter().any(|earlier| &earlier.id == id) {
            return Err(format!("{path}: достижение «{id}» записано дважды"));
        }
        if achievement.title.trim().is_empty() || achievement.about.trim().is_empty() {
            return Err(format!("{path}: у достижения «{id}» нет названия или описания"));
        }
    }
    Ok(achievements)
}

/// Читает файл с названиями сезонов.
fn load_seasons() -> Result<Vec<Season>, String> {
    let (path, text) = language_file(SEASONS_FILE)?;
    let parsed: SeasonsFile = toml::from_str(text).map_err(|error| format!("{path}: {error}"))?;

    let mut seasons = parsed.seasons;
    seasons.sort_by_key(|season| season.number);
    for pair in seasons.windows(2) {
        if pair[0].number == pair[1].number {
            return Err(format!("{path}: сезон {} записан дважды", pair[0].number));
        }
    }
    if let Some(season) = seasons.iter().find(|season| season.title.trim().is_empty()) {
        return Err(format!("{path}: у сезона {} нет названия", season.number));
    }
    Ok(seasons)
}

/// Читает и проверяет все файлы уроков.
/// Для проверки ответа берём тот же вариант программы, который видит ученик.
pub fn english_lessons() -> Result<&'static [Lesson], String> {
    static ENGLISH: OnceLock<Result<Vec<Lesson>, String>> = OnceLock::new();
    match ENGLISH.get_or_init(|| load(true)) {
        Ok(lessons) => Ok(lessons),
        Err(error) => Err(error.clone()),
    }
}

fn load(english: bool) -> Result<Vec<Lesson>, String> {
    let Some(folder) = CONTENT.get_dir(LANGUAGE) else {
        return Err(format!("в папке content нет папки «{LANGUAGE}»"));
    };

    let mut lessons = Vec::new();
    read_folder(folder, &mut lessons, english)?;
    lessons.sort_by_key(|lesson| (lesson.season, lesson.number));

    // Два урока с одинаковым id или номером — ошибка: приложение не сможет их различить.
    for pair in lessons.windows(2) {
        if (pair[0].season, pair[0].number) == (pair[1].season, pair[1].number) {
            return Err(format!(
                "у уроков «{}» и «{}» одинаковые сезон и номер",
                pair[0].id, pair[1].id
            ));
        }
    }
    for (index, lesson) in lessons.iter().enumerate() {
        if lessons[..index].iter().any(|earlier| earlier.id == lesson.id) {
            return Err(format!("id «{}» встречается у двух уроков", lesson.id));
        }
    }
    Ok(lessons)
}

/// Читает уроки из папки и из всех папок внутри неё.
fn read_folder(folder: &Dir, lessons: &mut Vec<Lesson>, english: bool) -> Result<(), String> {
    for file in folder.files() {
        let path = file.path().display();
        if file.path().extension().is_none_or(|extension| extension != "toml") {
            continue;
        }
        // Файлы с названиями сезонов и достижений — не уроки.
        if file.path().file_name().is_some_and(|name| name == SEASONS_FILE || name == ACHIEVEMENTS_FILE) {
            continue;
        }
        let Some(text) = file.contents_utf8() else {
            return Err(format!("{path}: файл должен быть текстом в кодировке UTF-8"));
        };
        let lesson = if english {
            let source: toml::Value = toml::from_str(text).map_err(|e| format!("{path}: {e}"))?;
            let id = source.get("id").and_then(toml::Value::as_str).ok_or("Нет id урока")?;
            let words = CONTENT.get_file(format!("en/{id}.json"))
                .and_then(|f| f.contents_utf8()).ok_or_else(|| format!("Нет перевода {id}"))?;
            Lesson::parse_english(source, words)
        } else {
            Lesson::parse(text)
        }.map_err(|error| format!("{path}: {error}"))?;
        lessons.push(lesson);
    }
    for inner in folder.dirs() {
        read_folder(inner, lessons, english)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Главная проверка содержимого: каждый файл урока читается и составлен без ошибок.
    #[test]
    fn every_lesson_file_is_valid() {
        let lessons = lessons().expect("в файлах уроков есть ошибка");
        assert!(!lessons.is_empty(), "в папке content нет ни одного урока");
    }

    #[test]
    fn finds_lesson_by_id() {
        let first = &lessons().unwrap()[0];
        assert_eq!(find(&first.id).unwrap().title, first.title);
        assert!(find("no-such-lesson").is_err());
    }

    #[test]
    fn every_lesson_belongs_to_a_named_season() {
        // Иначе в списке уроков появится сезон без названия.
        let seasons = seasons().expect("в файле с сезонами есть ошибка");
        for lesson in lessons().unwrap() {
            assert!(
                seasons.iter().any(|season| season.number == lesson.season),
                "у урока «{}» сезон {}, а такого сезона нет в seasons.toml",
                lesson.id,
                lesson.season
            );
        }
    }

    #[test]
    fn every_achievement_has_a_condition() {
        // Название есть в файле, а условия в коде нет — такое достижение никто не получит.
        use crate::progress::{Day, Facts, Progress};

        let achievements = achievements().expect("в файле с достижениями есть ошибка");
        assert!(!achievements.is_empty(), "в файле с достижениями пусто");

        let cards: Vec<_> = lessons().unwrap().iter().map(|lesson| lesson.card()).collect();
        let facts = Facts { today: Day::parse("2026-12-08").unwrap(), course: &cards, report: None, gap_before: None };
        for achievement in achievements {
            let holds = Progress::default().holds(&achievement.id, &facts);
            assert!(holds.is_some(), "у достижения «{}» нет условия в progress.rs", achievement.id);
            assert_eq!(holds, Some(false), "достижение «{}» получено ещё до первого урока", achievement.id);
        }
    }

    #[test]
    fn season_achievements_point_to_seasons_with_lessons() {
        // Достижение «пройден сезон N» имеет смысл, только если в сезоне N есть уроки.
        for achievement in achievements().unwrap() {
            let Some(number) = achievement.id.strip_prefix("season-") else { continue };
            let number: u32 = number.parse().expect("после «season-» должен стоять номер сезона");
            assert!(
                lessons().unwrap().iter().any(|lesson| lesson.season == number),
                "достижение «{}» — за сезон, в котором нет уроков",
                achievement.id
            );
        }
    }

    #[test]
    fn project_achievements_point_to_seasons_with_a_project() {
        // Достижение «мини-проект сезона N» можно получить, только если в сезоне N
        // есть урок с пометкой `project = true` и в нём есть что писать.
        for achievement in achievements().unwrap() {
            let Some(number) = achievement.id.strip_prefix("project-") else { continue };
            let number: u32 = number.parse().expect("после «project-» должен стоять номер сезона");
            assert!(
                lessons().unwrap().iter().any(|lesson| lesson.season == number && lesson.project && lesson.card().writing > 0),
                "достижение «{}» — за мини-проект, которого в сезоне нет",
                achievement.id
            );
        }
    }

    #[test]
    fn a_season_has_at_most_one_project_and_it_is_the_last_lesson() {
        // Мини-проект завершает сезон (концепт, раздел 5.1): после него уроков нет.
        let lessons = lessons().unwrap();
        for project in lessons.iter().filter(|lesson| lesson.project) {
            let last = lessons.iter().filter(|lesson| lesson.season == project.season).map(|lesson| lesson.number).max();
            assert_eq!(last, Some(project.number), "мини-проект «{}» — не последний урок сезона", project.id);
        }
    }

    #[test]
    fn project_steps_continue_one_another() {
        // В мини-проекте программа растёт по шагам: заготовка шага — это образец
        // предыдущего. Иначе ученик увидел бы в поле не ту программу, которую написал.
        for lesson in lessons().unwrap().iter().filter(|lesson| lesson.project) {
            let mut previous: Option<&str> = None;
            for screen in &lesson.screens {
                let crate::lesson::Screen::Write(write) = screen else { continue };
                if let Some(start) = &write.start {
                    assert_eq!(
                        Some(start.as_str()),
                        previous,
                        "урок «{}»: заготовка шага не совпадает с образцом предыдущего",
                        lesson.id
                    );
                }
                previous = Some(&write.answer);
            }
        }
    }

    #[test]
    fn every_lesson_has_five_to_eight_exercises() {
        // Правило из концепта, раздел 5.3: в уроке от пяти до восьми упражнений.
        for lesson in lessons().unwrap() {
            let count = lesson.exercise_count();
            assert!((5..=8).contains(&count), "в уроке «{}» упражнений: {count}", lesson.id);
        }
    }
}

#[cfg(test)]
mod translations {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn english_achievements_match_the_course() {
        let translations: BTreeMap<String, BTreeMap<String, String>> =
            serde_json::from_str(include_str!("../../content/en/achievements.json")).unwrap();
        let awards = achievements().unwrap();
        assert_eq!(translations.len(), awards.len());
        for award in awards {
            let text = &translations[&award.id];
            assert!(!text["title"].trim().is_empty() && !text["about"].trim().is_empty());
        }
    }

    #[test]
    fn english_cards_cover_the_course() {
        let cards: BTreeMap<String, BTreeMap<String, String>> =
            serde_json::from_str(include_str!("../../content/en/cards.json")).unwrap();
        let lessons = lessons().unwrap();
        assert_eq!(cards.len(), lessons.len());
        for lesson in lessons {
            let card = &cards[&lesson.id];
            assert!(!card["title"].trim().is_empty() && !card["idea"].trim().is_empty());
        }
    }

    #[test]
    fn all_lessons_have_english_prose() {
        fn check(node: &toml::Value, words: &BTreeMap<String, String>) {
            match node {
                toml::Value::Array(items) => items.iter().for_each(|item| check(item, words)),
                toml::Value::Table(fields) => {
                    for (key, value) in fields {
                        if matches!(key.as_str(), "title" | "idea" | "text" | "question" | "why"
                            | "hint" | "note" | "fact" | "explain" | "label" | "caption")
                            && let Some(s) = value.as_str()
                            && s.chars().any(|c| ('А'..='я').contains(&c) || c == 'ё' || c == 'Ё')
                        {
                            assert!(words.get(s.trim()).is_some_and(|v| !v.trim().is_empty()), "{s}");
                        }
                        check(value, words);
                    }
                }
                _ => {}
            }
        }
        let folder = CONTENT.get_dir("ru").unwrap();
        for season in folder.dirs() {
            for file in season.files() {
                if file.path().extension().is_none_or(|ext| ext != "toml") {
                    continue;
                }
                let source: toml::Value = toml::from_str(file.contents_utf8().unwrap()).unwrap();
                let id = source["id"].as_str().unwrap();
                let path = format!("en/{id}.json");
                let translation = CONTENT.get_file(&path)
                    .unwrap_or_else(|| panic!("Для урока {id} нужен {path}"));
                let words = serde_json::from_str(translation.contents_utf8().unwrap()).unwrap();
                check(&source, &words);
            }
        }
    }
}
