//! The upstream process, watched: restarted when it stops, up to a limit;
//! past it, Runique answers 503 until Runique restarts.
use std::{
    ffi::{OsStr, OsString},
    net::SocketAddr,
    process::{ExitStatus, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU16, AtomicU32, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use tokio::{
    net::TcpStream,
    process::{Child, Command},
    sync::oneshot,
};
use tracing::Level;

use super::{free_port, owned_port};
use crate::subprocess::{PORT_ENV, SECRET_ENV};
use crate::translation::{t, tf};

/// Builds the command again for each restart (`Command` can't be cloned).
pub type CommandFactory = Arc<dyn Fn() -> Command + Send + Sync>;

/// When and how often a stopped process is started again.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RestartPolicy {
    /// Restarts in a row before giving up.
    pub(crate) max_restarts: u32,
    /// Wait before the first restart, doubled at each following one.
    pub(crate) backoff: Duration,
    /// A process that ran this long had not crashed at start: the count
    /// starts again from zero.
    pub(crate) stable_after: Duration,
}

impl RestartPolicy {
    /// 1 s, 2 s, 4 s… between attempts; 30 s of run resets the count.
    pub(crate) fn new(max_restarts: u32) -> Self {
        Self {
            max_restarts,
            backoff: Duration::from_secs(1),
            stable_after: Duration::from_secs(30),
        }
    }

    pub(crate) fn delay(&self, attempt: u32) -> Duration {
        self.backoff
            .saturating_mul(1u32 << attempt.saturating_sub(1).min(16))
    }
}

/// A stop asked by Runique: stdin closed, `grace` to quit, then killed.
pub(crate) struct Stop {
    grace: Duration,
    done: oneshot::Sender<()>,
}

/// Shared by the clones of one `Upstream`. Sending on `stop` asks for an
/// orderly stop; dropping it (the last clone gone without asking) kills the
/// process at once.
pub(crate) struct Supervision {
    state: Arc<State>,
    stop: Mutex<Option<oneshot::Sender<Stop>>>,
}

/// What the watching task tells the `Upstream`.
#[derive(Default)]
pub(crate) struct State {
    /// The process gave up, or was stopped: no restart left.
    down: AtomicBool,
    /// Port the running process listens on; 0 while none does (starting,
    /// stopped, between two starts, given up).
    listening: AtomicU16,
    /// Id of the running process; 0 while none runs.
    pid: AtomicU32,
    /// Counts the starts: two reads of the same start see the same value,
    /// even when a later process gets the same id and the same port.
    run: AtomicU64,
}

/// One start of the process, listening.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Run {
    run: u64,
    pub(crate) pid: u32,
    pub(crate) port: u16,
}

impl State {
    /// A new process was started, with id `pid`; it does not listen yet.
    pub(crate) fn started(&self, pid: u32) {
        self.listening.store(0, Ordering::Release);
        self.run.fetch_add(1, Ordering::AcqRel);
        self.pid.store(pid, Ordering::Release);
    }

    /// The running process listens on `port`.
    pub(crate) fn listens(&self, port: u16) {
        self.listening.store(port, Ordering::Release);
    }

    /// The process stopped: nothing runs, nothing listens.
    pub(crate) fn exited(&self) {
        self.listening.store(0, Ordering::Release);
        self.pid.store(0, Ordering::Release);
    }

    /// The running process and its port, once it listens. Read again after
    /// a check, it differs if the process stopped or another start came in
    /// between.
    pub(crate) fn current(&self) -> Option<Run> {
        // In this order, against the writes' order: a port is read with the
        // id of its own start, never one of the start before or after.
        let run = self.run.load(Ordering::Acquire);
        let port = self.listening.load(Ordering::Acquire);
        let pid = self.pid.load(Ordering::Acquire);
        (pid != 0 && port != 0 && self.run.load(Ordering::Acquire) == run).then_some(Run {
            run,
            pid,
            port,
        })
    }
}

impl Supervision {
    /// The process gave up, or was stopped: no restart left.
    pub(crate) fn is_down(&self) -> bool {
        self.state.down.load(Ordering::Acquire)
    }

    /// The port the running process listens on, once it does.
    pub(crate) fn listening(&self) -> Option<u16> {
        Some(self.state.listening.load(Ordering::Acquire)).filter(|&port| port != 0)
    }

