//! The watching task with a process that stops at once: restarts counted,
//! given up, the count reset after a stable run, the wait for readiness.
use std::{
    net::Ipv4Addr,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tokio::process::Command;

use super::Upstream;
use crate::{
    subprocess::{
        PORT_ENV, SECRET_ENV, free_port,
        process::supervise::{Ended, RestartPolicy, State, is_runtime_env, prepare, until_ended},
    },
    test_support::{node_installed, response_text},
};

/// A process that exits with 1 as soon as it starts.
fn exits_at_once() -> Command {
    if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/C", "exit", "1"]);
        command
    } else {
        let mut command = Command::new("sh");
        command.args(["-c", "exit 1"]);
        command
    }
}

/// An upstream whose process exits at once, counting each start.
fn crashing(policy: RestartPolicy) -> (Upstream, Arc<AtomicUsize>) {
    let starts = Arc::new(AtomicUsize::new(0));
    let counter = starts.clone();
    let upstream = Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap())
        .supervise_with(
            Arc::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
                exits_at_once()
            }),
            policy,
        )
        .unwrap();
    (upstream, starts)
}

fn fast(max_restarts: u32, stable_after: Duration) -> RestartPolicy {
    RestartPolicy {
        max_restarts,
        backoff: Duration::from_millis(5),
        stable_after,
    }
}

async fn until(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + limit;
    while Instant::now() < deadline {
        if done() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    done()
}

#[tokio::test]
async fn three_restarts_then_runique_answers_503() {
    let (upstream, starts) = crashing(fast(3, Duration::from_secs(3600)));
    assert!(until(Duration::from_secs(10), || upstream.is_down()).await);
    assert_eq!(starts.load(Ordering::SeqCst), 4, "first start + 3 restarts");

    let req = Request::get("/api/x").body(Body::empty()).unwrap();
    let res = upstream.forward_with(req, false, 1024).await;
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn no_restart_allowed_gives_up_at_the_first_stop() {
    let (upstream, starts) = crashing(fast(0, Duration::from_secs(3600)));
    assert!(until(Duration::from_secs(10), || upstream.is_down()).await);
    assert_eq!(starts.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_run_long_enough_starts_the_count_again() {
    // Every run counts as stable: the limit is never reached.
    let (upstream, starts) = crashing(fast(2, Duration::ZERO));
    assert!(
        until(Duration::from_secs(10), || starts.load(Ordering::SeqCst)
            >= 6)
        .await
    );
    assert!(!upstream.is_down());
}

#[tokio::test]
async fn a_spawned_process_that_stops_is_not_started_again() {
    let upstream = Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap())
        .spawn(exits_at_once())
        .unwrap();
    assert!(until(Duration::from_secs(10), || upstream.is_down()).await);
}

#[tokio::test]
async fn a_missing_program_fails_at_once() {
    let missing = || Command::new("runique-no-such-program-0f3a");
    assert!(
        Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap())
            .spawn(missing())
            .is_err()
    );
    assert!(
        Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap())
            .supervise(missing, 3)
            .is_err()
    );
}

#[tokio::test]
#[serial_test::serial]
async fn ready_when_something_listens_not_before() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let open = Upstream::new(listener.local_addr().unwrap()).unwrap();
    assert!(open.wait_ready(Duration::from_secs(2)).await);

    let closed = Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap());
    let start = Instant::now();
    assert!(!closed.wait_ready(Duration::from_millis(300)).await);
    assert!(start.elapsed() >= Duration::from_millis(300));
}

