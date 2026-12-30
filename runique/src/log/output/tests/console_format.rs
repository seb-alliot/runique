use std::{
    io,
    sync::{Arc, Mutex},
};

use tracing_subscriber::{fmt, layer::SubscriberExt};

use super::*;

#[derive(Clone, Default)]
struct Written(Arc<Mutex<Vec<u8>>>);

impl io::Write for Written {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// What the console shows of `events`.
fn shown(ansi: bool, events: impl FnOnce()) -> String {
    let written = Written::default();
    let writer = written.clone();
    let console = fmt::layer()
        .event_format(ConsoleEvent::new())
        .with_ansi(ansi)
        .with_writer(move || writer.clone());
    tracing::subscriber::with_default(tracing_subscriber::registry().with(console), events);
    let bytes = written.0.lock().unwrap().clone();
    String::from_utf8(bytes).expect("utf-8")
}

fn query() {
    let _request = tracing::info_span!("request", method = "GET").entered();
    tracing::debug!(target: "sqlx::query", summary = "SELECT 1", rows_returned = 1);
}

#[test]
fn a_query_shows_sql_instead_of_its_level() {
    let line = shown(false, query);
    let (time, said) = line.split_at("2026-12-30 19:28:29".len());
    assert!(time.starts_with("20"), "{line}");
    assert!(
        said.starts_with("   SQL request{method=\"GET\"}: sqlx::query: "),
        "{line}"
    );
    assert!(said.contains("rows_returned=1"), "{line}");
    assert!(!line.contains("DEBUG"), "{line}");
    assert!(!line.contains('\u{1b}'), "{line}");
}

#[test]
fn the_sql_label_is_colored_on_a_terminal() {
    let line = shown(true, query);
    assert!(line.contains("\u{1b}[36m  SQL\u{1b}[0m "), "{line}");
}

#[test]
fn a_slow_query_and_the_other_lines_keep_their_level() {
    let lines = shown(false, || {
        tracing::warn!(target: "sqlx::query", "slow statement");
        tracing::debug!(target: "sqlx::pool", "acquired");
        tracing::info!(target: "runique::log::db", "connected");
    });
    let levels: Vec<&str> = lines
        .lines()
        .filter_map(|line| line.split_whitespace().nth(2))
        .collect();
    assert_eq!(levels, ["WARN", "DEBUG", "INFO"], "{lines}");
}