    /// The state the watching task keeps, for the `Upstream`'s connector.
    pub(crate) fn state(&self) -> Arc<State> {
        self.state.clone()
    }

    /// Closes the process's stdin and waits for it to quit, for at most
    /// `grace`; kills it past that. Never started again afterwards. A second
    /// call, or one after the process gave up, returns at once.
    pub(crate) async fn shutdown(&self, grace: Duration) {
        let sender = self.stop.lock().ok().and_then(|mut stop| stop.take());
        let Some(sender) = sender else { return };
        let (done, finished) = oneshot::channel();
        if sender.send(Stop { grace, done }).is_ok() {
            let _ = finished.await;
        }
    }
}

/// What every start of the process gets: an environment rebuilt from
/// scratch (the operating system's allowlist, then the variables the command
/// sets itself, then the secret and the port), a piped stdin (closed when
/// Runique stops, however it stops), killed with its handle.
pub(crate) fn prepare(mut command: Command, secret: &str, port: u16) -> Command {
    let (explicit, withheld) = explicit_env(&command);
    let inherited: Vec<(OsString, OsString)> = std::env::vars_os().collect();

    let runtime = runtime_env(inherited, &withheld);

    command
        .env_clear()
        .envs(runtime)
        .envs(explicit)
        .env(SECRET_ENV, secret)
        .env(PORT_ENV, port.to_string())
        .stdin(Stdio::piped())
        .kill_on_drop(true);
    detach_from_terminal(&mut command);
    command
}

/// The variables `command` sets, and those it removes.
fn explicit_env(command: &Command) -> (Vec<(OsString, OsString)>, Vec<OsString>) {
    let mut set = Vec::new();
    let mut removed = Vec::new();
    for (name, value) in command.as_std().get_envs() {
        match value {
            Some(value) => set.push((name.to_os_string(), value.to_os_string())),
            None => removed.push(name.to_os_string()),
        }
    }
    (set, removed)
}

/// The inherited variables of the operating system's allowlist, less those
/// the command removes.
fn runtime_env(
    inherited: Vec<(OsString, OsString)>,
    withheld: &[OsString],
) -> Vec<(OsString, OsString)> {
    inherited
        .into_iter()
        .filter(|(name, _)| {
            is_runtime_env(name) && !withheld.iter().any(|w| same_env_name(w, name))
        })
        .collect()
}

/// A variable the process needs to run, whatever it runs.
pub(in crate::subprocess) fn is_runtime_env(name: &OsStr) -> bool {
    #[cfg(windows)]
    const ALLOWED: [&str; 7] = [
        "PATH",
        "SYSTEMROOT",
        "WINDIR",
        "TEMP",
        "TMP",
        "PATHEXT",
        "COMSPEC",
    ];
    #[cfg(not(windows))]
    const ALLOWED: [&str; 5] = ["PATH", "LANG", "LC_ALL", "LC_CTYPE", "TMPDIR"];
    ALLOWED
        .iter()
        .any(|allowed| same_env_name(OsStr::new(allowed), name))
}

/// Windows ignores the case of variable names, Unix doesn't.
fn same_env_name(a: &OsStr, b: &OsStr) -> bool {
    if cfg!(windows) {
        a.eq_ignore_ascii_case(b)
    } else {
        a == b
    }
}

/// The terminal's Ctrl+C goes to every process of its group: the process
/// would stop while Runique still finishes the requests it forwards to it.
/// In a group of its own, only Runique gets it, and stops it afterwards.
fn detach_from_terminal(command: &mut Command) {
    #[cfg(unix)]
    command.process_group(0);
    #[cfg(windows)]
    command.creation_flags(windows_sys::Win32::System::Threading::CREATE_NEW_PROCESS_GROUP);
}

/// The process and the descendants it starts, killed together: a launcher
/// (`npx`, `npm run`) killed alone would leave the server it started running.
/// Each part kills them all when dropped, and when Runique itself dies without
/// a word. Unix: the guardian, leader of their process group. Windows: a job.
struct Tree {
    #[cfg(unix)]
    guardian: guardian::Guardian,
    #[cfg(windows)]
    job: job::Job,
}

