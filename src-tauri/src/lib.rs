//! Часть приложения, написанная на Rust.
//!
//! Интерфейс (папка `src`) только показывает экраны. Всё, что касается уроков и
//! прогресса — чтение файлов, проверка ответов, серия дней, достижения —
//! происходит здесь. Интерфейс обращается сюда через команды: функции с пометкой
//! `#[tauri::command]`.
//!
//! Команды короткие: каждая берёт общее состояние приложения (`Session`) и
//! вызывает его метод. Сами действия написаны в методах `Session`: их можно
//! проверить тестом без окна приложения.

pub mod compare;
mod drafts;
pub mod execution;
mod lan;
mod lab;
pub mod lesson;
pub mod library;
pub mod progress;
pub mod store;

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{Manager, State};

use lesson::{Answer, LessonCard, LessonView, Verdict};
use library::Season;
use progress::{AchievementView, Day, Facts, Place, Progress, ProgressView, Report, Streak};
use store::Store;

/// То, что приложение держит в памяти, пока работает.
pub struct Session {
    /// Прогресс и его файл.
    store: Store,
    /// Каким числом перемешан каждый открытый урок: имя урока → число.
    /// Нужно, чтобы сохранить место в уроке и потом открыть его точно таким же.
    seeds: HashMap<String, u64>,
    outgoing: Option<drafts::Packet>,
}

/// Урок вместе с местом, на котором его бросили в прошлый раз.
#[derive(Debug, Clone, Serialize)]
pub struct Opened {
    pub lesson: LessonView,
    /// Пусто, если урок открыт с начала.
    pub place: Option<PlaceView>,
}

/// Место в уроке для интерфейса.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlaceView {
    /// Номер экрана, счёт с нуля.
    pub index: usize,
    /// Что ученик успел ответить (см. src/lib/lesson/progress.ts).
    pub state: serde_json::Value,
}

/// Что получает интерфейс, когда урок пройден.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Done {
    /// Прогресс после урока.
    pub progress: ProgressView,
    /// Достижения, полученные только что.
    pub earned: Vec<AchievementView>,
    /// Какой была серия дней до урока.
    pub streak_before: Streak,
    /// Какой была ржавчина Rusty до урока.
    pub rust_before: f32,
}

impl Session {
    /// Начинает работу: читает прогресс из папки `folder`.
    pub fn start(folder: Option<&std::path::Path>) -> Session {
        let mut store = match folder {
            Some(folder) => Store::open(folder),
            None => Store::without_file("система не сообщила, где лежат данные приложения".to_string()),
        };
        // Места в уроках, которые с прошлого раза изменились или исчезли, больше не годятся.
        store.progress.places.retain(|id, place| {
            library::find(id).is_ok_and(|lesson| lesson.stamp() == place.stamp && lesson.screens.len() == place.screens)
        });
        Session { store, seeds: HashMap::new(), outgoing: None }
    }

    /// Прогресс для интерфейса. `today` — сегодняшний день по часам устройства.
    pub fn progress(&self, today: &str) -> Result<ProgressView, String> {
        let mut view = self.store.progress.view(Day::parse(today)?, library::achievements()?);
        view.problem = self.store.problem.clone();
        Ok(view)
    }

    /// Открывает урок. `resume` — продолжить с места, на котором его бросили.
    /// `fresh_seed` — число для перемешивания, если урок открывается с начала.
    pub fn open_lesson(&mut self, id: &str, resume: bool, fresh_seed: u64) -> Result<Opened, String> {
        let lesson = library::find(id)?;
        let place = if resume { self.store.progress.places.get(id).cloned() } else { None };

        // Продолжаем — перемешиваем тем же числом, что в прошлый раз: варианты
        // встанут так же, и сохранённые ответы попадут на свои места.
        let seed = place.as_ref().map_or(fresh_seed, |place| place.seed);
        self.seeds.insert(id.to_string(), seed);

        // Урок начат заново: прежнее место забываем.
        if place.is_none() && self.store.progress.places.remove(id).is_some() {
            self.store.save();
        }
        Ok(Opened {
            lesson: lesson.view(seed),
            place: place.map(|place| PlaceView { index: place.index, state: place.state }),
        })
    }

    /// Запоминает, на каком экране урока ученик сейчас и что он успел ответить.
    pub fn save_place(&mut self, id: &str, index: usize, state: serde_json::Value) -> Result<(), String> {
        let lesson = library::find(id)?;
        let Some(&seed) = self.seeds.get(id) else {
            return Err(format!("урок «{id}» не открыт"));
        };
        let screens = lesson.screens.len();
        if index >= screens {
            return Err(format!("в уроке «{id}» нет экрана с номером {index}"));
        }
        let place = Place { seed, stamp: lesson.stamp(), index, screens, state };
        self.store.progress.places.insert(id.to_string(), place);
        self.store.save();
        Ok(())
    }

