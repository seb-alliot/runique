//! One `runique` command at a time where two would get in each other's way,
//! on one project. The locks are files of `migration/.runique/`, locked by
//! the system (`File::try_lock`): the system lets them go when the command
//! ends, killed or not, so no lock is ever left behind.
use std::{
    fs::{self, File, OpenOptions, TryLockError},
    path::Path,
};

use anyhow::Result;
use runique_i18n::t;

/// The folder of the locks, in the migration crate. Kept out of git.
const LOCK_DIR: &str = ".runique";

/// The commands of `runique` that work on a project, by what they must not
/// run beside. Each is blocked by its own double. Allowed side by side:
/// `makemigrations` or `migration status` with `create-superuser` or
/// `runique test`, and `create-superuser` with `runique test`. Every other
/// pair waits (Sébastien, 2026-12-04).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Locked {
    MakeMigrations,
    Up,
    Down,
    Status,
    CreateSuperuser,
    Test,
}

/// A lock of the folder: its file, and whether other commands may hold it
/// at the same time.
struct Lock {
    file: &'static str,
    shared: bool,
}

/// The migration files and their state: `makemigrations`, `up`, `down` and
/// `status` (which repairs a cut batch) take it alone.
const FILES: Lock = Lock {
    file: "files.lock",
    shared: false,
};
/// The tables, taken alone by `up` and `down`, which change them.
const TABLES: Lock = Lock {
    file: "tables.lock",
    shared: false,
};
/// The tables, shared by `create-superuser` and `runique test`, which only
/// need them to stay as they are.
const TABLES_SHARED: Lock = Lock {
    file: "tables.lock",
    shared: true,
};
/// The double of `create-superuser`.
const CREATE_SUPERUSER: Lock = Lock {
    file: "create-superuser.lock",
    shared: false,
};
/// The double of `runique test`.
const TEST: Lock = Lock {
    file: "test.lock",
    shared: false,
};

impl Locked {
    /// The locks of the command, always taken in the same order (the files,
    /// the tables, the command itself), so that two commands never wait for
    /// each other.
    fn locks(self) -> &'static [Lock] {
        match self {
            Self::MakeMigrations | Self::Status => &[FILES],
            Self::Up | Self::Down => &[FILES, TABLES],
            Self::CreateSuperuser => &[TABLES_SHARED, CREATE_SUPERUSER],
            Self::Test => &[TABLES_SHARED, TEST],
        }
    }
}

/// The locks a command holds: let go when it is dropped, or when the
/// process ends.
pub(crate) struct ProjectLock {
    _files: Vec<File>,
}

/// Takes the locks of `command` on the project whose migration crate is
/// `crate_dir`. When another command holds one, says so once, like cargo,
/// and waits for it. A project without its migration crate locks nothing:
/// no command can change its migrations, and no folder is made for it.
pub(crate) fn lock_project(crate_dir: &Path, command: Locked) -> Result<Option<ProjectLock>> {
    if !crate_dir.is_dir() {
        return Ok(None);
    }
    let dir = crate_dir.join(LOCK_DIR);
    fs::create_dir_all(&dir)?;
    let mut told = false;
    let mut files = Vec::new();
    for lock in command.locks() {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join(lock.file))?;
        let tried = match lock.shared {
            true => file.try_lock_shared(),
            false => file.try_lock(),
        };
        match tried {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                if !told {
                    eprintln!("{}", t(runique_i18n::keys::cli::master::info::WAITING_LOCK));
                    told = true;
                }
                match lock.shared {
                    true => file.lock_shared()?,
                    false => file.lock()?,
                }
            }
            Err(TryLockError::Error(error)) => return Err(error.into()),
        }
        files.push(file);
    }
    Ok(Some(ProjectLock { _files: files }))
}

#[cfg(test)]
mod tests {
    use std::{
        io::{BufRead, BufReader},
        process::Stdio,
        sync::mpsc,
        thread,
        time::{Duration, Instant},
    };

    use super::*;
    use crate::{atomic::tests::TempDir, utils::child_process};

    const ALL: [Locked; 6] = [
        Locked::MakeMigrations,
        Locked::Up,
        Locked::Down,
        Locked::Status,
        Locked::CreateSuperuser,
        Locked::Test,
    ];