#[tokio::test]
async fn a_process_that_gave_up_is_not_waited_for() {
    let (upstream, _) = crashing(fast(0, Duration::from_secs(3600)));
    let start = Instant::now();
    assert!(!upstream.wait_ready(Duration::from_secs(8)).await);
    assert!(
        start.elapsed() < Duration::from_secs(4),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn the_wait_doubles_between_attempts() {
    let policy = RestartPolicy::new(3);
    let waits: Vec<_> = (1..=4).map(|n| policy.delay(n)).collect();
    assert_eq!(
        waits,
        [1, 2, 4, 8].map(Duration::from_secs),
        "1 s, then twice as long each time"
    );
}

/// Reads stdin until it closes, then quits.
fn quits_when_stdin_closes() -> Command {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("findstr");
        command.arg("x");
        command
    } else {
        Command::new("cat")
    };
    command.stdout(std::process::Stdio::null());
    command
}

/// Ignores stdin, runs 30 s.
fn ignores_stdin() -> Command {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("ping");
        command.args(["-n", "30", "127.0.0.1"]);
        command
    } else {
        let mut command = Command::new("sleep");
        command.arg("30");
        command
    };
    command.stdout(std::process::Stdio::null());
    command
}

fn counted(make: fn() -> Command, starts: &Arc<AtomicUsize>) -> super::supervise::CommandFactory {
    let starts = starts.clone();
    Arc::new(move || {
        starts.fetch_add(1, Ordering::SeqCst);
        make()
    })
}

#[tokio::test]
async fn a_stop_closes_stdin_and_waits_for_the_process_to_quit() {
    let starts = Arc::new(AtomicUsize::new(0));
    let upstream = Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap())
        .shutdown_grace(Duration::from_secs(20))
        .supervise_with(
            counted(quits_when_stdin_closes, &starts),
            fast(3, Duration::from_secs(3600)),
        )
        .unwrap();
    // Still running: nothing closed its stdin.
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!upstream.is_down());

    let start = Instant::now();
    upstream.shutdown().await;
    // Quit on its own, well before the 20 s it was given.
    assert!(
        start.elapsed() < Duration::from_secs(10),
        "{:?}",
        start.elapsed()
    );
    assert!(upstream.is_down());

    // Stopped on purpose: not started again.
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(starts.load(Ordering::SeqCst), 1);
    let req = Request::get("/api/x").body(Body::empty()).unwrap();
    let res = upstream.forward_with(req, false, 1024).await;
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn a_process_that_ignores_the_stop_is_killed_after_its_grace() {
    let starts = Arc::new(AtomicUsize::new(0));
    let upstream = Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap())
        .shutdown_grace(Duration::from_millis(500))
        .supervise_with(
            counted(ignores_stdin, &starts),
            fast(3, Duration::from_secs(3600)),
        )
        .unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;

    let start = Instant::now();
    upstream.shutdown().await;
    let took = start.elapsed();
    // Waited the grace, then killed — not the 30 s it would have run.
    assert!(took >= Duration::from_millis(500), "{took:?}");
    assert!(took < Duration::from_secs(10), "{took:?}");
    assert_eq!(starts.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_second_stop_returns_at_once() {
    let upstream = Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap())
        .shutdown_grace(Duration::from_millis(500))
        .spawn(quits_when_stdin_closes())
        .unwrap();
    upstream.shutdown().await;
    let start = Instant::now();
    upstream.shutdown().await;
    assert!(start.elapsed() < Duration::from_millis(100));
}

#[tokio::test]
async fn an_upstream_without_process_stops_at_once() {
    Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap())
        .shutdown()
        .await;
}

/// A process that never listens: it stays up, doing nothing.
fn never_listens() -> Command {
    if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/C", "ping", "-n", "30", "127.0.0.1", ">NUL"]);
        command
    } else {
        let mut command = Command::new("sh");
        command.args(["-c", "sleep 30"]);
        command
    }
}

/// Node listening on `RUNIQUE_SUBPROCESS_PORT`: `real` to everything, exits on
/// `/crash` without answering.
fn node_server() -> Command {
    let mut command = Command::new("node");
    command.args([
        "-e",
        "require('node:http').createServer((req, res) => {
            if (req.url === '/crash') process.exit(1);
            res.end('real');
        }).listen(Number(process.env.RUNIQUE_SUBPROCESS_PORT), '127.0.0.1');",
    ]);
    command
}

fn get(path: &str) -> Request<Body> {
    Request::get(path).body(Body::empty()).unwrap()
}