    /// Урок пройден до итога: записывает это и выдаёт достижения.
    pub fn finish_lesson(&mut self, report: &Report) -> Result<Done, String> {
        // Урок должен существовать: иначе в прогресс попало бы что угодно.
        library::find(&report.lesson)?;
        let known = library::achievements()?;
        let course = course()?;

        let finished = self.store.progress.finish_lesson(report, &course, known)?;
        self.store.save();

        let progress = self.progress(&report.today)?;
        let earned = progress
            .achievements
            .iter()
            .filter(|achievement| finished.earned.contains(&achievement.id))
            .cloned()
            .collect();
        Ok(Done {
            progress,
            earned,
            streak_before: finished.streak_before,
            rust_before: progress::rust_level(finished.streak_before.gap),
        })
    }

    /// Принимает отметки о пройденных уроках из прежней версии приложения.
    pub fn adopt_marks(&mut self, marks: &BTreeMap<String, String>, today: &str) -> Result<ProgressView, String> {
        let today_day = Day::parse(today)?;
        // Отметки о несуществующих уроках не берём.
        let real: BTreeMap<String, String> = marks
            .iter()
            .filter(|(id, _)| library::find(id).is_ok())
            .map(|(id, day)| (id.clone(), day.clone()))
            .collect();
        self.store.progress.adopt_marks(&real);
        self.award_without_lesson(today_day)?;
        self.store.save();
        self.progress(today)
    }

    /// Стирает весь прогресс: курс начинается заново.
    pub fn reset(&mut self, today: &str) -> Result<ProgressView, String> {
        self.store.progress = Progress::default();
        self.store.save();
        self.progress(today)
    }

    /// Прогресс в виде текста для переноса на другое устройство.
    pub fn export(&self) -> Result<String, String> {
        self.store.progress.export()
    }

    /// Прибавляет прогресс с другого устройства.
    pub fn import(&mut self, text: &str, today: &str) -> Result<ProgressView, String> {
        self.add_progress(Progress::import(text)?, today)
    }

    fn add_progress(&mut self, theirs: Progress, today: &str) -> Result<ProgressView, String> {
        let today_day = Day::parse(today)?;
        self.store.progress.merge(&theirs);
        self.store.progress.places.extend(theirs.places);
        self.award_without_lesson(today_day)?;
        self.store.save();
        self.progress(today)
    }

    /// Выдаёт достижения, которые стали заслуженными не после урока, а после
    /// переноса прогресса: например, «пройден весь сезон».
    fn award_without_lesson(&mut self, today: Day) -> Result<(), String> {
        let course = course()?;
        let facts = Facts { today, course: &course, report: None, gap_before: None };
        self.store.progress.award(&facts, library::achievements()?);
        Ok(())
    }
}

/// Карточки всех уроков курса.
fn course() -> Result<Vec<LessonCard>, String> {
    Ok(library::lessons()?.iter().map(|lesson| lesson.card()).collect())
}

/// Общее состояние приложения в том виде, в каком его получают команды.
/// `Mutex` — замок: команды могут прийти одновременно, а менять прогресс
/// должна только одна за раз.
type Shared<'a> = State<'a, Mutex<Session>>;

/// Запирает замок и даёт команде состояние приложения.
fn locked<'a>(shared: &'a Shared<'_>) -> Result<std::sync::MutexGuard<'a, Session>, String> {
    shared.lock().map_err(|_| "приложение сломалось во время прошлой команды, перезапусти его".to_string())
}

/// Сезоны курса: номера и названия.
#[tauri::command]
fn season_list() -> Result<Vec<Season>, String> {
    Ok(library::seasons()?.to_vec())
}

/// Список уроков для главного экрана.
#[tauri::command]
fn lesson_list() -> Result<Vec<LessonCard>, String> {
    course()
}

/// Справочник читает только объяснения. Он не открывает урок и не меняет место ученика.
#[tauri::command]
fn lesson_reference() -> Result<Vec<LessonView>, String> {
    Ok(library::lessons()?.iter().map(|lesson| {
        let mut chapter = lesson.view(1);
        chapter.screens.retain(|screen| matches!(screen,
            lesson::ScreenView::Page { role: lesson::PageRole::Explain, .. }
        ));
        chapter
    }).collect())
}

/// В тренировке номера экранов сохраняются для проверки. Перемешивание
/// не меняет порядок ответов в незавершённых уроках.
#[tauri::command]
fn lesson_practice() -> Result<Vec<LessonView>, String> {
    Ok(library::lessons()?.iter().map(|lesson| lesson.view(seed_from_clock())).collect())
}

/// Открывает урок: возвращает его экраны без верных ответов.
#[tauri::command]
fn lesson_open(shared: Shared<'_>, id: String, resume: bool) -> Result<Opened, String> {
    locked(&shared)?.open_lesson(&id, resume, seed_from_clock())
}

