//! Файл с прогрессом: чтение при запуске и запись после каждого изменения.
//!
//! Прогресс лежит на устройстве, в папке данных приложения, в файле
//! `progress.json`. Локальный обмен включается при привязке пары.
//!
//! Чтобы прогресс не пропал, если приложение закроют посреди записи:
//!
//! 1. новый текст сначала целиком пишется в соседний файл `progress.json.tmp`;
//! 2. прежний файл переименовывается в `progress.backup.json` — это запасная копия;
//! 3. новый файл переименовывается в `progress.json`.
//!
//! Переименование система делает одним действием, поэтому в любой момент на
//! диске есть целый файл: новый или прежний.

use std::fs;
use std::path::{Path, PathBuf};

use crate::progress::Progress;

/// Имя файла с прогрессом.
const FILE: &str = "progress.json";
/// Запасная копия: прогресс, каким он был до последней записи.
const BACKUP: &str = "progress.backup.json";
/// Сюда пишется новый файл, пока он не готов.
const DRAFT: &str = "progress.json.tmp";
/// Сюда откладывается файл, который не удалось прочитать.
const BROKEN: &str = "progress.broken.json";

/// Прогресс в памяти и папка, в которой лежит его файл.
#[derive(Debug)]
pub struct Store {
    /// Папка с файлом. Пусто, если её не удалось получить: тогда прогресс
    /// живёт только до закрытия приложения.
    folder: Option<PathBuf>,
    /// Сам прогресс.
    pub progress: Progress,
    /// Что пошло не так при последнем чтении или записи. Пусто, если всё в порядке.
    pub problem: Option<String>,
}

impl Store {
    /// Читает прогресс из папки `folder`. Если файла ещё нет, прогресс пустой.
    pub fn open(folder: &Path) -> Store {
        if let Err(error) = fs::create_dir_all(folder) {
            return Store::without_file(format!("не получилось создать папку для прогресса: {error}"));
        }
        let mut store = Store { folder: Some(folder.to_path_buf()), progress: Progress::default(), problem: None };

        let main = folder.join(FILE);
        let backup = folder.join(BACKUP);
        match read(&main) {
            Ok(Some(progress)) => store.progress = progress,
            // Основного файла нет. Обычно это первый запуск. Но если есть запасная
            // копия, значит, запись когда-то оборвалась между шагами 2 и 3.
            Ok(None) => {
                if let Ok(Some(progress)) = read(&backup) {
                    store.progress = progress;
                }
            }
            // Основной файл испорчен. Откладываем его в сторону, чтобы не затереть,
            // и берём запасную копию.
            Err(error) => {
                let _ = fs::rename(&main, folder.join(BROKEN));
                match read(&backup) {
                    Ok(Some(progress)) => store.progress = progress,
                    _ => store.problem = Some(format!("файл с прогрессом не читается: {error}")),
                }
            }
        }
        store
    }

    /// Прогресс без файла: для проверок и на случай, когда папку данных получить не удалось.
    pub fn without_file(problem: String) -> Store {
        Store { folder: None, progress: Progress::default(), problem: Some(problem) }
    }

    /// Записывает прогресс в файл. Об ошибке сообщает в поле `problem`.
    pub fn save(&mut self) {
        let Some(folder) = &self.folder else { return };
        self.problem = write(folder, &self.progress).err();
    }
}

/// Читает прогресс из файла. `Ok(None)` — такого файла нет.
fn read(path: &Path) -> Result<Option<Progress>, String> {
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
    let progress = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    Ok(Some(progress))
}