impl Tree {
    fn kill(&self) {
        #[cfg(unix)]
        self.guardian.kill_group();
        #[cfg(windows)]
        self.job.terminate();
    }
}

/// Starts `command` already held by its tree: no moment where it runs
/// unwatched.
fn spawn_tree(mut command: Command) -> std::io::Result<(Child, Tree)> {
    #[cfg(unix)]
    {
        let guardian = guardian::Guardian::start()?;
        command.process_group(guardian.group());
        let child = command.spawn()?;
        Ok((child, Tree { guardian }))
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::{CREATE_NEW_PROCESS_GROUP, CREATE_SUSPENDED};
        // Started paused, let go once in the job: it can't start anything
        // outside it. `creation_flags` replaces the flags: both are set here.
        command.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_SUSPENDED);
        let child = command.spawn()?;
        // On error, `child` is dropped and killed (`kill_on_drop`).
        let job = child
            .raw_handle()
            .zip(child.id())
            .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))
            .and_then(|(process, pid)| job::Job::holding(process, pid))?;
        Ok((child, Tree { job }))
    }
}

#[cfg(unix)]
mod guardian {
    use std::{
        io,
        os::fd::{FromRawFd, OwnedFd, RawFd},
    };

    /// A process of its own, leader of the group the upstream joins. It waits
    /// on a pipe only Runique holds the other end of, and kills the whole
    /// group, itself included, once the pipe closes: Runique gone, however it
    /// went (`kill -9`, the OOM killer, a crash). Started before the upstream,
    /// it leaves no moment where the upstream runs unwatched; while it lives,
    /// the group's id can't be given to another process.
    pub(super) struct Guardian {
        pid: libc::pid_t,
        _alive: OwnedFd,
    }

    impl Guardian {
        pub(super) fn start() -> io::Result<Self> {
            let (read, write) = pipe()?;
            let max_fd = max_fd();
            // SAFETY: the child makes async-signal-safe calls only (setpgid,
            // close, read, getpid, killpg, _exit), allocates nothing, and
            // never returns.
            let pid = unsafe { libc::fork() };
            if pid < 0 {
                let error = io::Error::last_os_error();
                // SAFETY: both ends are ours and closed once.
                unsafe {
                    libc::close(read);
                    libc::close(write);
                }
                return Err(error);
            }
            if pid == 0 {
                // SAFETY: in the forked child, as said above.
                unsafe { guard(read, max_fd) }
            }
            // SAFETY: the guardian is our child and never execs: its group is
            // set before anything joins it, whichever of the two calls runs
            // first.
            unsafe {
                libc::setpgid(pid, pid);
                libc::close(read);
            }
            Ok(Self {
                pid,
                // SAFETY: `write` was just opened, nothing else owns it.
                _alive: unsafe { OwnedFd::from_raw_fd(write) },
            })
        }

        pub(super) fn group(&self) -> libc::pid_t {
            self.pid
        }

        pub(super) fn kill_group(&self) {
            // SAFETY: the group the guardian leads; it lives until reaped
            // below, so the id is still its own.
            unsafe {
                libc::killpg(self.pid, libc::SIGKILL);
            }
        }
    }

    impl Drop for Guardian {
        fn drop(&mut self) {
            self.kill_group();
            let mut status = 0;
            // SAFETY: reaps our own child, just killed.
            while unsafe { libc::waitpid(self.pid, &mut status, 0) } < 0
                && io::Error::last_os_error().raw_os_error() == Some(libc::EINTR)
            {}
        }
    }

