//! The upstream process, watched: restarted when it stops, up to a limit;
//! past it, the proxy answers 503 until Runique restarts.
use std::{
    process::Stdio,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use tokio::{
    process::{Child, Command},
    sync::oneshot,
};
use tracing::Level;

use super::{PORT_ENV, SECRET_ENV, is_sensitive_env};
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
    down: Arc<AtomicBool>,
    stop: Mutex<Option<oneshot::Sender<Stop>>>,
}

impl Supervision {
    /// The process gave up, or was stopped: no restart left.
    pub(crate) fn is_down(&self) -> bool {
        self.down.load(Ordering::Acquire)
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

/// Starts `first` and the task watching it. Without `factory`, a process
/// that stops is not started again: the proxy is down at once.
pub(crate) fn start(
    first: Command,
    factory: Option<CommandFactory>,
    policy: RestartPolicy,
    secret: Arc<str>,
    port: u16,
) -> std::io::Result<Supervision> {
    let child = spawn_logged(prepare(first, &secret, port))?;
    let down = Arc::new(AtomicBool::new(false));
    let (stop, stopped) = oneshot::channel::<Stop>();
    tokio::spawn(watch(
        child,
        factory,
        policy,
        secret,
        port,
        down.clone(),
        stopped,
    ));
    Ok(Supervision {
        down,
        stop: Mutex::new(Some(stop)),
    })
}

async fn watch(
    first: Child,
    factory: Option<CommandFactory>,
    policy: RestartPolicy,
    secret: Arc<str>,
    port: u16,
    down: Arc<AtomicBool>,
    mut stopped: oneshot::Receiver<Stop>,
) {
    let mut child = Some(first);
    let mut restarts = 0u32;
    loop {
        let started = Instant::now();
        if let Some(running) = child.as_mut() {
            // `wait()` closes the child's stdin first, and a process watching
            // it (Runique gone) would stop at once: held here instead, it
            // closes only when this task ends, with Runique.
            let stdin = running.stdin.take();
            tokio::select! {
                asked = &mut stopped => {
                    down.store(true, Ordering::Release);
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
                status = running.wait() => {
                    let status = status.map_or_else(|e| e.to_string(), |s| s.to_string());
                    crate::runique_log!(
                        Level::WARN,
                        port = port,
                        status = %status,
                        "{}", t(runique_i18n::keys::framework::middleware::log::PROXY_EXITED)
                    );
                }
            }
        }
        if started.elapsed() >= policy.stable_after {
            restarts = 0;
        }
        let Some(factory) = factory.as_ref().filter(|_| restarts < policy.max_restarts) else {
            down.store(true, Ordering::Release);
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
                down.store(true, Ordering::Release);
                if let Ok(stop) = asked {
                    let _ = stop.done.send(());
                }
                return;
            }
            () = tokio::time::sleep(delay) => {}
        }
        child = spawn_logged(prepare(factory(), &secret, port)).ok();
    }
}