/// Записывает прогресс в папку тремя шагами, описанными в начале файла.
fn write(folder: &Path, progress: &Progress) -> Result<(), String> {
    let failed = |error: std::io::Error| format!("не получилось записать прогресс: {error}");

    // to_string_pretty: файл с отступами, его можно открыть и прочитать глазами.
    let text = serde_json::to_string_pretty(progress).map_err(|error| format!("не получилось записать прогресс: {error}"))?;
    let main = folder.join(FILE);
    let draft = folder.join(DRAFT);

    fs::write(&draft, text).map_err(failed)?;
    if main.exists() {
        fs::rename(&main, folder.join(BACKUP)).map_err(failed)?;
    }
    fs::rename(&draft, &main).map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::LessonCard;
    use crate::library::AchievementText;
    use crate::progress::Report;

    /// Пустая папка для одной проверки. У каждой проверки своя, чтобы они не мешали друг другу.
    fn scratch(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("rusty-bolt-store-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    /// Отмечает урок `lesson` пройденным.
    fn finish(store: &mut Store, lesson: &str) {
        let course = [LessonCard { id: lesson.to_string(), season: 0, number: 1, title: String::new(), idea: String::new(), exercises: 6, writing: 1, project: false }];
        let known: [AchievementText; 0] = [];
        let report = Report { lesson: lesson.to_string(), today: "2026-12-08".to_string(), exercises: 6, first_try: 3, written: 0 };
        store.progress.finish_lesson(&report, &course, &known).unwrap();
        store.save();
    }

    #[test]
    fn first_launch_starts_with_empty_progress() {
        let folder = scratch("empty");
        let store = Store::open(&folder);
        assert_eq!(store.progress, Progress::default());
        assert_eq!(store.problem, None);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn saved_progress_is_read_back() {
        let folder = scratch("roundtrip");
        let mut store = Store::open(&folder);
        finish(&mut store, "a");
        assert_eq!(store.problem, None);

        let again = Store::open(&folder);
        assert_eq!(again.progress, store.progress);
        assert!(again.progress.lessons.contains_key("a"));
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn previous_version_is_kept_as_a_backup() {
        let folder = scratch("backup");
        let mut store = Store::open(&folder);
        finish(&mut store, "a");
        finish(&mut store, "b");

        // В запасной копии — прогресс до последней записи: только урок «a».
        let backup = read(&folder.join(BACKUP)).unwrap().unwrap();
        assert!(backup.lessons.contains_key("a"));
        assert!(!backup.lessons.contains_key("b"));
        // Недописанного файла не остаётся.
        assert!(!folder.join(DRAFT).exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn broken_file_is_set_aside_and_the_backup_is_used() {
        let folder = scratch("broken");
        let mut store = Store::open(&folder);
        finish(&mut store, "a");
        finish(&mut store, "b");
        // Портим основной файл.
        fs::write(folder.join(FILE), "{ это не прогресс").unwrap();

        let recovered = Store::open(&folder);
        assert!(recovered.progress.lessons.contains_key("a"));
        assert_eq!(recovered.problem, None);
        // Испорченный файл не стёрт: он отложен в сторону.
        assert!(folder.join(BROKEN).exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn broken_file_without_a_backup_is_reported() {
        let folder = scratch("broken-alone");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(FILE), "{ это не прогресс").unwrap();

        let store = Store::open(&folder);
        assert_eq!(store.progress, Progress::default());
        assert!(store.problem.is_some());
        assert!(folder.join(BROKEN).exists());
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn interrupted_save_is_recovered_from_the_backup() {
        let folder = scratch("interrupted");
        let mut store = Store::open(&folder);
        finish(&mut store, "a");
        // Запись оборвалась после шага 2: основной файл уже переименован в запасной.
        fs::rename(folder.join(FILE), folder.join(BACKUP)).unwrap();

        let recovered = Store::open(&folder);
        assert!(recovered.progress.lessons.contains_key("a"));
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn progress_without_a_file_lives_in_memory() {
        let mut store = Store::without_file("папки нет".to_string());
        finish(&mut store, "a");
        assert!(store.progress.lessons.contains_key("a"));
        // Причина, по которой прогресс не сохраняется, никуда не девается.
        assert_eq!(store.problem.as_deref(), Some("папки нет"));
    }

    #[test]
    fn file_from_an_older_version_without_some_fields_is_read() {
        let folder = scratch("old");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(FILE), r#"{ "days": ["2026-12-08"] }"#).unwrap();

        let store = Store::open(&folder);
        assert_eq!(store.problem, None);
        assert_eq!(store.progress.days.len(), 1);
        assert!(store.progress.lessons.is_empty());
        fs::remove_dir_all(&folder).unwrap();
    }
}