    /// The pairs that may run side by side, each one way round.
    const ALLOWED: [(Locked, Locked); 5] = [
        (Locked::MakeMigrations, Locked::CreateSuperuser),
        (Locked::MakeMigrations, Locked::Test),
        (Locked::Status, Locked::CreateSuperuser),
        (Locked::Status, Locked::Test),
        (Locked::CreateSuperuser, Locked::Test),
    ];

    fn allowed(first: Locked, second: Locked) -> bool {
        ALLOWED.contains(&(first, second)) || ALLOWED.contains(&(second, first))
    }

    /// Whether `second` can take its locks while `first` holds its own: each
    /// lock tried, never waited for.
    fn passes(crate_dir: &Path, first: Locked, second: Locked) -> bool {
        let _held = lock_project(crate_dir, first).unwrap().unwrap();
        let dir = crate_dir.join(LOCK_DIR);
        second.locks().iter().all(|lock| {
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(dir.join(lock.file))
                .unwrap();
            match lock.shared {
                true => file.try_lock_shared().is_ok(),
                false => file.try_lock().is_ok(),
            }
        })
    }

    // Every pair, a command with itself included: only the pairs of the
    // list run side by side.
    #[test]
    fn only_the_allowed_pairs_run_side_by_side() {
        let dir = TempDir::new();
        for first in ALL {
            for second in ALL {
                let expected = first != second && allowed(first, second);
                assert_eq!(
                    passes(dir.path(), first, second),
                    expected,
                    "{first:?} then {second:?}"
                );
            }
        }
    }

    // The second command waits, then goes on once the first lets go.
    #[test]
    fn a_command_waits_for_the_one_in_its_way() {
        let dir = TempDir::new();
        let crate_dir = dir.path().to_path_buf();
        let held = lock_project(&crate_dir, Locked::Up).unwrap().unwrap();
        let (sent, received) = mpsc::channel();
        let waiting = thread::spawn(move || {
            let _lock = lock_project(&crate_dir, Locked::MakeMigrations).unwrap();
            sent.send(()).unwrap();
        });
        assert!(received.recv_timeout(Duration::from_millis(200)).is_err());
        drop(held);
        received.recv_timeout(Duration::from_secs(10)).unwrap();
        waiting.join().unwrap();
    }

    // Without the migration crate, nothing is locked and no folder is made.
    #[test]
    fn a_project_without_its_crate_locks_nothing() {
        let dir = TempDir::new();
        let absent = dir.path().join("migration");
        assert!(lock_project(&absent, Locked::Up).unwrap().is_none());
        assert!(!absent.exists());
    }

    // The child of `a_waiting_command_says_so_once`: waits on the lock its
    // parent holds, then takes it.
    #[test]
    fn child_waits_for_the_lock() {
        if child_process::case().as_deref() != Some("wait") {
            return;
        }
        lock_project(Path::new("."), Locked::MakeMigrations).unwrap();
    }

    // Said once, like cargo, as soon as the command has to wait.
    #[test]
    fn a_waiting_command_says_so_once() {
        let dir = TempDir::new();
        let held = lock_project(dir.path(), Locked::Up).unwrap().unwrap();
        let mut waiting = child_process::command(
            concat!(module_path!(), "::child_waits_for_the_lock"),
            "wait",
            dir.path(),
        )
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
        let stderr = waiting.stderr.take().unwrap();
        let (sent, lines) = mpsc::channel();
        let reader = thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                if sent.send(line).is_err() {
                    break;
                }
            }
        });
        let message = t(runique_i18n::keys::cli::master::info::WAITING_LOCK).into_owned();
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut told = 0;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match lines.recv_timeout(left) {
                Ok(line) if line == message => {
                    told += 1;
                    break;
                }
                Ok(_) => {}
                Err(_) => {
                    let _ = waiting.kill();
                    panic!("the waiting command never said it waits");
                }
            }
        }
        drop(held);
        assert!(waiting.wait().unwrap().success());
        reader.join().unwrap();
        told += lines.try_iter().filter(|line| *line == message).count();
        assert_eq!(told, 1);
    }
}
