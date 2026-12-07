//! The watching task with a process that stops at once: restarts counted,
//! given up, the count reset after a stable run, the wait for readiness.
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tokio::process::Command;

use super::{Upstream, supervise::RestartPolicy};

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

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// An upstream whose process exits at once, counting each start.
fn crashing(policy: RestartPolicy) -> (Upstream, Arc<AtomicUsize>) {
    let starts = Arc::new(AtomicUsize::new(0));
    let counter = starts.clone();
    let upstream = Upstream::local(free_port())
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
async fn three_restarts_then_the_proxy_answers_503() {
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
    let upstream = Upstream::local(free_port()).spawn(exits_at_once()).unwrap();
    assert!(until(Duration::from_secs(10), || upstream.is_down()).await);
}

#[tokio::test]
async fn a_missing_program_fails_at_once() {
    let missing = || Command::new("runique-no-such-program-0f3a");
    assert!(Upstream::local(free_port()).spawn(missing()).is_err());
    assert!(Upstream::local(free_port()).supervise(missing, 3).is_err());
}

#[tokio::test]
async fn ready_when_something_listens_not_before() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let open = Upstream::new(listener.local_addr().unwrap()).unwrap();
    assert!(open.wait_ready(Duration::from_secs(2)).await);

    let closed = Upstream::local(free_port());
    let start = Instant::now();
    assert!(!closed.wait_ready(Duration::from_millis(300)).await);
    assert!(start.elapsed() >= Duration::from_millis(300));
}

#[tokio::test]
async fn a_process_that_gave_up_is_not_waited_for() {
    let (upstream, _) = crashing(fast(0, Duration::from_secs(3600)));
    let start = Instant::now();
    assert!(!upstream.wait_ready(Duration::from_secs(30)).await);
    assert!(
        start.elapsed() < Duration::from_secs(10),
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
    let upstream = Upstream::local(free_port())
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
    let upstream = Upstream::local(free_port())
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
    let upstream = Upstream::local(free_port())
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
    Upstream::local(free_port()).shutdown().await;
}
