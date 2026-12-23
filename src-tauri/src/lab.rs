//! Лаборатория запускает только код, запуск которого ученик подтвердил сам.
//! Временная папка нужна для уборки файлов. Программа имеет права пользователя.
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Output {
    stage: &'static str,
    success: bool,
    stdout: String,
    stderr: String,
}

#[tauri::command]
pub async fn lab_versions(english: bool) -> Result<Vec<String>, String> {
    #[cfg(target_os = "android")]
    return Err((if english {
        "Check your installation on a computer."
    } else {
        "Проверка доступна на ПК."
    })
    .into());

    #[cfg(not(target_os = "android"))]
    tauri::async_runtime::spawn_blocking(move || desktop::versions(english))
        .await
        .map_err(|_| {
            (if english {
                "Couldn’t check your Rust tools."
            } else {
                "Не удалось проверить инструменты."
            })
            .into()
        })
}

#[tauri::command]
pub async fn lab_run(code: String, english: bool) -> Result<Output, String> {
    #[cfg(target_os = "android")]
    {
        let _ = code;
        Err((if english {
            "On your phone, open Rust Playground."
        } else {
            "Для телефона открой Rust Playground."
        })
        .into())
    }
    #[cfg(not(target_os = "android"))]
    tauri::async_runtime::spawn_blocking(move || desktop::run(&code, english))
        .await
        .map_err(|_| {
            if english {
                "Couldn’t start Rust lab."
            } else {
                "Не удалось запустить лабораторию."
            }
        })?
}

#[cfg(not(target_os = "android"))]
mod desktop {
    use super::Output;
    use std::fs;
    use std::io::Read;
    use std::path::PathBuf;
    use std::process::{Command, Stdio};
    use std::sync::Mutex;
    use std::sync::mpsc::{self, Receiver};
    use std::thread;
    use std::time::{Duration, Instant};

    static RUNNING: Mutex<()> = Mutex::new(());
    const LIMIT: usize = 32768;

    struct Folder(PathBuf);
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    pub(super) fn versions(english: bool) -> Vec<String> {
        ["rustc", "cargo"]
            .into_iter()
            .map(|name| {
                let mut command = Command::new(tool(name));
                command.arg("--version");
                match execute(&mut command, "version", 5, english) {
                    Ok(out) if out.success => out.stdout.trim().to_owned(),
                    _ if english => {
                        format!("{name} — version unavailable. Check your installation.")
                    }
                    _ => format!("{name} — не удалось узнать версию. Проверь установку."),
                }
            })
            .collect()
    }

    fn tool(program: &str) -> PathBuf {
        let name = format!("{program}{}", std::env::consts::EXE_SUFFIX);
        let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" });
        let cargo = std::env::var_os("CARGO_HOME")
            .map(PathBuf::from)
            .or_else(|| home.map(|h| PathBuf::from(h).join(".cargo")));
        if let Some(bin) = cargo
            .map(|p| p.join("bin").join(&name))
            .filter(|p| p.is_file())
        {
            return bin;
        }
        name.into()
    }