#[tokio::test]
async fn nothing_is_forwarded_before_the_process_listens() {
    let upstream = Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap())
        .spawn(never_listens())
        .unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!upstream.is_down());
    let res = upstream.forward_with(get("/api/x"), false, 1024).await;
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert!(!upstream.wait_ready(Duration::from_millis(200)).await);
}

#[tokio::test]
async fn a_restart_listens_elsewhere_and_the_freed_port_gets_nothing() {
    if !node_installed() {
        eprintln!("node absent: test skipped");
        return;
    }
    // Long enough for the other program to take the port before the restart.
    let policy = RestartPolicy {
        max_restarts: 3,
        backoff: Duration::from_millis(300),
        stable_after: Duration::from_secs(3600),
    };
    let upstream = Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap())
        .supervise_with(Arc::new(node_server), policy)
        .unwrap();
    assert!(upstream.wait_ready(Duration::from_secs(10)).await);
    let first = upstream.addr();
    let res = upstream.forward_with(get("/x"), false, 1024).await;
    assert_eq!(response_text(res).await, "real");

    let _ = upstream.forward_with(get("/crash"), false, 1024).await;
    assert!(until(Duration::from_secs(10), || upstream.target().is_none()).await);

    // Another program of the machine takes the freed port.
    let impostor = loop {
        if let Ok(listener) = tokio::net::TcpListener::bind(first).await {
            break listener;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    };
    let reached = Arc::new(AtomicBool::new(false));
    let seen = reached.clone();
    tokio::spawn(async move {
        while impostor.accept().await.is_ok() {
            seen.store(true, Ordering::SeqCst);
        }
    });

    // 503 until the new process listens, then it answers; never the other.
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let res = upstream.forward_with(get("/x"), false, 1024).await;
        if res.status() == StatusCode::OK {
            assert_eq!(response_text(res).await, "real");
            break;
        }
        assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert!(Instant::now() < deadline, "node never came back");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_ne!(upstream.addr(), first);
    assert!(
        !reached.load(Ordering::SeqCst),
        "a request reached the freed port"
    );
}

#[tokio::test]
async fn a_port_another_program_holds_is_never_used() {
    if !node_installed() {
        eprintln!("node absent: test skipped");
        return;
    }
    // Another program holds the port before Node starts: Node can't listen,
    // and what does listen there is not Node.
    let impostor = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = impostor.local_addr().unwrap().port();
    let received = Arc::new(AtomicUsize::new(0));
    let seen = received.clone();
    let reached = Arc::new(AtomicBool::new(false));
    let touched = reached.clone();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = impostor.accept().await {
            touched.store(true, Ordering::SeqCst);
            let mut buffer = [0u8; 1024];
            if let Ok(read) = tokio::io::AsyncReadExt::read(&mut socket, &mut buffer).await {
                seen.fetch_add(read, Ordering::SeqCst);
            }
        }
    });
    let upstream = Upstream::local(port)
        .supervise_with(Arc::new(node_server), fast(0, Duration::from_secs(3600)))
        .unwrap();
    assert!(!upstream.wait_ready(Duration::from_secs(3)).await);
    let res = upstream.forward_with(get("/x"), false, 1024).await;
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        received.load(Ordering::SeqCst),
        0,
        "a byte reached the other program"
    );
    assert!(
        !reached.load(Ordering::SeqCst),
        "the other program got a connection"
    );
}

#[test]
fn a_new_start_is_never_taken_for_the_one_before() {
    let state = State::default();
    assert_eq!(state.current(), None);
    state.started(42);
    assert_eq!(state.current(), None, "not listening yet");
    state.listens(8080);
    let first = state.current().unwrap();
    assert_eq!((first.pid, first.port), (42, 8080));
    assert_eq!(
        state.current(),
        Some(first),
        "the same start reads the same"
    );
    state.exited();
    assert_eq!(state.current(), None);
    // Same id, same port: still another start.
    state.started(42);
    state.listens(8080);
    let second = state.current().unwrap();
    assert_ne!(second, first);
}

