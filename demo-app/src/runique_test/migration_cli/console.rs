//! Runs the installed `runique` command, with or without a terminal.
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc::{self, RecvTimeoutError},
    time::{Duration, Instant},
};

/// Once the screen has been still this long, a question is complete.
const STILL: Duration = Duration::from_millis(150);
/// A command silent for this long is stuck. The first one compiles the
/// framework, which takes minutes.
const STUCK: Duration = Duration::from_secs(1200);

/// What a command showed, and its exit code (`None` once killed).
pub struct Ran {
    pub output: String,
    pub code: Option<i32>,
}

/// `runique args` with nobody to answer, as in a CI.
pub fn without_terminal(folder: &Path, compiled: &Path, args: &[&str]) -> Ran {
    let done = command("runique", folder, compiled)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("`runique` is installed (cargo install --path runique/runique_cli)");
    let mut output = plain(&done.stdout);
    output.push_str(&plain(&done.stderr));
    Ran {
        output,
        code: done.status.code(),
    }
}

/// `runique args` in a terminal. `reply` gets the open question and what is
/// shown since the last answer, and gives the keys to press.
pub fn in_terminal(
    folder: &Path,
    compiled: &Path,
    args: &[&str],
    mut reply: impl FnMut(&str, &str) -> Option<String>,
) -> Ran {
    // Wide enough for a question to stay on one line.
    let line = format!("stty cols 400 rows 50; exec runique {}", args.join(" "));
    let mut child = command("script", folder, compiled)
        .args(["--quiet", "--return", "--command", &line, "/dev/null"])
        .env("SHELL", "/bin/sh")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("`script` (util-linux) gives the command its terminal");
    let mut keyboard = child.stdin.take().expect("stdin is piped");
    let mut screen = child.stdout.take().expect("stdout is piped");

    let (sender, received) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut chunk = [0; 4096];
        while let Ok(read @ 1..) = screen.read(&mut chunk) {
            if sender.send(chunk[..read].to_vec()).is_err() {
                break;
            }
        }
    });

    let (mut shown, mut answered, mut last) = (Vec::new(), 0, Instant::now());
    let mut stuck = false;
    loop {
        match received.recv_timeout(STILL) {
            Ok(chunk) => {
                shown.extend(chunk);
                last = Instant::now();
            }
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {
                let since = plain(&shown[answered..]);
                let keys = open_question(&since).and_then(|question| reply(question, &since));
                if let Some(keys) = keys {
                    answered = shown.len();
                    last = Instant::now();
                    // Refused only when the command has just ended, which
                    // the next read tells.
                    let _ = keyboard.write_all(keys.as_bytes());
                    let _ = keyboard.flush();
                } else if last.elapsed() > STUCK {
                    stuck = true;
                    let _ = child.kill();
                    break;
                }
            }
        }
    }
    drop(keyboard);
    let status = child.wait().expect("the command was started");
    let mut output = plain(&shown);
    if stuck {
        output.push_str("\n[stopped: no output and no answer for too long]");
    } else {
        let _ = reader.join();
    }
    Ran {
        output,
        code: status.code(),
    }
}

/// `program`, without what `cargo test` and the shell would tell a project
/// that has its own `.env`.
fn command(program: &str, folder: &Path, compiled: &Path) -> Command {
    let mut command = Command::new(program);
    for (key, _) in std::env::vars_os() {
        let name = key.to_string_lossy();
        let of_cargo = name.starts_with("CARGO") && name != "CARGO_HOME";
        if of_cargo
            || name == "DATABASE_URL"
            || name.starts_with("DB_")
            || name.starts_with("RUNIQUE_")
        {
            command.env_remove(&key);
        }
    }
    command
        .current_dir(folder)
        .env("CARGO_TARGET_DIR", compiled)
        .env("CARGO_TERM_COLOR", "never");
    command
}

/// The last question shown, unless it has its answer already.
fn open_question(shown: &str) -> Option<&str> {
    let at = match shown.rfind("\n? ") {
        Some(at) => at + 1,
        None if shown.starts_with("? ") => 0,
        None => return None,
    };
    let open = &shown[at + 2..];
    (!open.contains('✔')).then(|| open.lines().next().unwrap_or_default())
}

/// `bytes` without the colors and the moves of the cursor.
fn plain(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut kept = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(char) = chars.next() {
        if char == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for code in chars.by_ref() {
                if code.is_ascii_alphabetic() {
                    break;
                }
            }
        } else if char != '\r' {
            kept.push(char);
        }
    }
    kept
}

/// The root of the repository.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("demo-app is in the repository")
        .to_path_buf()
}