    // Читаем оба потока параллельно, чтобы программа не зависала при большом выводе.
    fn capture(mut stream: impl Read + Send + 'static, english: bool) -> Receiver<String> {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let mut data = Vec::new();
            let _ = (&mut stream)
                .take((LIMIT + 1) as u64)
                .read_to_end(&mut data);
            let mut text = String::from_utf8_lossy(&data[..data.len().min(LIMIT)]).into_owned();
            if data.len() > LIMIT {
                text.push_str(if english {
                    "\n… Output truncated."
                } else {
                    "\n… Вывод сокращён."
                });
            }
            let _ = sender.send(text);
        });
        receiver
    }

    fn execute(
        command: &mut Command,
        stage: &'static str,
        seconds: u64,
        english: bool,
    ) -> Result<Output, String> {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| {
                if english && stage == "compile" {
                    format!("Couldn’t start rustc. Check your Rust installation. {e}")
                } else if english {
                    format!("Couldn’t start the program. {e}")
                } else if stage == "compile" {
                    format!("Не удалось запустить rustc. Проверь установку Rust на компьютере. {e}")
                } else {
                    format!("Не удалось запустить программу. {e}")
                }
            })?;
        let stdout = capture(child.stdout.take().unwrap(), english);
        let stderr = capture(child.stderr.take().unwrap(), english);
        let start = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let read = |rx: Receiver<String>| {
                        rx.recv_timeout(Duration::from_millis(300))
                            .unwrap_or_else(|_| {
                                (if english {
                                    "The output stream is still open."
                                } else {
                                    "Поток вывода ещё открыт."
                                })
                                .into()
                            })
                    };
                    return Ok(Output {
                        stage,
                        success: status.success(),
                        stdout: read(stdout),
                        stderr: read(stderr),
                    });
                }
                Ok(None) if start.elapsed() < Duration::from_secs(seconds) => {
                    thread::sleep(Duration::from_millis(20));
                }
                result => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(match result {
                        Err(e) => e.to_string(),
                        _ if english => format!(
                            "Stopped after {seconds} seconds. Check whether your program can finish."
                        ),
                        _ => format!(
                            "Остановлено через {seconds} с. Проверь, завершается ли программа."
                        ),
                    });
                }
            }
        }
    }

    pub(super) fn run(code: &str, english: bool) -> Result<Output, String> {
        if code.trim().is_empty() || code.len() > 65536 {
            return Err((if english {
                "Enter a program of up to 64 KB."
            } else {
                "Нужна программа размером до 64 КБ."
            })
            .into());
        }
        let _guard = RUNNING.try_lock().map_err(|_| {
            if english {
                "Wait for the previous run to finish."
            } else {
                "Дождись завершения предыдущего запуска."
            }
        })?;
        let path = std::env::temp_dir().join(format!(
            "rusty-bolt-{}-{}",
            std::process::id(),
            crate::seed_from_clock()
        ));
        let builder = fs::DirBuilder::new();
        #[cfg(unix)]
        let builder = {
            use std::os::unix::fs::DirBuilderExt;
            let mut builder = builder;
            builder.mode(0o700);
            builder
        };
        builder.create(&path).map_err(|e| e.to_string())?;
        let dir = Folder(path);
        fs::write(dir.0.join("main.rs"), code).map_err(|e| e.to_string())?;
        let binary = dir
            .0
            .join(format!("example{}", std::env::consts::EXE_SUFFIX));
        let built = execute(
            Command::new(tool("rustc"))
                .current_dir(&dir.0)
                .args(["--edition=2024", "--color=never", "main.rs", "-o"])
                .arg(&binary),
            "compile",
            20,
            english,
        )?;
        if !built.success {
            return Ok(built);
        }
        let mut result = execute(Command::new(binary).current_dir(&dir.0), "run", 5, english)?;
        result.stderr.insert_str(0, &built.stderr);
        Ok(result)
    }

    #[test]
    fn english_input_errors() {
        assert_eq!(
            run("", true).unwrap_err(),
            "Enter a program of up to 64 KB."
        );
        assert_eq!(
            run(&"x".repeat(65537), true).unwrap_err(),
            "Enter a program of up to 64 KB."
        );
    }

    #[test]
    fn reads_both_installed_versions() {
        let tools = versions(false);
        assert!(tools[0].starts_with("rustc "));
        assert!(tools[1].starts_with("cargo "));
    }

    #[test]
    fn runs_and_reports_real_errors() {
        let result = run("fn main() { println!(\"Привет, мир!\"); }", true).unwrap();
        assert!(result.success);
        assert_eq!(result.stdout.trim(), "Привет, мир!");
        let error = run("fn main() { let x = ; }", false).unwrap();
        assert_eq!(error.stage, "compile");
        assert!(!error.success && error.stderr.contains("main.rs"));
        assert!(run("", false).is_err());
        assert!(
            run("fn main() { loop {} }", false)
                .unwrap_err()
                .contains("5 с")
        );
    }
}