#[test]
fn a_start_without_a_process_or_a_port_is_never_current() {
    let state = State::default();
    state.started(0);
    state.listens(8080);
    assert_eq!(state.current(), None);
    let state = State::default();
    state.listens(8080);
    assert_eq!(state.current(), None, "a port with no start");
}

#[test]
fn a_new_start_withdraws_the_port_of_the_one_before() {
    let state = State::default();
    state.started(1);
    state.listens(8080);
    // Restarted without an exit seen: the old port is not the new process's.
    state.started(2);
    assert_eq!(state.current(), None);
}

/// The port each test start of the race below listens on.
fn port_of(pid: u32) -> u16 {
    (pid % 60_000 + 1) as u16
}

#[test]
fn an_id_and_a_port_read_together_come_from_the_same_start() {
    let state = Arc::new(State::default());
    let finished = Arc::new(AtomicBool::new(false));
    let writer = {
        let state = state.clone();
        std::thread::spawn(move || {
            for pid in 1..=200_000u32 {
                state.started(pid);
                state.listens(port_of(pid));
                if pid != 200_000 {
                    state.exited();
                }
            }
        })
    };
    let readers: Vec<_> = (0..3)
        .map(|_| {
            let (state, finished) = (state.clone(), finished.clone());
            std::thread::spawn(move || {
                loop {
                    // Read before the state: once set, the state read next
                    // is the last start's.
                    let last = finished.load(Ordering::SeqCst);
                    if let Some(run) = state.current() {
                        assert_eq!(run.port, port_of(run.pid), "{run:?}");
                        if run.pid == 200_000 {
                            return Some(run.pid);
                        }
                    }
                    if last {
                        return None;
                    }
                    std::hint::spin_loop();
                }
            })
        })
        .collect();
    writer.join().unwrap();
    finished.store(true, Ordering::SeqCst);
    for reader in readers {
        assert_eq!(reader.join().unwrap(), Some(200_000));
    }
}

/// A future that records it ran to its end.
fn marked(done: &Arc<AtomicBool>) -> impl Future<Output = ()> + use<> {
    let done = done.clone();
    async move { done.store(true, Ordering::SeqCst) }
}

fn exit_now() -> std::future::Ready<std::io::Result<std::process::ExitStatus>> {
    std::future::ready(Ok(std::process::ExitStatus::default()))
}

#[tokio::test]
async fn an_exit_wins_over_a_readiness_seen_at_the_same_time() {
    let state = State::default();
    state.started(7);
    let (_stop, mut stopped) = tokio::sync::oneshot::channel();
    let published = Arc::new(AtomicBool::new(false));
    let ended = until_ended(exit_now(), &mut stopped, marked(&published), &state, 8080).await;
    assert!(matches!(ended, Ended::Exited(Ok(_))));
    assert!(!published.load(Ordering::SeqCst));
    assert_eq!(state.current(), None);
}

#[tokio::test]
async fn a_stop_wins_over_a_readiness_seen_at_the_same_time() {
    let state = State::default();
    state.started(7);
    let (stop, mut stopped) = tokio::sync::oneshot::channel();
    drop(stop);
    let published = Arc::new(AtomicBool::new(false));
    let ended = until_ended(
        std::future::pending(),
        &mut stopped,
        marked(&published),
        &state,
        8080,
    )
    .await;
    assert!(matches!(ended, Ended::Stopped(Err(_))));
    assert!(!published.load(Ordering::SeqCst));
    assert_eq!(state.current(), None);
}

#[tokio::test]
async fn an_exit_seen_with_a_stop_is_taken_as_an_exit() {
    let state = State::default();
    state.started(7);
    let (stop, mut stopped) = tokio::sync::oneshot::channel();
    drop(stop);
    let ended = until_ended(
        exit_now(),
        &mut stopped,
        std::future::pending(),
        &state,
        8080,
    )
    .await;
    // The stop is left for the wait before a restart, which takes it.
    assert!(matches!(ended, Ended::Exited(_)));
}

