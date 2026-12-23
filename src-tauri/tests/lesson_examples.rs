//! Проверка примеров кода из уроков настоящим компилятором.
//!
//! Правило проекта: вывод программы в уроке — настоящий, а не придуманный.
//! Эта проверка берёт каждый пример кода из каждого урока и:
//! - компилирует его компилятором `rustc`;
//! - если пример должен компилироваться — запускает и сравнивает то, что он
//!   напечатал, с текстом в уроке;
//! - если пример намеренно не компилируется — проверяет, что компилятор
//!   действительно отказался и что его сообщение совпадает с текстом в уроке.
//!
//! Запускается вместе со всеми проверками командой `cargo test`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use rusty_bolt_lib::lesson::Example;
use rusty_bolt_lib::library;

/// Временная папка для одного примера. Имя зависит от урока и номера экрана.
fn work_folder(lesson_id: &str, screen: usize) -> PathBuf {
    let folder = std::env::temp_dir()
        .join(format!("rusty-bolt-examples-{}", std::process::id()))
        .join(format!("{lesson_id}-{screen}"));
    fs::create_dir_all(&folder).expect("не удалось создать временную папку");
    folder
}

/// Проверяет один пример. Возвращает описание проблемы, если она есть.
fn check(lesson_id: &str, example: &Example) -> Result<(), String> {
    let folder = work_folder(lesson_id, example.screen);
    // Файл называется main.rs, как в уроках: это имя видно в сообщениях компилятора.
    fs::write(folder.join("main.rs"), &example.code).map_err(|error| error.to_string())?;

    let compiler = Command::new("rustc")
        .arg("main.rs")
        .current_dir(&folder)
        .output()
        .map_err(|error| format!("не удалось запустить компилятор rustc: {error}"))?;
    let messages = String::from_utf8_lossy(&compiler.stderr);

    if !example.compiles {
        if compiler.status.success() {
            return Err("пример помечен как некомпилируемый, но он скомпилировался".to_string());
        }
        let expected = example.error.as_deref().unwrap_or_default();
        // Обрывок с одним заголовком тоже совпадёт с началом настоящей ошибки.
        // В уроке должно быть видно, на какое место в программе указывает rustc.
        if !expected.lines().any(|line| line.contains('|') && line.contains('^')) {
            return Err("в сообщении компилятора пропущен указатель на место ошибки".to_string());
        }
        if !messages.contains(expected) {
            return Err(format!(
                "текст ошибки в уроке не совпадает с настоящим.\n--- в уроке ---\n{expected}\n--- компилятор ---\n{messages}"
            ));
        }
        return Ok(());
    }

    if !compiler.status.success() {
        return Err(format!("пример не компилируется:\n{messages}"));
    }

    if let Some(expected) = &example.output {
        let printed = run(&folder)?;
        if printed.trim_end() != expected {
            return Err(format!(
                "вывод программы не совпадает с уроком.\n--- в уроке ---\n{expected}\n--- программа ---\n{printed}"
            ));
        }
    }
    Ok(())
}

/// Запускает готовую программу из папки и возвращает то, что она напечатала.
fn run(folder: &Path) -> Result<String, String> {
    let program = folder.join(if cfg!(windows) { "main.exe" } else { "main" });
    let result = Command::new(&program)
        .output()
        .map_err(|error| format!("не удалось запустить программу: {error}"))?;
    if !result.status.success() {
        return Err("программа завершилась с ошибкой".to_string());
    }
    Ok(String::from_utf8_lossy(&result.stdout).to_string())
}

/// Добавляем контрольные точки только в тестовую копию программы. Сам пример
/// выше проверяется без единого изменения. Сверяем порядок, ветки, значения
/// переменных и момент появления каждой строки вывода.
fn check_steps(lesson: &str, example: &Example) -> bool {
    use rusty_bolt_lib::execution::{Action::*, steps};

    let frames = steps(lesson, example.screen - 1);
    if frames.is_empty() {
        return false;
    }
    let mut output = example.output.as_ref().unwrap().lines();
    let mut expected = Vec::new();
    for frame in &frames {
        if frame.action == Print {
            expected.push(output.next().unwrap().to_string());
        }
        let mut mark = format!("@{}", frame.line);
        for (_, value) in &frame.values {
            mark.push_str(&format!(" {value}"));
        }
        if matches!(frame.action, Yes | No) {
            mark.push_str(if frame.action == Yes { " true" } else { " false" });
        }
        expected.push(mark);
    }
    assert!(output.next().is_none());

    let mut code = Vec::new();
    for (index, line) in example.code.lines().enumerate() {
        let n = index + 1;
        let Some(frame) = frames.iter().find(|frame| frame.line == n) else {
            code.push(line.to_string());
            continue;
        };
        let mut mark = format!("@{n}");
        for (name, _) in &frame.values {
            mark.push_str(&format!(" {{{name}}}"));
        }
        let log = format!("println!(\"{mark}\");");
        match frame.action {
            Yes | No => {
                let (keyword, test) = line.trim().strip_suffix(" {").unwrap().split_once(' ').unwrap();
                assert!(matches!(keyword, "while" | "if"));
                code.push(format!("{keyword} {{ let ok = {test}; println!(\"{mark} {{ok}}\"); ok }} {{"));
            }
            Break => {
                assert_eq!(line.trim(), "break;");
                code.push(log);
                code.push(line.to_string());
            }
            _ => {
                match frame.action {
                    Bind | Shadow => assert!(line.trim().starts_with("let ")),
                    Assign => assert!(!line.trim().starts_with("let ") && line.contains(" = ")),
                    Print => assert!(line.trim().starts_with("println!")),
                    Next => assert!(line.trim().starts_with("for ")),
                    _ => unreachable!(),
                }
                code.push(line.to_string());
                code.push(log);
            }
        }
    }
    if let Some(end) = frames.last().filter(|frame| frame.action == End) {
        code.insert(code.len() - 1, format!("println!(\"@{}\");", end.line));
    }
    let traced = Example {
        screen: example.screen,
        code: code.join("\n"),
        compiles: true,
        output: Some(expected.join("\n")),
        error: None,
    };
    check(lesson, &traced).unwrap_or_else(|error| panic!("{lesson} #{}\n{error}", example.screen));
    true
}

#[test]
fn every_example_matches_the_real_compiler() {
    let lessons = library::lessons().expect("в файлах уроков есть ошибка");
    let mut problems = Vec::new();
    let mut checked = 0;
    let mut traced = 0;

    let english = library::english_lessons().expect("ошибка в английских примерах");
    assert_eq!(lessons.len(), english.len());
    for lesson in lessons.iter().chain(english) {
        for example in lesson.examples() {
            checked += 1;
            if let Err(problem) = check(&lesson.id, &example) {
                problems.push(format!("урок «{}», экран {}: {problem}", lesson.id, example.screen));
            } else if check_steps(&lesson.id, &example) {
                traced += 1;
            }
        }
    }

    // Убираем за собой временные файлы.
    let _ = fs::remove_dir_all(std::env::temp_dir().join(format!("rusty-bolt-examples-{}", std::process::id())));

    assert_eq!(traced, 13 * 2, "разбор каждого примера на двух языках");
    assert!(checked > 0, "в уроках нет ни одного примера кода");
    assert!(problems.is_empty(), "\n{}", problems.join("\n\n"));
}