/// Проверяет ответ ученика на экране `screen` (счёт с нуля) урока `id`.
#[tauri::command]
fn lesson_check(id: String, screen: usize, answer: Answer, english: bool) -> Result<Verdict, String> {
    let lesson = if english {
        library::english_lessons()?.iter().find(|item| item.id == id).ok_or("Unknown lesson")?
    } else {
        library::find(&id)?
    };
    lesson.check(screen, &answer)
}

/// Запоминает место в уроке.
#[tauri::command]
fn lesson_place(shared: Shared<'_>, id: String, index: usize, state: serde_json::Value) -> Result<(), String> {
    locked(&shared)?.save_place(&id, index, state)
}

/// Урок пройден до итога.
#[tauri::command]
fn lesson_done(shared: Shared<'_>, report: Report) -> Result<Done, String> {
    locked(&shared)?.finish_lesson(&report)
}

/// Прогресс: пройденные уроки, серия дней, ржавчина Rusty, достижения.
#[tauri::command]
fn progress_get(shared: Shared<'_>, today: String) -> Result<ProgressView, String> {
    locked(&shared)?.progress(&today)
}

/// Индексы вопросов с выбором ответа в уроках сезона 0. Мини-проект остаётся практикой.
const QUESTIONS: [usize; 8] = [8, 8, 13, 9, 13, 9, 13, 8];

#[tauri::command]
fn placement_questions() -> Result<Vec<(String, usize, lesson::ScreenView)>, String> {
    let mut tasks = Vec::new();
    for (number, &index) in QUESTIONS.iter().enumerate() {
        let lesson = library::lessons()?.iter()
            .find(|l| l.season == 0 && l.number as usize == number + 1)
            .ok_or("Не нашёл урок для теста")?;
        let screen = lesson.view(seed_from_clock()).screens.into_iter().nth(index);
        let Some(question @ lesson::ScreenView::Choice { .. }) = screen else {
            return Err("Вопрос вступительного теста изменился".into());
        };
        tasks.push((lesson.id.clone(), index, question));
    }
    Ok(tasks)
}

fn grade_test(progress: &mut Progress, answers: &BTreeMap<String, usize>) -> Result<(), String> {
    let mut known = std::collections::BTreeSet::new();
    for (id, &option) in answers {
        let lesson = library::find(id)?;
        let index = QUESTIONS.get(lesson.number.saturating_sub(1) as usize)
            .filter(|_| lesson.season == 0).ok_or("Нет такого вопроса")?;
        if lesson.check(*index, &Answer::Choice { option })?.correct {
            known.insert(id.clone());
        }
    }
    let previous = progress.placement.as_ref().map_or(0, |p| p.revision);
    let revision = seed_from_clock().max(previous.saturating_add(1));
    progress.placement = Some(progress::Placement { revision, known });
    Ok(())
}

#[tauri::command]
fn placement_finish(shared: Shared<'_>, answers: BTreeMap<String, usize>, today: String) -> Result<ProgressView, String> {
    Day::parse(&today)?;
    let mut session = locked(&shared)?;
    grade_test(&mut session.store.progress, &answers)?;
    session.store.save();
    session.progress(&today)
}

/// В расписании учитываем только первую попытку за день.
#[tauri::command]
fn review_answer(shared: Shared<'_>, lesson: String, today: String, correct: bool) -> Result<ProgressView, String> {
    library::find(&lesson)?;
    let mut session = locked(&shared)?;
    if session.store.progress.review_answer(&lesson, Day::parse(&today)?, correct) {
        session.store.save();
    }
    session.progress(&today)
}

/// Принимает отметки из прежней версии приложения.
#[tauri::command]
fn progress_adopt(shared: Shared<'_>, marks: BTreeMap<String, String>, today: String) -> Result<ProgressView, String> {
    locked(&shared)?.adopt_marks(&marks, &today)
}

/// Начать курс заново.
#[tauri::command]
fn progress_reset(shared: Shared<'_>, today: String) -> Result<ProgressView, String> {
    locked(&shared)?.reset(&today)
}

/// Код прогресса для переноса на другое устройство.
#[tauri::command]
fn progress_export(shared: Shared<'_>, drafts: Option<bool>) -> Result<String, String> {
    locked(&shared)?.store.progress.backup(drafts.unwrap_or(false))
}

#[derive(Serialize)]
struct BackupInfo {
    lessons: usize,
    days: usize,
    drafts: usize,
    skipped: usize,
}

/// Для просмотра и восстановления применяем одно правило. Повторно проверяем
/// перед записью, потому что после просмотра мог прийти обмен с телефоном.
fn inspect_backup(ours: &Progress, text: &str) -> Result<(Progress, BackupInfo), String> {
    let mut backup = Progress::read_backup(text)?;
    let total = backup.places.len();
    backup.places.retain(|id, place| {
        !ours.places.contains_key(id) && !ours.lessons.contains_key(id) && drafts::compatible(id, place)
    });
    let info = BackupInfo {
        lessons: backup.lessons.len(),
        days: backup.days.len(),
        drafts: backup.places.len(),
        skipped: total - backup.places.len(),
    };
    Ok((backup, info))
}