#[tokio::test]
async fn the_port_is_published_once_ready_and_withdrawn_at_the_exit() {
    let state = Arc::new(State::default());
    state.started(7);
    let (exit, exited) = tokio::sync::oneshot::channel::<()>();
    let watching = {
        let state = state.clone();
        tokio::spawn(async move {
            let (_stop, mut stopped) = tokio::sync::oneshot::channel();
            let exit = async move {
                let _ = exited.await;
                Ok(std::process::ExitStatus::default())
            };
            until_ended(exit, &mut stopped, std::future::ready(()), &state, 8080).await
        })
    };
    assert!(until(Duration::from_secs(5), || state.current().is_some()).await);
    assert_eq!(
        state.current().map(|run| (run.pid, run.port)),
        Some((7, 8080))
    );
    exit.send(()).unwrap();
    assert!(matches!(watching.await.unwrap(), Ended::Exited(_)));
    assert_eq!(state.current(), None);
}

#[tokio::test]
async fn a_process_that_never_gets_ready_is_never_published() {
    let state = Arc::new(State::default());
    state.started(7);
    let (_stop, mut stopped) = tokio::sync::oneshot::channel();
    let exit = async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        Ok(std::process::ExitStatus::default())
    };
    let ended = until_ended(exit, &mut stopped, std::future::pending(), &state, 8080).await;
    assert!(matches!(ended, Ended::Exited(_)));
    assert_eq!(state.current(), None);
}

/// The variables `command` sets (`Some`) or withholds (`None`).
fn envs_of(command: &Command) -> std::collections::HashMap<String, Option<String>> {
    command
        .as_std()
        .get_envs()
        .map(|(name, value)| {
            (
                name.to_string_lossy().into_owned(),
                value.map(|value| value.to_string_lossy().into_owned()),
            )
        })
        .collect()
}

#[test]
#[serial_test::serial]
fn only_the_system_allowlist_and_what_the_command_sets_are_handed_down() {
    // Secrets no name filter would catch: only an allowlist does.
    const INHERITED: [&str; 3] = ["SMTP_PASS", "DATABASE_URL_PG", "RUNIQUE_TEST_INHERITED"];
    const SET: &str = "RUNIQUE_TEST_SET";
    // SAFETY: serialized with the other tests that change the environment.
    unsafe {
        for name in INHERITED {
            std::env::set_var(name, "theirs");
        }
        std::env::set_var(SET, "theirs");
    }
    let mut command = Command::new("node");
    command.env(SET, "mine");
    let envs = envs_of(&prepare(command, "s", 1));
    // SAFETY: as above.
    unsafe {
        for name in INHERITED {
            std::env::remove_var(name);
        }
        std::env::remove_var(SET);
    }
    for name in INHERITED {
        assert!(!envs.contains_key(name), "{name}");
    }
    assert_eq!(envs.get(SET), Some(&Some("mine".to_string())));
    // Windows writes it `Path`, and ignores the case of names.
    let handed = envs
        .iter()
        .find(|(name, _)| {
            if cfg!(windows) {
                name.eq_ignore_ascii_case("PATH")
            } else {
                *name == "PATH"
            }
        })
        .and_then(|(_, value)| value.clone());
    assert_eq!(handed, std::env::var("PATH").ok());
    assert_eq!(envs.get(SECRET_ENV), Some(&Some("s".to_string())));
    assert_eq!(envs.get(PORT_ENV), Some(&Some("1".to_string())));
    assert!(
        envs.keys().all(|name| is_runtime_env(name.as_ref())
            || [SET, SECRET_ENV, PORT_ENV].contains(&name.as_str())),
        "{envs:?}"
    );
}

#[test]
fn a_system_variable_the_command_removes_is_not_handed_down() {
    let mut command = Command::new("node");
    command.env_remove("PATH");
    let envs = envs_of(&prepare(command, "s", 1));
    assert!(!envs.contains_key("PATH"));
}