    /// A pipe whose ends are closed by `exec`: no program Runique starts keeps
    /// the guardian waiting.
    fn pipe() -> io::Result<(RawFd, RawFd)> {
        let mut fds = [0 as RawFd; 2];
        #[cfg(target_os = "linux")]
        // SAFETY: two descriptors written into `fds`.
        let opened = unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC) };
        #[cfg(not(target_os = "linux"))]
        // SAFETY: as above, then both marked close-on-exec.
        let opened = unsafe {
            let opened = libc::pipe(fds.as_mut_ptr());
            if opened == 0 {
                libc::fcntl(fds[0], libc::F_SETFD, libc::FD_CLOEXEC);
                libc::fcntl(fds[1], libc::F_SETFD, libc::FD_CLOEXEC);
            }
            opened
        };
        if opened != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok((fds[0], fds[1]))
    }

    /// The highest descriptor number the process may hold, read before the
    /// fork: the child can't ask safely.
    fn max_fd() -> libc::c_int {
        let mut limit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: one struct written.
        let read = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) };
        if read == 0 {
            libc::c_int::try_from(limit.rlim_cur).unwrap_or(libc::c_int::MAX)
        } else {
            4096
        }
    }

    /// The guardian's whole life, in the forked child. Every descriptor but
    /// its end of the pipe is closed first: a copy kept here would hold open
    /// a connection or a pipe Runique closes.
    ///
    /// # Safety
    /// Only in the child of `fork`.
    unsafe fn guard(alive: RawFd, max_fd: libc::c_int) -> ! {
        // SAFETY: async-signal-safe calls only, as the fork requires.
        unsafe {
            libc::setpgid(0, 0);
            close_all_but(alive, max_fd);
            let mut byte = 0u8;
            // Nothing is ever written: returns at end of file (Runique gone)
            // or on an error, never with data.
            while libc::read(alive, (&raw mut byte).cast(), 1) < 0
                && io::Error::last_os_error().raw_os_error() == Some(libc::EINTR)
            {}
            // Its own group, never Runique's: `getpid` is the group it leads.
            libc::killpg(libc::getpid(), libc::SIGKILL);
            libc::_exit(0)
        }
    }

    /// # Safety
    /// Only in the child of `fork`.
    unsafe fn close_all_but(keep: RawFd, max_fd: libc::c_int) {
        #[cfg(target_os = "linux")]
        // SAFETY: closes descriptors of this process only.
        unsafe {
            let below = keep == 0
                || libc::syscall(libc::SYS_close_range, 0u32, (keep - 1) as u32, 0u32) == 0;
            let above =
                libc::syscall(libc::SYS_close_range, (keep + 1) as u32, u32::MAX, 0u32) == 0;
            if below && above {
                return;
            }
        }
        for fd in 0..max_fd {
            if fd != keep {
                // SAFETY: as above; a descriptor not open answers EBADF.
                unsafe {
                    libc::close(fd);
                }
            }
        }
    }

    #[cfg(all(test, target_os = "linux"))]
    mod tests {
        use std::{
            mem::ManuallyDrop,
            os::unix::process::CommandExt,
            process::Command,
            time::{Duration, Instant},
        };

        use super::Guardian;

        fn until(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
            let deadline = Instant::now() + limit;
            while Instant::now() < deadline {
                if done() {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            done()
        }

        fn gone(pid: i32) -> bool {
            !std::path::Path::new(&format!("/proc/{pid}")).exists()
        }

        /// Runique gone without a word: its end of the pipe closes, nothing
        /// else. The guardian kills the group, itself included.
        #[test]
        fn the_group_dies_when_runique_dies_without_a_word() {
            let guardian = ManuallyDrop::new(Guardian::start().unwrap());
            let mut sleep = Command::new("sleep")
                .arg("300")
                .process_group(guardian.group())
                .spawn()
                .unwrap();
            let pid = guardian.group();
            // SAFETY: `guardian` is never used nor dropped again.
            drop(unsafe { std::ptr::read(&guardian._alive) });
            assert!(until(Duration::from_secs(5), || {
                sleep.try_wait().unwrap().is_some()
            }));
            let mut status = 0;
            // SAFETY: reaps the guardian, our child.
            assert_eq!(unsafe { libc::waitpid(pid, &mut status, 0) }, pid);
            assert!(libc::WIFSIGNALED(status));
            assert_eq!(libc::WTERMSIG(status), libc::SIGKILL);
        }

        #[test]
        fn dropped_it_kills_the_group_and_is_reaped() {
            let guardian = Guardian::start().unwrap();
            let pid = guardian.group();
            let mut sleep = Command::new("sleep")
                .arg("300")
                .process_group(pid)
                .spawn()
                .unwrap();
            drop(guardian);
            assert!(until(Duration::from_secs(5), || {
                sleep.try_wait().unwrap().is_some()
            }));
            assert!(gone(pid), "no zombie left");
        }

        #[test]
        fn it_holds_no_descriptor_of_runique() {
            let mut fds = [0; 2];
            // Closed on exec: a program another test starts meanwhile doesn't
            // keep it. The guardian never execs: only its own closing counts.
            // SAFETY: two descriptors written into `fds`.
            assert_eq!(unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC) }, 0);
            let guardian = Guardian::start().unwrap();
            // SAFETY: our end, closed once.
            unsafe { libc::close(fds[1]) };
            // End of file only if the guardian kept no copy of `fds[1]`;
            // waited for 5 s at most.
            let mut ready = libc::pollfd {
                fd: fds[0],
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: one `pollfd` read and written.
            let polled = unsafe { libc::poll(&mut ready, 1, 5000) };
            let mut byte = 0u8;
            // SAFETY: one byte read into `byte`, once `poll` says it won't block.
            let read =
                (polled == 1).then(|| unsafe { libc::read(fds[0], (&raw mut byte).cast(), 1) });
            // SAFETY: our end, closed once.
            unsafe { libc::close(fds[0]) };
            assert_eq!(read, Some(0), "the guardian keeps a copy of the pipe");
            drop(guardian);
        }

        #[test]
        fn it_leads_a_group_of_its_own() {
            let guardian = Guardian::start().unwrap();
            // SAFETY: plain queries of process groups.
            let (group, ours) = unsafe { (libc::getpgid(guardian.group()), libc::getpgid(0)) };
            assert_eq!(group, guardian.group());
            assert_ne!(group, ours);
        }
    }
}