#[tauri::command]
fn progress_preview(shared: Shared<'_>, text: String) -> Result<BackupInfo, String> {
    Ok(inspect_backup(&locked(&shared)?.store.progress, &text)?.1)
}

#[tauri::command]
fn progress_restore(shared: Shared<'_>, text: String, today: String, drafts: bool)
    -> Result<(ProgressView, BackupInfo), String>
{
    let mut session = locked(&shared)?;
    let (mut backup, mut info) = inspect_backup(&session.store.progress, &text)?;
    if !drafts {
        backup.places.clear();
        info.skipped += info.drafts;
        info.drafts = 0;
    }
    let view = session.add_progress(backup, &today)?;
    Ok((view, info))
}

// На ПК имя и папку выбирает приложение. Существующий файл не заменяем.
#[cfg(not(target_os = "android"))]
fn save_transfer(folder: &std::path::Path, code: &str) -> std::io::Result<std::path::PathBuf> {
    use std::io::Write;
    std::fs::create_dir_all(folder)?;
    for index in 1..=999 {
        let path = folder.join(format!("rusty-bolt-progress-{index}.json"));
        let mut file = match std::fs::File::create_new(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        if let Err(error) = file.write_all(code.as_bytes()).and_then(|_| file.sync_all()) {
            drop(file);
            let _ = std::fs::remove_file(&path);
            return Err(error);
        }
        return Ok(path);
    }
    Err(std::io::ErrorKind::AlreadyExists.into())
}

#[tauri::command]
fn progress_file(app: tauri::AppHandle, shared: Shared<'_>, drafts: Option<bool>) -> Result<String, String> {
    #[cfg(target_os = "android")]
    {
        let _ = (app, shared, drafts);
        Err("Android".into())
    }
    #[cfg(not(target_os = "android"))]
    {
        let code = locked(&shared)?.store.progress.backup(drafts.unwrap_or(false))?;
        let folder = app.path().download_dir().map_err(|error| error.to_string())?;
        let path = save_transfer(&folder, &code).map_err(|error| error.to_string())?;
        Ok(path.to_string_lossy().into_owned())
    }
}

/// Прибавляет прогресс из кода, собранного на другом устройстве.
#[tauri::command]
fn progress_import(shared: Shared<'_>, text: String, today: String) -> Result<ProgressView, String> {
    locked(&shared)?.import(&text, &today)
}

/// Число для перемешивания вариантов. Берётся из часов, чтобы каждый раз
/// варианты стояли по-новому.
fn seed_from_clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_nanos() as u64)
        .unwrap_or(1)
}

/// Для локального обмена сохраняем черновики и точные 64-битные числа.
/// Интерфейс шифрует строку целиком, не преобразуя числа в JavaScript.
#[tauri::command]
fn sync_snapshot(shared: Shared<'_>, choices: drafts::Choices) -> Result<String, String> {
    let mut session = locked(&shared)?;
    let packet = drafts::Packet { progress: session.store.progress.clone(), choices: Some(choices) };
    let text = serde_json::to_string(&packet).map_err(|error| error.to_string())?;
    session.outgoing = Some(packet);
    Ok(text)
}

#[tauri::command]
fn sync_forget(shared: Shared<'_>) -> Result<(), String> {
    let mut session = locked(&shared)?;
    session.outgoing = None;
    session.store.progress.shared_places.clear();
    session.store.save();
    Ok(())
}

#[tauri::command]
fn sync_apply(shared: Shared<'_>, text: String, today: String) -> Result<(ProgressView, Vec<drafts::Conflict>), String> {
    let peer = serde_json::from_str(&text).map_err(|_| "Неверный формат прогресса")?;
    let mut session = locked(&shared)?;
    let day = Day::parse(&today)?;
    let before = session.store.progress.clone();
    let sent = session.outgoing.take().ok_or("Повтори обмен, прогресс изменился.")?;
    if before.places != sent.progress.places || before.shared_places != sent.progress.shared_places {
        return Err("Повтори обмен, прогресс изменился.".into());
    }
    let conflicts = drafts::merge(&mut session.store.progress, &sent.choices.unwrap_or_default(), &peer)?;
    session.award_without_lesson(day)?;
    if before != session.store.progress {
        session.store.save();
    }
    Ok((session.progress(&today)?, conflicts))
}

#[cfg(test)]
fn merge_snapshot(ours: &mut Progress, peer: &Progress) -> Result<Vec<drafts::Conflict>, String> {
    let packet = drafts::Packet { progress: peer.clone(), choices: Some(BTreeMap::new()) };
    drafts::merge(ours, &BTreeMap::new(), &packet)
}