#[test]
fn the_secret_and_the_port_are_runique_s_whatever_the_command_sets() {
    let mut command = Command::new("node");
    command.env(SECRET_ENV, "forged").env(PORT_ENV, "80");
    let envs = envs_of(&prepare(command, "s", 1));
    assert_eq!(envs.get(SECRET_ENV), Some(&Some("s".to_string())));
    assert_eq!(envs.get(PORT_ENV), Some(&Some("1".to_string())));
}

#[test]
fn the_allowlist_holds_only_what_a_process_needs_to_run() {
    assert!(is_runtime_env("PATH".as_ref()));
    for secret in [
        "DATABASE_URL",
        "SMTP_PASS",
        "AWS_ACCESS_KEY_ID",
        "GITHUB_TOKEN",
        "HOME",
        "NODE_OPTIONS",
    ] {
        assert!(!is_runtime_env(secret.as_ref()), "{secret}");
    }
    #[cfg(windows)]
    {
        assert!(is_runtime_env("systemroot".as_ref()));
        assert!(is_runtime_env("Path".as_ref()));
        assert!(is_runtime_env("TEMP".as_ref()));
    }
    #[cfg(not(windows))]
    {
        assert!(is_runtime_env("LANG".as_ref()));
        assert!(!is_runtime_env("path".as_ref()));
        assert!(!is_runtime_env("TEMP".as_ref()));
    }
}

#[tokio::test]
#[serial_test::serial]
async fn the_started_process_sees_none_of_the_server_s_environment() {
    const INHERITED: &str = "RUNIQUE_TEST_SERVER_ONLY";
    // SAFETY: serialized with the other tests that change the environment.
    unsafe { std::env::set_var(INHERITED, "theirs") };
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/C", "set"]);
        command
    } else {
        let mut command = Command::new("sh");
        command.args(["-c", "env"]);
        command
    };
    command.env("RUNIQUE_TEST_EXPLICIT", "passed");
    let output = prepare(command, "s", 1)
        .stdin(std::process::Stdio::null())
        .output()
        .await
        .expect("the command starts");
    // SAFETY: as above.
    unsafe { std::env::remove_var(INHERITED) };
    assert!(output.status.success());
    let names: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            line.split_once('=')
                .map(|(name, _)| name.to_ascii_uppercase())
        })
        .collect();
    assert!(!names.iter().any(|name| name == INHERITED), "{names:?}");
    assert!(names.iter().any(|name| name == "RUNIQUE_TEST_EXPLICIT"));
}

#[cfg(unix)]
#[tokio::test]
async fn the_process_runs_in_a_group_of_its_own() {
    let mut command = Command::new("sh");
    command.args(["-c", "sleep 30"]);
    let mut child = prepare(command, "s", 1).spawn().unwrap();
    let pid = libc::pid_t::try_from(child.id().unwrap()).unwrap();
    // SAFETY: plain queries of process groups.
    let (group, ours) = unsafe { (libc::getpgid(pid), libc::getpgid(0)) };
    let _ = child.kill().await;
    assert_eq!(group, pid);
    assert_ne!(group, ours);
}

/// A launcher starting `sleep 300` in the background, writing its pid to
/// `pid_file`, then running `then`.
#[cfg(unix)]
fn launcher(pid_file: &std::path::Path, then: &str) -> Command {
    let mut command = Command::new("sh");
    command.arg("-c").arg(format!(
        "sleep 300 & echo $! > '{}'; {then}",
        pid_file.display()
    ));
    command
}

/// The pid the launcher wrote, once written.
#[cfg(unix)]
async fn descendant(pid_file: &std::path::Path) -> libc::pid_t {
    let read = || {
        std::fs::read_to_string(pid_file)
            .ok()
            .and_then(|text| text.trim().parse::<libc::pid_t>().ok())
    };
    assert!(until(Duration::from_secs(5), || read().is_some()).await);
    read().unwrap()
}