#[cfg(windows)]
mod job {
    use std::{ffi::c_void, io};

    use windows_sys::Win32::{
        Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE},
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First,
                Thread32Next,
            },
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
                SetInformationJobObject, TerminateJobObject,
            },
            Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME},
        },
    };

    /// A job killing its processes when closed.
    pub(super) struct Job(HANDLE);

    // SAFETY: a job handle may be used and closed from any thread.
    unsafe impl Send for Job {}
    // SAFETY: as above.
    unsafe impl Sync for Job {}

    impl Job {
        /// A new job holding `process`, started paused, then let go.
        pub(super) fn holding(process: *mut c_void, pid: u32) -> io::Result<Self> {
            // SAFETY: an unnamed job with the default security.
            let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
            if handle.is_null() {
                return Err(io::Error::last_os_error());
            }
            let job = Self(handle);
            // SAFETY: a plain C struct, all zeroes is a valid value.
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            // SAFETY: `limits` is the struct this class reads, of its size.
            let set = unsafe {
                SetInformationJobObject(
                    job.0,
                    JobObjectExtendedLimitInformation,
                    (&raw const limits).cast(),
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                )
            };
            if set == 0 {
                return Err(io::Error::last_os_error());
            }
            // SAFETY: `process` is the live handle of the child just started.
            if unsafe { AssignProcessToJobObject(job.0, process) } == 0 {
                return Err(io::Error::last_os_error());
            }
            resume(pid)?;
            Ok(job)
        }

        pub(super) fn terminate(&self) {
            // SAFETY: a job this struct owns.
            unsafe {
                TerminateJobObject(self.0, 1);
            }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: a handle this struct alone owns; closing it kills
            // what the job still holds.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }

    /// Lets go the only thread of `pid`, started paused.
    fn resume(pid: u32) -> io::Result<()> {
        // SAFETY: a snapshot of every thread, closed below.
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
        if snapshot == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let resumed = first_thread_of(snapshot, pid).and_then(|thread| {
            // SAFETY: opened to resume it only, closed below.
            let handle = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, thread) };
            if handle.is_null() {
                return Err(io::Error::last_os_error());
            }
            // SAFETY: a thread handle opened for this.
            let count = unsafe { ResumeThread(handle) };
            // SAFETY: closed once.
            unsafe { CloseHandle(handle) };
            if count == u32::MAX {
                Err(io::Error::last_os_error())
            } else {
                Ok(())
            }
        });
        // SAFETY: closed once.
        unsafe { CloseHandle(snapshot) };
        resumed
    }

    fn first_thread_of(snapshot: HANDLE, pid: u32) -> io::Result<u32> {
        // SAFETY: a plain C struct, all zeroes is a valid value.
        let mut entry: THREADENTRY32 = unsafe { std::mem::zeroed() };
        entry.dwSize = size_of::<THREADENTRY32>() as u32;
        // SAFETY: `entry` is sized as the API asks.
        let mut more = unsafe { Thread32First(snapshot, &mut entry) } != 0;
        while more {
            if entry.th32OwnerProcessID == pid {
                return Ok(entry.th32ThreadID);
            }
            // SAFETY: as above.
            more = unsafe { Thread32Next(snapshot, &mut entry) } != 0;
        }
        Err(io::Error::from(io::ErrorKind::NotFound))
    }

    #[cfg(test)]
    mod tests {
        use std::time::Duration;

        use tokio::process::Command;

        use super::super::spawn_tree;

        /// Runique gone without a word: the job's handle closes with it.
        /// What it holds dies, started paused and let go before.
        #[tokio::test]
        async fn closing_the_job_kills_what_it_holds() {
            let mut command = Command::new("ping");
            command.args(["-n", "300", "127.0.0.1"]).kill_on_drop(true);
            let (mut child, tree) = spawn_tree(command).unwrap();
            // Running, not paused: it still is after a moment.
            tokio::time::sleep(Duration::from_millis(500)).await;
            assert!(child.try_wait().unwrap().is_none());
            drop(tree);
            let ended = tokio::time::timeout(Duration::from_secs(10), child.wait()).await;
            assert!(ended.is_ok(), "the job's close killed nothing");
        }
    }
}

