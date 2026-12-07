//! The upstream process, watched: restarted when it stops, up to a limit;
//! past it, the proxy answers 503 until Runique restarts.
use std::{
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

use super::{PORT_ENV, SECRET_ENV, is_sensitive_env};
use crate::{
    translation::{t, tf},
    utils::{free_port, owned_port},
};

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

/// What the watching task tells the proxy.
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

    /// The state the watching task keeps, for the proxy's connector.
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

/// What every start of the process gets: the secret and the port, a piped
/// stdin (closed when Runique stops, however it stops), killed with its
/// handle, and none of the inherited secrets the command didn't set itself.
pub(crate) fn prepare(mut command: Command, secret: &str, port: u16) -> Command {
    let explicit: Vec<std::ffi::OsString> = command
        .as_std()
        .get_envs()
        .map(|(name, _)| name.to_os_string())
        .collect();
    for (name, _) in std::env::vars_os() {
        if is_sensitive_env(&name.to_string_lossy()) && !explicit.contains(&name) {
            command.env_remove(&name);
        }
    }
    command
        .env(SECRET_ENV, secret)
        .env(PORT_ENV, port.to_string())
        .stdin(Stdio::piped())
        .kill_on_drop(true);
    detach_from_terminal(&mut command);
    command
}

/// The terminal's Ctrl+C goes to every process of its group: the process
/// would stop while Runique still finishes the requests it forwards to it.
/// In a group of its own, only Runique gets it, and stops it afterwards.
fn detach_from_terminal(command: &mut Command) {
    #[cfg(unix)]
    command.process_group(0);
    #[cfg(windows)]
    {
        // CREATE_NEW_PROCESS_GROUP: Ctrl+C is not delivered to the group.
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(CREATE_NEW_PROCESS_GROUP);
    }
}

fn spawn_logged(mut command: Command) -> std::io::Result<Child> {
    command.spawn().inspect_err(|error| {
        crate::runique_log!(
            Level::ERROR,
            error = %error,
            "{}", t(runique_i18n::keys::framework::middleware::log::PROXY_SPAWN_FAILED)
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
/// process that stops is not started again: the proxy is down at once.
pub(crate) fn start(
    first: Command,
    factory: Option<CommandFactory>,
    policy: RestartPolicy,
    secret: Arc<str>,
    addr: SocketAddr,
) -> std::io::Result<Supervision> {
    let child = spawn_logged(prepare(first, &secret, addr.port()))?;
    let state = Arc::new(State::default());
    let (stop, stopped) = oneshot::channel::<Stop>();
    tokio::spawn(watch(
        child,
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
pub(super) enum Ended {
    /// The process stopped by itself.
    Exited(std::io::Result<ExitStatus>),
    /// Runique asked for the stop, or every `Upstream` was dropped.
    Stopped(Result<Stop, oneshot::error::RecvError>),
}

/// Until the process exits or a stop is asked; its port is published once
/// `ready` is. An exit or a stop wins over a readiness seen at the same
/// time: a process that stopped is never published.
pub(super) async fn until_ended(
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
    first: Child,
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
        if let Some(running) = child.as_mut() {
            // `wait()` closes the child's stdin first, and a process watching
            // it (Runique gone) would stop at once: held here instead, it
            // closes only when this task ends, with Runique.
            let stdin = running.stdin.take();
            let pid = running.id().unwrap_or(0);
            state.started(pid);
            let ready = until_owned(pid, SocketAddr::new(addr.ip(), port));
            match until_ended(running.wait(), &mut stopped, ready, &state, port).await {
                Ended::Exited(status) => {
                    let status = status.map_or_else(|e| e.to_string(), |s| s.to_string());
                    crate::runique_log!(
                        Level::WARN,
                        port = port,
                        status = %status,
                        "{}", t(runique_i18n::keys::framework::middleware::log::PROXY_EXITED)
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
                                    Level::WARN,
                                    port = port,
                                    "{}",
                                    tf(
                                        runique_i18n::keys::framework::middleware::log::PROXY_KILLED_AT_STOP,
                                        &[format!("{grace:?}")],
                                    )
                                );
                                let _ = running.kill().await;
                            }
                            let _ = done.send(());
                        }
                        // Every `Upstream` dropped without asking: at once.
                        Err(_) => {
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
                t(runique_i18n::keys::framework::middleware::log::PROXY_GAVE_UP)
            );
            return;
        };
        restarts += 1;
        let delay = policy.delay(restarts);
        crate::runique_log!(
            Level::WARN,
            port = port,
            "{}",
            tf(
                runique_i18n::keys::framework::middleware::log::PROXY_RESTARTING,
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