/// Gone, or a zombie waiting for whoever adopted it.
#[cfg(unix)]
fn dead(pid: libc::pid_t) -> bool {
    match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        Err(_) => true,
        Ok(stat) => stat
            .rsplit_once(')')
            .is_some_and(|(_, rest)| rest.trim_start().starts_with('Z')),
    }
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_descendant_dies_with_the_launcher_that_exits() {
    let pid_file = std::env::temp_dir().join(format!("runique-tree-exit-{}", std::process::id()));
    let _ = std::fs::remove_file(&pid_file);
    let upstream = Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap())
        .spawn(launcher(&pid_file, "exit 0"))
        .unwrap();
    let sleep = descendant(&pid_file).await;
    assert!(until(Duration::from_secs(10), || upstream.is_down()).await);
    assert!(
        until(Duration::from_secs(5), || dead(sleep)).await,
        "pid {sleep}"
    );
    let _ = std::fs::remove_file(&pid_file);
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_descendant_dies_when_runique_stops_the_launcher() {
    let pid_file = std::env::temp_dir().join(format!("runique-tree-stop-{}", std::process::id()));
    let _ = std::fs::remove_file(&pid_file);
    // `cat` quits when stdin closes, as asked; the `sleep` doesn't care.
    let upstream = Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap())
        .shutdown_grace(Duration::from_secs(2))
        .spawn(launcher(&pid_file, "cat"))
        .unwrap();
    let sleep = descendant(&pid_file).await;
    upstream.shutdown().await;
    assert!(
        until(Duration::from_secs(5), || dead(sleep)).await,
        "pid {sleep}"
    );
    let _ = std::fs::remove_file(&pid_file);
}

/// Node starting `ping` for 300 s, writing its pid to `pid_file`, then
/// quitting at once or once its stdin closes. `detached`: otherwise Node puts
/// its children in a job of its own, which kills them with it, and the test
/// would see Node's job, not Runique's.
#[cfg(windows)]
fn node_launcher(pid_file: &std::path::Path, quit_at_once: bool) -> Command {
    let then = if quit_at_once {
        "process.exit(0);"
    } else {
        "process.stdin.on('close', () => process.exit(0)); process.stdin.resume();"
    };
    let script = format!(
        "const c = require('child_process').spawn('ping', ['-n', '300', '127.0.0.1'], {{ stdio: 'ignore', detached: true }}); \
         require('fs').writeFileSync({:?}, String(c.pid)); {then}",
        pid_file.display().to_string()
    );
    let mut command = Command::new("node");
    command.arg("-e").arg(script);
    command
}

#[cfg(windows)]
async fn windows_descendant(pid_file: &std::path::Path) -> u32 {
    let read = || {
        std::fs::read_to_string(pid_file)
            .ok()
            .and_then(|text| text.trim().parse::<u32>().ok())
    };
    assert!(until(Duration::from_secs(15), || read().is_some()).await);
    read().unwrap()
}

/// Still running, as Windows says it: a process gone can't be opened, or
/// has an exit code.
#[cfg(windows)]
fn windows_alive(pid: u32) -> bool {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, STILL_ACTIVE},
        System::Threading::{GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
    };
    // SAFETY: opened to read its exit code only, closed below.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return false;
    }
    let mut code = 0u32;
    // SAFETY: one `u32` written.
    let read = unsafe { GetExitCodeProcess(process, &mut code) };
    // SAFETY: closed once.
    unsafe { CloseHandle(process) };
    read != 0 && code == STILL_ACTIVE as u32
}

#[cfg(windows)]
#[tokio::test]
async fn a_descendant_dies_with_the_launcher_that_exits_on_windows() {
    if !node_installed() {
        eprintln!("node absent: test skipped");
        return;
    }
    let pid_file = std::env::temp_dir().join(format!("runique-tree-exit-{}", std::process::id()));
    let _ = std::fs::remove_file(&pid_file);
    let upstream = Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap())
        .spawn(node_launcher(&pid_file, true))
        .unwrap();
    let ping = windows_descendant(&pid_file).await;
    assert!(until(Duration::from_secs(15), || upstream.is_down()).await);
    assert!(
        until(Duration::from_secs(10), || !windows_alive(ping)).await,
        "pid {ping}"
    );
    let _ = std::fs::remove_file(&pid_file);
}