fn spawn_logged(command: Command) -> std::io::Result<(Child, Tree)> {
    spawn_tree(command).inspect_err(|error| {
        crate::runique_log!(
            Level::ERROR,
            error = %error,
            "{}", t(runique_i18n::keys::framework::middleware::log::SUBPROCESS_SPAWN_FAILED)
        );
    })
}

/// Until something accepts connections on `addr`.
pub(crate) async fn until_listening(addr: SocketAddr) {
    while TcpStream::connect(addr).await.is_err() {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Until `pid` or one of its descendants listens where connections to
/// `target` go: another program on the port is never taken for the process.
async fn until_owned(pid: u32, target: SocketAddr) {
    loop {
        let owned = tokio::task::spawn_blocking(move || owned_port(pid, target))
            .await
            .unwrap_or(false);
        if owned {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Starts `first` on `addr` and the task watching it. Without `factory`, a
/// process that stops is not started again: the `Upstream` is down at once.
pub(crate) fn start(
    first: Command,
    factory: Option<CommandFactory>,
    policy: RestartPolicy,
    secret: Arc<str>,
    addr: SocketAddr,
) -> std::io::Result<Supervision> {
    let started = spawn_logged(prepare(first, &secret, addr.port()))?;
    let state = Arc::new(State::default());
    let (stop, stopped) = oneshot::channel::<Stop>();
    tokio::spawn(watch(
        started,
        factory,
        policy,
        secret,
        addr,
        state.clone(),
        stopped,
    ));
    Ok(Supervision {
        state,
        stop: Mutex::new(Some(stop)),
    })
}

/// What ended one start.
pub(in crate::subprocess) enum Ended {
    /// The process stopped by itself.
    Exited(std::io::Result<ExitStatus>),
    /// Runique asked for the stop, or every `Upstream` was dropped.
    Stopped(Result<Stop, oneshot::error::RecvError>),
}

/// Until the process exits or a stop is asked; its port is published once
/// `ready` is. An exit or a stop wins over a readiness seen at the same
/// time: a process that stopped is never published.
pub(in crate::subprocess) async fn until_ended(
    exit: impl Future<Output = std::io::Result<ExitStatus>>,
    stopped: &mut oneshot::Receiver<Stop>,
    ready: impl Future<Output = ()>,
    state: &State,
    port: u16,
) -> Ended {
    tokio::pin!(exit);
    tokio::pin!(ready);
    let mut listens = false;
    loop {
        tokio::select! {
            biased;
            status = &mut exit => {
                state.exited();
                return Ended::Exited(status);
            }
            asked = &mut *stopped => {
                state.exited();
                return Ended::Stopped(asked);
            }
            () = &mut ready, if !listens => {
                listens = true;
                state.listens(port);
            }
        }
    }
}

/// Each start listens on a port of its own: the first on `addr`'s, every
/// restart on one drawn again. The port a stopped process freed may already
/// be taken by another program of the machine, which would get the users'
/// requests and the secret: requests go to a port only once the process
/// started for it listens, and never again after it stops.
async fn watch(
    first: (Child, Tree),
    factory: Option<CommandFactory>,
    policy: RestartPolicy,
    secret: Arc<str>,
    addr: SocketAddr,
    state: Arc<State>,
    mut stopped: oneshot::Receiver<Stop>,
) {
    let mut child = Some(first);
    let mut port = addr.port();
    let mut restarts = 0u32;
    loop {
        let started = Instant::now();
        // Dropped at the end of the block: the tree, killed with it.
        if let Some((mut running, tree)) = child.take() {
            // `wait()` closes the child's stdin first, and a process watching
            // it (Runique gone) would stop at once: held here instead, it
            // closes only when this task ends, with Runique.
            let stdin = running.stdin.take();
            let pid = running.id().unwrap_or(0);
            state.started(pid);
            if let Some(level) = crate::log::log_level!(subprocess.spawn) {
                crate::runique_log!(
                    level,
                    port = port,
                    pid = pid,
                    "{}",
                    t(runique_i18n::keys::framework::middleware::log::SUBPROCESS_STARTED)
                );
            }
            let ready = until_owned(pid, SocketAddr::new(addr.ip(), port));
            match until_ended(running.wait(), &mut stopped, ready, &state, port).await {
                Ended::Exited(status) => {
                    let status = status.map_or_else(|e| e.to_string(), |s| s.to_string());
                    crate::runique_log!(
                        crate::log::log_level!(subprocess.exit).unwrap_or(Level::WARN),
                        port = port,
                        status = %status,
                        "{}", t(runique_i18n::keys::framework::middleware::log::SUBPROCESS_EXITED)
                    );
                }
                Ended::Stopped(asked) => {
                    state.down.store(true, Ordering::Release);
                    match asked {
                        // Runique stops: stdin closed, the time to quit.
                        Ok(Stop { grace, done }) => {
                            drop(stdin);
                            if tokio::time::timeout(grace, running.wait()).await.is_err() {
                                crate::runique_log!(
                                    crate::log::log_level!(subprocess.exit).unwrap_or(Level::WARN),
                                    port = port,
                                    "{}",
                                    tf(
                                        runique_i18n::keys::framework::middleware::log::SUBPROCESS_KILLED_AT_STOP,
                                        &[format!("{grace:?}")],
                                    )
                                );
                                tree.kill();
                                let _ = running.kill().await;
                            }
                            drop(tree);
                            let _ = done.send(());
                        }
                        // Every `Upstream` dropped without asking: at once.
                        Err(_) => {
                            tree.kill();
                            let _ = running.kill().await;
                        }
                    }
                    return;
                }
            }
        }
        if started.elapsed() >= policy.stable_after {
            restarts = 0;
        }
        let Some(factory) = factory.as_ref().filter(|_| restarts < policy.max_restarts) else {
            state.down.store(true, Ordering::Release);
            crate::runique_log!(
                Level::ERROR,
                port = port,
                restarts = restarts,
                "{}",
                t(runique_i18n::keys::framework::middleware::log::SUBPROCESS_GAVE_UP)
            );
            return;
        };
        restarts += 1;
        let delay = policy.delay(restarts);
        crate::runique_log!(
            crate::log::log_level!(subprocess.restart).unwrap_or(Level::WARN),
            port = port,
            "{}",
            tf(
                runique_i18n::keys::framework::middleware::log::SUBPROCESS_RESTARTING,
                &[
                    restarts.to_string(),
                    policy.max_restarts.to_string(),
                    format!("{delay:?}"),
                ],
            )
        );
        tokio::select! {
            asked = &mut stopped => {
                state.down.store(true, Ordering::Release);
                if let Ok(stop) = asked {
                    let _ = stop.done.send(());
                }
                return;
            }
            () = tokio::time::sleep(delay) => {}
        }
        child = match free_port(addr.ip()) {
            Ok(next) => {
                port = next;
                spawn_logged(prepare(factory(), &secret, port)).ok()
            }
            Err(_) => None,
        };
    }
}