/// Запускает приложение.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Дополнение, которое открывает ссылки в браузере системы.
        .plugin(tauri_plugin_opener::init())
        .manage(lan::Link::default())
        // Перед показом окна читаем прогресс из папки данных приложения.
        .setup(|app| {
            let folder = app.path().app_data_dir().ok();
            app.manage(Mutex::new(Session::start(folder.as_deref())));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            season_list,
            lesson_list,
            lesson_reference,
            lab::lab_run,
            lab::lab_versions,
            lesson_practice,
            lesson_open,
            lesson_check,
            lesson_place,
            lesson_done,
            progress_get,
            review_answer,
            placement_questions,
            placement_finish,
            progress_adopt,
            progress_reset,
            progress_export,
            progress_file,
            progress_preview,
            progress_restore,
            progress_import,
            sync_snapshot,
            sync_apply,
            sync_forget,
            lan::lan_address,
            lan::lan_discover,
            lan::lan_begin,
            lan::lan_finish,
        ])
        .run(tauri::generate_context!())
        .expect("не удалось запустить приложение");
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = "s0-01-first-program";
    const SECOND: &str = "s0-02-compiler-errors";

    #[test]
    fn memory_frames_follow_code_and_reject_conflicting_access() {
        let mut lesson = library::find("s1-17-mutable").unwrap().clone();
        let page = lesson.screens.iter_mut().find_map(|s| match s {
            lesson::Screen::Explain(page) if !page.frames.is_empty() => Some(page),
            _ => None,
        }).unwrap();
        let code = page.code.clone();
        page.code = Some("fn main() {}".into());
        assert!(lesson.validate().is_err());
        let page = lesson.screens.iter_mut().find_map(|s| match s {
            lesson::Screen::Explain(page) if !page.frames.is_empty() => Some(page),
            _ => None,
        }).unwrap();
        page.code = code;
        let writer = page.frames.iter_mut().find(|f| f.writer.is_some()).unwrap();
        writer.readers.push("view".into());
        assert!(lesson.validate().is_err());
    }

    #[test]
    fn english_programs_and_answers_match_the_selected_language() {
        for lesson in library::english_lessons().unwrap() {
            let russian = library::find(&lesson.id).unwrap();
            assert_eq!(lesson.screens.len(), russian.screens.len());
            for example in lesson.examples() {
                for part in [Some(example.code), example.error, example.output].into_iter().flatten() {
                    assert!(part.chars().all(|c| !('А'..='я').contains(&c) && c != 'ё' && c != 'Ё'
                        || (lesson.id == "s1-19-utf8" && c == 'Я')), "{}: {part}", lesson.id);
                }
            }
            for (index, screen) in lesson.screens.iter().enumerate() {
                let answer = match screen {
                    lesson::Screen::Choice(c) => Answer::Choice {
                        option: c.options.iter().position(|o| o.correct).unwrap(),
                    },
                    lesson::Screen::Fill(f) => Answer::Fill { word: f.answer.clone() },
                    lesson::Screen::Order(o) => Answer::Order { lines: o.lines.clone() },
                    lesson::Screen::Spot(s) => Answer::Spot { line: s.line },
                    lesson::Screen::Write(w) => {
                        let sample = lesson_check(lesson.id.clone(), index, Answer::Skip, true).unwrap();
                        assert_eq!(sample.sample.as_ref(), Some(&w.answer));
                        if let lesson::Screen::Write(ru) = &russian.screens[index] {
                            if ru.answer != w.answer {
                                assert!(!russian.check(index, &Answer::Write { code: w.answer.clone() }).unwrap().correct);
                            }
                        }
                        Answer::Write { code: w.answer.clone() }
                    }
                    _ => continue,
                };
                assert!(lesson_check(lesson.id.clone(), index, answer, true).unwrap().correct);
            }
        }
    }

    #[test]
    #[cfg(not(target_os = "android"))]
    fn progress_files_round_trip_without_overwriting() {
        let folder = std::env::temp_dir().join(format!("bolt-transfer-{}", seed_from_clock()));
        let mut original = Progress::default();
        original.days.insert(Day::parse("2026-12-22").unwrap());
        let first = save_transfer(&folder, &original.export().unwrap()).unwrap();
        let second = save_transfer(&folder, &Progress::default().export().unwrap()).unwrap();
        assert_ne!(first, second);
        let back = Progress::import(&std::fs::read_to_string(first).unwrap()).unwrap();
        assert_eq!(back.days, original.days);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn season_one_lessons_can_be_finished_and_transferred() {
        let mut pc = session();
        let mut exercises = 0;
        for original in library::lessons().unwrap().iter().filter(|l| l.season == 1) {
            let id = original.id.as_str();
            pc.open_lesson(id, false, 42).unwrap();
            let mut written = 0;
            let mut count = 0;
            for (index, screen) in original.screens.iter().enumerate() {
                let answer = match screen {
                    lesson::Screen::Choice(c) => Answer::Choice {
                        option: c.options.iter().position(|o| o.correct).unwrap(),
                    },
                    lesson::Screen::Fill(f) => Answer::Fill { word: f.answer.clone() },
                    lesson::Screen::Order(o) => Answer::Order { lines: o.lines.clone() },
                    lesson::Screen::Spot(s) => Answer::Spot { line: s.line },
                    lesson::Screen::Write(w) => {
                        written += 1;
                        Answer::Write { code: w.answer.clone() }
                    }
                    _ => continue,
                };
                assert!(original.check(index, &answer).unwrap().correct);
                count += 1;
            }
            exercises += count;
            pc.finish_lesson(&Report {
                exercises: count, first_try: count, written, ..report(id, "2026-12-13")
            }).unwrap();
        }
        assert_eq!(exercises, 228);
        let mut phone = Progress::default();
        merge_snapshot(&mut phone, &pc.store.progress).unwrap();
        assert_eq!(phone.lessons.len(), 41);
        assert!(phone.achievements.contains_key("project-1"));
        assert!(phone.achievements.contains_key("season-1"));
        assert!(!phone.achievements.contains_key("season-0"));
    }

    #[test]
    fn placement_is_separate_and_retake_replaces_old_result() {
        let tasks = placement_questions().unwrap();
        assert_eq!(tasks.len(), 8);
        let mut answers = BTreeMap::new();
        for (id, index, _) in tasks {
            let lesson::Screen::Choice(choice) = &library::find(&id).unwrap().screens[index] else { panic!() };
            answers.insert(id, choice.options.iter().position(|o| o.correct).unwrap());
        }
        let mut pc = Progress::default();
        grade_test(&mut pc, &answers).unwrap();
        assert_eq!(pc.placement.as_ref().unwrap().known.len(), 8);
        assert!(pc.days.is_empty() && pc.achievements.is_empty() && pc.lessons.is_empty());
        let mut phone = Progress::import(&pc.export().unwrap()).unwrap();
        grade_test(&mut phone, &BTreeMap::new()).unwrap();
        merge_snapshot(&mut phone, &pc).unwrap();
        merge_snapshot(&mut pc, &phone).unwrap();
        assert_eq!(pc.placement, phone.placement);
        assert!(pc.placement.unwrap().known.is_empty());
    }

    /// Приложение без файла: прогресс живёт в памяти.
    fn session() -> Session {
        Session::start(None)
    }

    fn report(lesson: &str, today: &str) -> Report {
        Report { lesson: lesson.to_string(), today: today.to_string(), exercises: 7, first_try: 5, written: 1 }
    }

    #[test]
    fn backup_restores_only_missing_compatible_drafts_and_never_pair_state() {
        let mut phone = session();
        let opened = phone.open_lesson(FIRST, false, u64::MAX).unwrap();
        let mut answers = serde_json::json!(vec![serde_json::json!({}); opened.lesson.screens.len()]);
        answers[4]["code"] = serde_json::json!("fn main() {}");
        phone.save_place(FIRST, 4, answers).unwrap();
        let data = &mut phone.store.progress;
        data.shared_places.insert(FIRST.to_owned(), 987654321);
        assert!(Progress::read_backup(&data.export().unwrap()).unwrap().places.is_empty());
        let file = data.backup(true).unwrap();
        assert!(Progress::import(&file).unwrap().places.is_empty());
        let mut pc = session();
        let (ready, info) = inspect_backup(&pc.store.progress, &file).unwrap();
        assert_eq!((info.drafts, info.skipped), (1, 0));
        assert!(ready.shared_places.is_empty());
        assert_eq!(ready.places, data.places);
        assert!(pc.store.progress.places.is_empty());
        pc.add_progress(ready, "2026-12-24").unwrap();
        pc.store.progress.places.get_mut(FIRST).unwrap().index = 5;
        let (repeat, info) = inspect_backup(&pc.store.progress, &file).unwrap();
        assert_eq!((info.drafts, info.skipped), (0, 1));
        pc.add_progress(repeat, "2026-12-24").unwrap();
        assert_eq!(pc.store.progress.places[FIRST].index, 5);
        pc.finish_lesson(&report(FIRST, "2026-12-24")).unwrap();
        assert_eq!(inspect_backup(&pc.store.progress, &file).unwrap().1.skipped, 1);
        data.places.get_mut(FIRST).unwrap().stamp = 0;
        assert_eq!(inspect_backup(&Progress::default(), &data.backup(true).unwrap()).unwrap().1.skipped, 1);
        assert!(inspect_backup(&Progress::default(), &"x".repeat(2 * 1024 * 1024 + 1)).is_err());
    }

    #[test]
    fn drafts_travel_both_ways_and_conflicting_edits_stay_local() {
        let mut pc = session();
        let opened = pc.open_lesson(FIRST, false, u64::MAX).unwrap();
        let answers = serde_json::json!(vec![serde_json::json!({"code": "let a = 1;"}); opened.lesson.screens.len()]);
        pc.save_place(FIRST, 4, answers).unwrap();
        let pc = &mut pc.store.progress;
        let phone = &mut Progress::default();
        merge_snapshot(phone, pc).unwrap();
        assert_eq!(phone.places, pc.places);
        phone.places.get_mut(FIRST).unwrap().index = 5;
        merge_snapshot(pc, phone).unwrap();
        assert_eq!(pc.places[FIRST].index, 5);
        merge_snapshot(phone, pc).unwrap();
        phone.places.get_mut(FIRST).unwrap().index = 6;
        pc.places.get_mut(FIRST).unwrap().index = 7;
        assert_eq!(merge_snapshot(pc, phone).unwrap().len(), 1);
        assert_eq!(merge_snapshot(phone, pc).unwrap().len(), 1);
        assert_eq!(pc.places[FIRST].index, 7);
        assert_eq!(phone.places[FIRST].index, 6);
    }

    #[test]
    fn finished_draft_does_not_return_from_another_device() {
        let mut pc = session();
        let opened = pc.open_lesson(FIRST, false, 77).unwrap();
        let answers = serde_json::json!(vec![serde_json::json!({}); opened.lesson.screens.len()]);
        pc.save_place(FIRST, 4, answers).unwrap();
        let mut phone = Progress::default();
        merge_snapshot(&mut phone, &pc.store.progress).unwrap();
        pc.finish_lesson(&report(FIRST, "2026-12-13")).unwrap();
        let before = phone.clone();
        merge_snapshot(&mut phone, &pc.store.progress).unwrap();
        merge_snapshot(&mut pc.store.progress, &before).unwrap();
        assert!(phone.places.is_empty() && pc.store.progress.places.is_empty());
        assert_eq!(phone.lessons, pc.store.progress.lessons);
    }

    #[test]
    fn handbook_contains_only_explanations_with_unique_titles() {
        let chapters = lesson_reference().unwrap();
        assert_eq!(chapters.len(), library::lessons().unwrap().len());
        for chapter in chapters {
            let mut titles = std::collections::BTreeSet::new();
            for screen in chapter.screens {
                let lesson::ScreenView::Page { role: lesson::PageRole::Explain, title, .. } = screen else {
                    panic!("В справочник попало упражнение");
                };
                assert!(titles.insert(title));
            }
        }
    }

    #[test]
    fn comment_exercises_check_position_and_content() {
        for id in ["s0-08-comments", "s0-09-project"] {
            let lesson = library::find(id).unwrap();
            let exercise = lesson.screens.iter().position(|s| matches!(s, lesson::Screen::Write(_))).unwrap();
            let lesson::Screen::Write(write) = &lesson.screens[exercise] else { unreachable!() };
            let check = |code| lesson.check(exercise, &Answer::Write { code }).unwrap().correct;
            let source = write.answer.lines().find(|line| line.contains("//")).unwrap();
            assert!(check(write.answer.clone()));
            for missing in ["", "  //   ", "  /*\n // текст\n */", "  /// текст"] {
                assert!(!check(write.answer.replace(source, missing)));
            }
            assert_eq!(check(write.answer.replace(source, "  // Своя заметка")), !lesson.project);
            assert!(!check(format!("// отдельно\n{}", write.answer.replace(source, ""))));
        }
    }

    #[test]
    fn practice_uses_the_same_screen_numbers_without_opening_a_lesson() {
        let practice = lesson_practice().unwrap();
        for chapter in practice {
            let original = library::find(&chapter.id).unwrap();
            assert_eq!(chapter.screens.len(), original.screens.len());
            for (index, screen) in chapter.screens.iter().enumerate() {
                if let lesson::ScreenView::Choice { options, .. } = screen {
                    let correct = options.iter().filter(|option| {
                        original.check(index, &Answer::Choice { option: option.id }).unwrap().correct
                    }).count();
                    assert_eq!(correct, 1);
                }
            }
        }
    }

    #[test]
    fn lists_seasons() {
        let seasons = season_list().unwrap();
        assert_eq!(seasons[0].number, 0);
        assert_eq!(seasons[0].title, "С нуля");
    }

    #[test]
    fn lists_lessons() {
        let cards = lesson_list().unwrap();
        assert_eq!(cards[0].id, FIRST);
        assert_eq!(cards[0].title, "Первая программа");
    }

    #[test]
    fn opens_lesson_without_answers() {
        let mut session = session();
        let opened = session.open_lesson(FIRST, false, 1).unwrap();
        assert!(!opened.lesson.screens.is_empty());
        assert_eq!(opened.place, None);
        assert!(session.open_lesson("no-such-lesson", false, 1).is_err());
    }

    #[test]
    fn checks_an_answer_from_the_first_lesson() {
        // Восьмой экран первого урока (счёт с нуля — седьмой): «Что такое программа?».
        // Верный вариант записан в файле первым, то есть под номером 0.
        let right = lesson_check(FIRST.to_string(), 7, Answer::Choice { option: 0 }, false).unwrap();
        assert!(right.correct);
        let wrong = lesson_check(FIRST.to_string(), 7, Answer::Choice { option: 1 }, false).unwrap();
        assert!(!wrong.correct);
    }

    #[test]
    fn a_lesson_is_resumed_exactly_as_it_was_left() {
        let mut session = session();
        let first = session.open_lesson(FIRST, false, 12345).unwrap();
        let state = serde_json::json!([{ "option": 2 }]);
        session.save_place(FIRST, 9, state.clone()).unwrap();
        assert_eq!(session.progress("2026-12-08").unwrap().places[FIRST].index, 9);

        // Продолжаем: число для перемешивания другое, но урок открывается прежним.
        let again = session.open_lesson(FIRST, true, 99999).unwrap();
        assert_eq!(again.place, Some(PlaceView { index: 9, state }));
        assert_eq!(serde_json::to_string(&again.lesson).unwrap(), serde_json::to_string(&first.lesson).unwrap());
    }

    #[test]
    fn starting_a_lesson_over_forgets_the_place() {
        let mut session = session();
        session.open_lesson(FIRST, false, 1).unwrap();
        session.save_place(FIRST, 4, serde_json::Value::Null).unwrap();

        let fresh = session.open_lesson(FIRST, false, 2).unwrap();
        assert_eq!(fresh.place, None);
        assert!(session.progress("2026-12-08").unwrap().places.is_empty());
    }

    #[test]
    fn place_can_be_saved_only_in_an_open_lesson() {
        let mut session = session();
        assert!(session.save_place(FIRST, 1, serde_json::Value::Null).is_err());
        session.open_lesson(FIRST, false, 1).unwrap();
        assert!(session.save_place(FIRST, 1000, serde_json::Value::Null).is_err());
        assert!(session.save_place(FIRST, 1, serde_json::Value::Null).is_ok());
    }

    #[test]
    fn finishing_a_lesson_updates_progress_and_gives_achievements() {
        let mut session = session();
        session.open_lesson(FIRST, false, 1).unwrap();
        session.save_place(FIRST, 3, serde_json::Value::Null).unwrap();

        let done = session.finish_lesson(&report(FIRST, "2026-12-08")).unwrap();
        assert!(done.progress.lessons.contains_key(FIRST));
        assert!(done.progress.places.is_empty());
        assert_eq!(done.progress.streak.current, 1);
        assert_eq!(done.progress.rust, 0.0);
        assert_eq!(done.streak_before.current, 0);
        // Новый ученик: до первого урока Rusty выглядел обычно.
        assert_eq!(done.rust_before, 1.0);

        let earned: Vec<&str> = done.earned.iter().map(|achievement| achievement.id.as_str()).collect();
        assert_eq!(earned, ["first-lesson", "own-code"]);
        assert!(done.earned.iter().all(|achievement| achievement.day.is_some()));
    }

    #[test]
    fn unknown_lesson_cannot_be_finished() {
        let mut session = session();
        assert!(session.finish_lesson(&report("no-such-lesson", "2026-12-08")).is_err());
        assert!(session.progress("2026-12-08").unwrap().lessons.is_empty());
    }

    #[test]
    fn reset_wipes_everything() {
        let mut session = session();
        session.finish_lesson(&report(FIRST, "2026-12-08")).unwrap();
        let view = session.reset("2026-12-08").unwrap();
        assert!(view.lessons.is_empty());
        assert!(view.days.is_empty());
        assert!(view.achievements.iter().all(|achievement| achievement.day.is_none()));
    }

    #[test]
    fn marks_from_the_previous_version_are_adopted() {
        let mut session = session();
        let marks = BTreeMap::from([
            (FIRST.to_string(), "2026-12-07".to_string()),
            ("no-such-lesson".to_string(), "2026-12-07".to_string()),
        ]);
        let view = session.adopt_marks(&marks, "2026-12-08").unwrap();
        assert_eq!(view.lessons.len(), 1);
        assert_eq!(view.streak.current, 1);
        // «Первый урок» уже заслужен: достижение выдаётся сразу.
        assert!(view.achievements.iter().any(|achievement| achievement.id == "first-lesson" && achievement.day.is_some()));
    }

    #[test]
    fn progress_travels_between_two_devices() {
        let mut phone = session();
        phone.finish_lesson(&report(FIRST, "2026-12-07")).unwrap();
        let mut computer = session();
        computer.finish_lesson(&report(SECOND, "2026-12-08")).unwrap();

        let code = phone.export().unwrap();
        let view = computer.import(&code, "2026-12-08").unwrap();
        assert_eq!(view.lessons.len(), 2);
        assert_eq!(view.streak.current, 2);
        assert!(computer.import("не код", "2026-12-08").is_err());
    }

    #[test]
    fn wrong_date_from_the_interface_is_an_error() {
        let session = session();
        assert!(session.progress("сегодня").is_err());
    }
}