#[cfg(windows)]
#[tokio::test]
async fn a_descendant_dies_when_runique_stops_the_launcher_on_windows() {
    if !node_installed() {
        eprintln!("node absent: test skipped");
        return;
    }
    let pid_file = std::env::temp_dir().join(format!("runique-tree-stop-{}", std::process::id()));
    let _ = std::fs::remove_file(&pid_file);
    let upstream = Upstream::local(free_port(Ipv4Addr::LOCALHOST.into()).unwrap())
        .shutdown_grace(Duration::from_secs(2))
        .spawn(node_launcher(&pid_file, false))
        .unwrap();
    let ping = windows_descendant(&pid_file).await;
    upstream.shutdown().await;
    assert!(
        until(Duration::from_secs(10), || !windows_alive(ping)).await,
        "pid {ping}"
    );
    let _ = std::fs::remove_file(&pid_file);
}

/// Lines kept in memory, for a test to read.
#[derive(Clone, Default)]
struct Said(Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Said {
    fn write(&mut self, line: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(line);
        Ok(line.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// What the watching task says under `log`, until it gives the process up.
async fn said_while_crashing(log: crate::log::RuniqueLog) -> String {
    let said = Said::default();
    let writer = said.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    // The watching task runs on this test's thread.
    let _listening = tracing::subscriber::set_default(subscriber);
    crate::log::reset_log_for_test();
    crate::log::log_init(log);
    let (upstream, _) = crashing(fast(1, Duration::from_secs(60)));
    assert!(until(Duration::from_secs(10), || upstream.is_down()).await);
    crate::log::reset_log_for_test();
    let said = said.0.lock().unwrap();
    String::from_utf8_lossy(&said).into_owned()
}

#[tokio::test]
#[serial_test::serial]
async fn failures_are_said_with_every_channel_unset() {
    use crate::translation::t;
    use runique_i18n::keys::framework::middleware::log::{
        SUBPROCESS_EXITED, SUBPROCESS_GAVE_UP, SUBPROCESS_STARTED,
    };
    let said = said_while_crashing(crate::log::RuniqueLog::new()).await;
    let level_of = |key| {
        let text = t(key);
        let line = said.lines().find(|line| line.contains(&*text));
        line.and_then(|line| line.split_whitespace().nth(1))
    };
    assert_eq!(level_of(SUBPROCESS_EXITED), Some("WARN"), "{said}");
    assert_eq!(level_of(SUBPROCESS_GAVE_UP), Some("ERROR"), "{said}");
    assert_eq!(level_of(SUBPROCESS_STARTED), None, "{said}");
}

#[tokio::test]
#[serial_test::serial]
async fn a_channel_changes_its_own_lines_and_never_the_giving_up() {
    use tracing::Level;

    use crate::translation::t;
    use runique_i18n::keys::framework::middleware::log::{
        SUBPROCESS_EXITED, SUBPROCESS_GAVE_UP, SUBPROCESS_STARTED,
    };
    let log = crate::log::RuniqueLog::new().subprocess(|s| {
        s.spawn(Level::INFO)
            .exit(Level::DEBUG)
            .restart(Level::DEBUG)
    });
    let said = said_while_crashing(log).await;
    let level_of = |key| {
        let text = t(key);
        let line = said.lines().find(|line| line.contains(&*text));
        line.and_then(|line| line.split_whitespace().nth(1))
    };
    assert_eq!(level_of(SUBPROCESS_STARTED), Some("INFO"), "{said}");
    assert_eq!(level_of(SUBPROCESS_EXITED), Some("DEBUG"), "{said}");
    assert_eq!(level_of(SUBPROCESS_GAVE_UP), Some("ERROR"), "{said}");
}
