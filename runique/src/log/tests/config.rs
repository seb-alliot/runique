use crate::log::{
    LogFormat, LogRecord, LogRotation, LogSink, log_init, log_level, reset_log_for_test,
};
use tracing_subscriber::{fmt::format::FmtSpan, layer::SubscriberExt};

use super::*;
use crate::test_support::test_dir;
use std::{path::PathBuf, sync::Arc};

#[test]
fn output_is_repeatable_and_cumulative() {
    let log = RuniqueLog::new()
        .output(LogOutput::stdout())
        .output(LogOutput::file("logs/app.json"));
    assert_eq!(log.outputs.len(), 2);
}

#[test]
#[serial_test::serial]
fn a_level_is_read_from_the_active_configuration_only() {
    reset_log_for_test();
    assert_eq!(log_level!(session.store), None, "nothing configured");
    log_init(RuniqueLog::new().session(|s| s.store(Level::WARN)));
    assert_eq!(log_level!(session.store), Some(Level::WARN));
    assert_eq!(log_level!(session.cleanup), None, "a channel left out");
    assert_eq!(log_level!(admin.list), None, "a domain left out");
    reset_log_for_test();
    assert_eq!(log_level!(session.store), None);
}

#[test]
fn external_installs_no_subscriber() {
    // external() must not call try_init (the app owns the subscriber): no guards.
    let guards = RuniqueLog::new().external().init_subscriber();
    assert!(guards.is_empty());
}

#[test]
fn file_defaults_to_daily_rotation() {
    match LogOutput::file("logs/app.log") {
        LogOutput::File {
            path,
            rotation,
            format,
        } => {
            assert_eq!(path, PathBuf::from("logs/app.log"));
            assert_eq!(rotation, LogRotation::Daily);
            assert_eq!(format, LogFormat::Text);
        }
        other => panic!("expected a File output, got {other:?}"),
    }
}

#[test]
fn rotation_overrides_file_and_noops_on_stdout() {
    match LogOutput::file("a.log").rotation(LogRotation::Never) {
        LogOutput::File { rotation, .. } => assert_eq!(rotation, LogRotation::Never),
        other => panic!("expected a File output, got {other:?}"),
    }
    assert!(matches!(
        LogOutput::stdout().rotation(LogRotation::Hourly),
        LogOutput::Stdout
    ));
}

#[test]
fn format_overrides_the_extension_and_noops_on_stdout() {
    match LogOutput::file("logs/app.json").format(LogFormat::Text) {
        LogOutput::File { format, .. } => assert_eq!(format, LogFormat::Text),
        other => panic!("expected a File output, got {other:?}"),
    }
    assert!(matches!(
        LogOutput::stdout().format(LogFormat::Json),
        LogOutput::Stdout
    ));
}

/// The console comes first and colors the fields of the spans: the files
/// after it write their own.
#[test]
fn files_after_the_console_have_no_color_in_their_spans() {
    let dir = test_dir("spans");
    let (text, markdown) = (dir.join("app.log"), dir.join("app.md"));
    let (layers, guards) = RuniqueLog::build_layers(
        FmtSpan::CLOSE,
        vec![
            LogOutput::stdout(),
            LogOutput::file(&text).rotation(LogRotation::Never),
            LogOutput::file(&markdown).rotation(LogRotation::Never),
        ],
    );
    let subscriber = tracing_subscriber::registry().with(layers);
    tracing::subscriber::with_default(subscriber, || {
        let _request = tracing::info_span!("request", method = "GET").entered();
        tracing::warn!(user = 42, "inside the span");
    });
    drop(guards);

    for path in [&text, &markdown] {
        let content = std::fs::read_to_string(path).expect("log file written");
        assert!(!content.contains('\u{1b}'), "ANSI escape: {content}");
        assert!(content.contains("request{method=\"GET\"}"), "{content}");
        assert!(content.contains("inside the span user=42"), "{content}");
    }
    let content = std::fs::read_to_string(&markdown).expect("log file written");
    for line in content.lines() {
        assert!(line.starts_with("- **"), "not a list item: {line}");
        assert!(line.ends_with('`'), "not in a code span: {line}");
    }
    assert!(content.starts_with("- **WARN** "), "{content}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn plain_file_receives_events_and_fields() {
    let dir = test_dir("plain");
    let path = dir.join("app.log");
    // Never rotation → the file name is exactly `path` (no date suffix to resolve).
    let output = LogOutput::file(&path).rotation(LogRotation::Never);
    let (layers, guards) = RuniqueLog::build_layers(FmtSpan::CLOSE, vec![output]);
    let subscriber = tracing_subscriber::registry().with(layers);
    tracing::subscriber::with_default(subscriber, || {
        tracing::error!(user = 42, "boom in plain file");
    });
    drop(guards); // flushes the non-blocking writer thread before we read

    let content = std::fs::read_to_string(&path).expect("log file written");
    assert!(content.contains("boom in plain file"), "got: {content}");
    assert!(content.contains("user"), "field missing: {content}");
    assert!(!content.contains('\u{1b}'), "ANSI escape leaked into file");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn json_file_is_structured() {
    let dir = test_dir("json");
    let path = dir.join("app.json");
    let output = LogOutput::file(&path).rotation(LogRotation::Never);
    let (layers, guards) = RuniqueLog::build_layers(FmtSpan::CLOSE, vec![output]);
    let subscriber = tracing_subscriber::registry().with(layers);
    tracing::subscriber::with_default(subscriber, || {
        tracing::warn!(code = 7, "structured line");
    });
    drop(guards);

    let content = std::fs::read_to_string(&path).expect("log file written");
    let first = content.lines().next().expect("at least one line");
    let v: serde_json::Value = serde_json::from_str(first).expect("each line is valid JSON");
    assert_eq!(v["level"], "WARN");
    assert_eq!(v["fields"]["message"], "structured line");
    assert_eq!(v["fields"]["code"], 7);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn custom_sink_receives_records() {
    type CapturedRecord = (tracing::Level, String, Vec<(&'static str, String)>);

    #[derive(Clone, Default)]
    struct Capture(Arc<std::sync::Mutex<Vec<CapturedRecord>>>);
    impl LogSink for Capture {
        fn log(&self, record: &LogRecord<'_>) {
            self.0.lock().unwrap().push((
                record.level,
                record.message.clone(),
                record.fields.clone(),
            ));
        }
    }

    let cap = Capture::default();
    let (layers, guards) =
        RuniqueLog::build_layers(FmtSpan::CLOSE, vec![LogOutput::sink(cap.clone())]);
    let subscriber = tracing_subscriber::registry().with(layers);
    tracing::subscriber::with_default(subscriber, || {
        tracing::info!(answer = 42, "hello sink");
    });
    drop(guards);

    let recs = cap.0.lock().unwrap();
    assert_eq!(recs.len(), 1);
    let (level, message, fields) = &recs[0];
    assert_eq!(*level, tracing::Level::INFO);
    assert_eq!(message, "hello sink");
    // `message` is split out; only `answer` remains in fields.
    assert_eq!(fields.as_slice(), &[("answer", "42".to_string())]);
}

/// What `.env` turns on for the channels left unset: nothing in
/// production, the useful ones in development, all of them with `DEBUG`.
#[test]
fn env_levels_follow_debug_and_runique_env() {
    use tracing::Level;
    let (info, debug) = (Some(Level::INFO), Some(Level::DEBUG));
    // (useful channel, chatty channel) of a configuration.
    let seen = |log: &RuniqueLog| {
        (
            log.auth.as_ref().and_then(|a| a.login),
            log.forms.as_ref().and_then(|f| f.set_value),
            log.admin.as_ref().and_then(|a| a.list),
        )
    };

    let prod = RuniqueLog::new().with_env_levels(false, false);
    assert_eq!(seen(&prod), (None, None, None));

    let dev = RuniqueLog::new().with_env_levels(true, false);
    assert_eq!(seen(&dev), (info, None, None));

    for dev_too in [false, true] {
        let all = RuniqueLog::new().with_env_levels(dev_too, true);
        assert_eq!(seen(&all), (info, debug, debug), "dev = {dev_too}");
    }
}

#[test]
fn a_level_set_by_hand_survives_the_env_levels() {
    use tracing::Level;
    let log = RuniqueLog::new()
        .auth(|a| a.login(Level::ERROR))
        .forms(|f| f.set_value(Level::TRACE))
        .with_env_levels(true, true);
    assert_eq!(log.auth.as_ref().and_then(|a| a.login), Some(Level::ERROR));
    assert_eq!(
        log.forms.as_ref().and_then(|f| f.set_value),
        Some(Level::TRACE)
    );
    // The channels beside them, left unset, still follow `.env`.
    assert_eq!(log.auth.as_ref().and_then(|a| a.reset), Some(Level::INFO));
    assert_eq!(log.forms.as_ref().and_then(|f| f.field), Some(Level::DEBUG));
}

#[test]
fn manual_keeps_only_what_was_set_by_hand() {
    use tracing::Level;
    let log = RuniqueLog::new()
        .manual()
        .auth(|a| a.login(Level::WARN))
        .with_env_levels(true, true);
    assert_eq!(log.auth.as_ref().and_then(|a| a.login), Some(Level::WARN));
    assert_eq!(log.auth.as_ref().and_then(|a| a.reset), None);
    assert!(log.forms.is_none() && log.session.is_none());
}

// Written from cargo-mutants survivors (2026-10-08): each `dev()` turns
// every channel of its category on, through each setter.
#[test]
fn dev_turns_every_channel_on() {
    use tracing::Level;
    let d = Some(Level::DEBUG);
    let a = AdminTracing::new().dev();
    assert_eq!([a.auth, a.crud, a.list, a.bulk], [d; 4]);
    let m = MiddlewareTracing::new().dev();
    assert_eq!(
        [
            m.csrf,
            m.csp,
            m.cors,
            m.rate_limit,
            m.host_validation,
            m.open_redirect,
            m.anti_bot,
            m.https
        ],
        [d; 8]
    );
    let db = DbTracing::new().dev();
    assert_eq!([db.connect, db.query, db.slow], [d; 3]);
    let e = ErrorsTracing::new().dev();
    assert_eq!([e.http, e.render, e.request], [d; 3]);
    assert_eq!(MailerTracing::new().dev().send, d);
    let s = SessionTracing::new().dev();
    assert_eq!([s.store, s.cleanup, s.exclusive_login, s.library], [d; 4]);
    // The failures of a subprocess keep a level louder than DEBUG.
    let p = SubprocessTracing::new().dev();
    assert_eq!(
        [p.spawn, p.headers, p.exit, p.restart, p.upstream, p.refused],
        [d, d, None, None, None, None]
    );
}

#[test]
fn a_query_is_slow_from_the_limit_on() {
    use std::time::Duration;
    let (second, almost) = (Duration::from_secs(1), Duration::from_millis(999));
    let warn = Some(tracing::Level::WARN);
    let db = DbTracing::new().slow(tracing::Level::WARN);
    assert_eq!([db.level_of(second), db.level_of(almost)], [warn, None]);
    let db = db.slow_after(Duration::from_millis(200));
    assert_eq!(db.level_of(Duration::from_millis(200)), warn);
    assert_eq!(db.level_of(Duration::from_millis(199)), None);
    let off = DbTracing::new().slow_after(Duration::ZERO);
    assert_eq!(off.level_of(second), None);
}

#[test]
fn subprocess_category_keeps_its_levels() {
    use tracing::Level;
    let log = RuniqueLog::new()
        .subprocess(|s| s.spawn(Level::INFO).exit(Level::ERROR))
        .subprocess(|s| s.restart(Level::DEBUG).upstream(Level::TRACE))
        .subprocess(|s| s.refused(Level::WARN));
    let p = log.subprocess.expect("configured");
    assert_eq!(
        [p.spawn, p.exit, p.restart, p.upstream, p.refused],
        [
            Some(Level::INFO),
            Some(Level::ERROR),
            Some(Level::DEBUG),
            Some(Level::TRACE),
            Some(Level::WARN)
        ]
    );
}

/// The line that says how long a request took is a line per request too.
#[test]
fn span_times_follow_the_request_channel() {
    let events = |dev, debug| RuniqueLog::new().with_env_levels(dev, debug).span_events();
    assert_eq!(events(true, false), FmtSpan::NONE);
    assert_eq!(events(false, false), FmtSpan::NONE);
    assert_eq!(events(true, true), FmtSpan::CLOSE);
    assert_eq!(events(false, true), FmtSpan::CLOSE);
    let by_hand = RuniqueLog::new().errors(|e| e.request(tracing::Level::INFO));
    assert_eq!(by_hand.span_events(), FmtSpan::CLOSE);
}

/// `.env` turns the starts on, and leaves alone what already speaks.
#[test]
fn env_levels_never_quieten_a_subprocess_failure() {
    let log = RuniqueLog::new().with_env_levels(true, true);
    let p = log.subprocess.expect("filled");
    assert_eq!(p.spawn, Some(tracing::Level::INFO));
    assert_eq!([p.exit, p.restart, p.upstream, p.refused], [None; 4]);
}

/// `tower_sessions` follows `session.library`, not the level of the rest.
#[test]
fn the_session_library_follows_its_channel() {
    let filter = |log: RuniqueLog, dev: bool, debug: bool| {
        log.with_env_levels(dev, debug).default_filter(dev, debug)
    };
    let new = RuniqueLog::new;
    assert_eq!(filter(new(), false, false), "warn,tower_sessions=warn");
    assert_eq!(filter(new(), false, true), "debug,tower_sessions=debug");
    assert_eq!(
        filter(new(), true, false),
        "info,runique=debug,sqlx::query=debug,tower_sessions=warn"
    );
    assert_eq!(filter(new(), true, true), "debug,tower_sessions=debug");
    let by_hand = new().session(|s| s.library(Level::INFO));
    assert_eq!(
        filter(by_hand, true, false),
        "info,runique=debug,sqlx::query=debug,tower_sessions=info"
    );
    let by_hand = new().session(|s| s.library(Level::DEBUG));
    assert_eq!(
        filter(by_hand, true, false),
        "info,runique=debug,sqlx::query=debug,tower_sessions=debug"
    );
    // Never louder than the level asked for everything.
    let quiet = new().subscriber_level("error");
    assert_eq!(filter(quiet, true, true), "error,tower_sessions=error");
    // Targets named by hand are left alone.
    let named = new().subscriber_level("warn,tower_sessions=trace");
    assert_eq!(filter(named, true, false), "warn,tower_sessions=trace");
}

/// The lines that get through with these two settings of `.env`.
fn shown_with(dev: bool, debug: bool) -> Vec<String> {
    let seen = Seen::default();
    let (layers, guards) =
        RuniqueLog::build_layers(FmtSpan::CLOSE, vec![LogOutput::sink(seen.clone())]);
    let log = RuniqueLog::new().with_env_levels(dev, debug);
    let filter = tracing_subscriber::EnvFilter::new(log.default_filter(dev, debug));
    let subscriber = tracing_subscriber::registry().with(layers).with(filter);
    tracing::subscriber::with_default(subscriber, || {
        tracing::debug!(target: "tower_sessions::service", "saving session");
        tracing::warn!(target: "tower_sessions_core::session", "suspicious");
        tracing::debug!(target: "html5ever::tree_builder", "parsing");
        tracing::info!(target: "hyper::server", "listening");
        tracing::debug!(target: "demo_app::views", "from the application");
        tracing::debug!(target: "runique::log::forms", "from runique");
        tracing::debug!(target: "sqlx::query", "select");
    });
    drop(guards);
    let seen = seen.0.lock().unwrap();
    seen.iter().map(|(_, message)| message.clone()).collect()
}

/// Without `DEBUG`, a channel set to `DEBUG` and the queries of `DB_LOGGING`
/// show in dev; the `debug` lines of the libraries and the application don't.
#[test]
fn dev_alone_shows_no_debug_line_of_a_library() {
    assert_eq!(
        shown_with(true, false),
        ["suspicious", "listening", "from runique", "select"]
    );
}

#[test]
fn debug_shows_every_line_in_dev_and_in_production() {
    let every_line = [
        "saving session",
        "suspicious",
        "parsing",
        "listening",
        "from the application",
        "from runique",
        "select",
    ];
    assert_eq!(shown_with(true, true), every_line);
    assert_eq!(shown_with(false, true), every_line);
}

#[test]
fn production_alone_shows_the_warnings() {
    assert_eq!(shown_with(false, false), ["suspicious"]);
}

/// One line per request and per page: `DEBUG` only.
#[test]
fn env_levels_keep_the_lines_of_every_request_for_debug() {
    use tracing::Level;
    let seen = |debug| {
        let log = RuniqueLog::new().with_env_levels(true, debug);
        (
            log.errors.as_ref().and_then(|e| e.request),
            log.templates.as_ref().and_then(|t| t.render),
            log.db.as_ref().and_then(|d| d.slow),
        )
    };
    assert_eq!(seen(false), (None, None, Some(Level::INFO)));
    assert_eq!(
        seen(true),
        (Some(Level::DEBUG), Some(Level::DEBUG), Some(Level::INFO))
    );
}

#[test]
fn an_output_with_a_level_only_gets_what_reaches_it() {
    let (everything, errors) = (Seen::default(), Seen::default());
    let log = RuniqueLog::new()
        .output(LogOutput::sink(everything.clone()))
        .output_at(tracing::Level::ERROR, LogOutput::sink(errors.clone()));
    let (layers, guards) = RuniqueLog::build_layers(FmtSpan::CLOSE, log.outputs);
    let subscriber = tracing_subscriber::registry().with(layers);
    tracing::subscriber::with_default(subscriber, || {
        tracing::error!("broken");
        tracing::warn!("odd");
        tracing::info!("fine");
    });
    drop(guards);
    let messages = |seen: &Seen| -> Vec<String> {
        let seen = seen.0.lock().unwrap();
        seen.iter().map(|(_, message)| message.clone()).collect()
    };
    assert_eq!(messages(&everything), ["broken", "odd", "fine"]);
    assert_eq!(messages(&errors), ["broken"]);
}

#[test]
fn migration_category_keeps_its_levels() {
    use tracing::Level;
    let log = RuniqueLog::new().migration(|m| m.plan(Level::INFO).rollback(Level::WARN));
    let m = log.migration.expect("configured");
    assert_eq!(
        (m.plan, m.apply, m.rollback),
        (Some(Level::INFO), None, Some(Level::WARN))
    );
}

#[test]
fn sink_records_text_and_boolean_fields() {
    type Captured = Vec<(&'static str, String)>;
    #[derive(Clone, Default)]
    struct Capture(Arc<std::sync::Mutex<Vec<Captured>>>);
    impl LogSink for Capture {
        fn log(&self, record: &LogRecord<'_>) {
            self.0.lock().unwrap().push(record.fields.clone());
        }
    }
    let cap = Capture::default();
    let (layers, guards) =
        RuniqueLog::build_layers(FmtSpan::CLOSE, vec![LogOutput::sink(cap.clone())]);
    let subscriber = tracing_subscriber::registry().with(layers);
    tracing::subscriber::with_default(subscriber, || {
        tracing::info!(who = "alice", ok = true, "fields");
    });
    drop(guards);
    let recs = cap.0.lock().unwrap();
    assert_eq!(
        recs[0].as_slice(),
        &[("who", "alice".to_string()), ("ok", "true".to_string())]
    );
}

// Each builder step hands back the configuration it was given, with its
// own change: a step that rebuilt a default one would lose the others.
#[test]
fn subscriber_level_is_kept_with_the_rest_of_the_configuration() {
    use tracing::Level;
    assert_eq!(RuniqueLog::new().subscriber_level, None);
    let log = RuniqueLog::new()
        .db(|d| d.connect(Level::WARN))
        .output(LogOutput::stdout())
        .subscriber_level("info");
    assert_eq!(log.subscriber_level.as_deref(), Some("info"));
    assert_eq!(log.db.as_ref().and_then(|d| d.connect), Some(Level::WARN));
    assert_eq!(log.outputs.len(), 1);
    // Set again, the last one wins; an owned string is accepted too.
    let log = log.subscriber_level(String::from("trace"));
    assert_eq!(log.subscriber_level.as_deref(), Some("trace"));
}

#[test]
fn external_is_off_by_default_and_keeps_the_rest_of_the_configuration() {
    use tracing::Level;
    assert!(!RuniqueLog::new().external);
    let log = RuniqueLog::new()
        .db(|d| d.connect(Level::WARN))
        .output(LogOutput::stdout())
        .subscriber_level("info")
        .external();
    assert!(log.external);
    assert_eq!(log.db.as_ref().and_then(|d| d.connect), Some(Level::WARN));
    assert_eq!(log.outputs.len(), 1);
    assert_eq!(log.subscriber_level.as_deref(), Some("info"));
}

#[test]
fn admin_and_templates_keep_their_levels_and_the_rest() {
    use tracing::Level;
    let log = RuniqueLog::new()
        .db(|d| d.connect(Level::WARN))
        .admin(|a| a.crud(Level::INFO))
        .admin(|a| a.list(Level::ERROR))
        .templates(|t| t.load(Level::INFO))
        .templates(|t| t.render(Level::TRACE));
    let admin = log.admin.as_ref().expect("admin configured");
    assert_eq!(
        (admin.auth, admin.crud, admin.list, admin.bulk),
        (None, Some(Level::INFO), Some(Level::ERROR), None)
    );
    let templates = log.templates.as_ref().expect("templates configured");
    assert_eq!(
        (templates.load, templates.render),
        (Some(Level::INFO), Some(Level::TRACE))
    );
    assert_eq!(log.db.as_ref().and_then(|d| d.connect), Some(Level::WARN));
    // What was never configured stays off.
    assert!(log.forms.is_none() && log.session.is_none());
}

// `dev()` follows `RUNIQUE_ENV` as this process read it: every category
// at DEBUG in development, the configuration untouched otherwise. The
// test checks the side the process is on; the other side is the one of
// `tests/log/log_subscriber_prod.rs` and `log_subscriber_dev.rs`, one process each.
#[test]
fn dev_turns_the_categories_on_only_in_development() {
    use tracing::Level;
    let log = RuniqueLog::new()
        .db(|d| d.connect(Level::WARN))
        .output(LogOutput::stdout())
        .dev();
    assert_eq!(log.outputs.len(), 1, "the outputs are kept either way");
    if is_dev() {
        assert_eq!(log.db.as_ref().and_then(|d| d.connect), Some(Level::DEBUG));
        assert!(log.forms.is_some() && log.builder.is_some() && log.errors.is_some());
    } else {
        assert_eq!(log.db.as_ref().and_then(|d| d.connect), Some(Level::WARN));
        assert_eq!(log.db.as_ref().and_then(|d| d.query), None);
        assert!(log.forms.is_none() && log.builder.is_none() && log.errors.is_none());
    }
}

#[derive(Clone, Default)]
struct Seen(Arc<std::sync::Mutex<Vec<(tracing::Level, String)>>>);

impl LogSink for Seen {
    fn log(&self, record: &LogRecord<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((record.level, record.message.clone()));
    }
}

/// What `init_subscriber` returns and says, for a configuration that
/// installs nothing (`external`), under a thread-local subscriber.
fn init_and_listen(log: &RuniqueLog) -> (usize, Vec<(tracing::Level, String)>) {
    let seen = Seen::default();
    let (layers, guards) =
        RuniqueLog::build_layers(FmtSpan::CLOSE, vec![LogOutput::sink(seen.clone())]);
    let subscriber = tracing_subscriber::registry().with(layers);
    let given = tracing::subscriber::with_default(subscriber, || log.init_subscriber());
    drop(guards);
    let said = seen.0.lock().unwrap().clone();
    (given.len(), said)
}

#[test]
fn external_with_outputs_warns_that_they_are_ignored() {
    let ignored = crate::translation::t(
        runique_i18n::keys::framework::build::error::EXTERNAL_OUTPUTS_IGNORED,
    )
    .to_string();
    for output in [
        LogOutput::stdout(),
        LogOutput::file("logs/ignored.log"),
        LogOutput::sink(Seen::default()),
    ] {
        let (guards, said) = init_and_listen(&RuniqueLog::new().output(output).external());
        assert_eq!(guards, 0);
        assert_eq!(said, vec![(tracing::Level::WARN, ignored.clone())]);
    }
}

// The other side: nothing to ignore, nothing to say.
#[test]
fn external_without_outputs_says_nothing() {
    let (guards, said) = init_and_listen(&RuniqueLog::new().external());
    assert_eq!(guards, 0);
    assert!(said.is_empty(), "{said:?}");
}

#[test]
fn sink_records_unsigned_float_and_signed_fields() {
    type Captured = Vec<(&'static str, String)>;
    #[derive(Clone, Default)]
    struct Capture(Arc<std::sync::Mutex<Vec<Captured>>>);
    impl LogSink for Capture {
        fn log(&self, record: &LogRecord<'_>) {
            self.0.lock().unwrap().push(record.fields.clone());
        }
    }
    let cap = Capture::default();
    let (layers, guards) =
        RuniqueLog::build_layers(FmtSpan::CLOSE, vec![LogOutput::sink(cap.clone())]);
    let subscriber = tracing_subscriber::registry().with(layers);
    tracing::subscriber::with_default(subscriber, || {
        // `u64::MAX` fits no `i64`: it can only come through `record_u64`.
        tracing::info!(
            big = u64::MAX,
            ratio = 1.5f64,
            neg = -3i64,
            count = 0u64,
            "numbers"
        );
    });
    drop(guards);
    let recs = cap.0.lock().unwrap();
    assert_eq!(
        recs[0].as_slice(),
        &[
            ("big", u64::MAX.to_string()),
            ("ratio", "1.5".to_string()),
            ("neg", "-3".to_string()),
            ("count", "0".to_string()),
        ]
    );
}

#[test]
fn log_outputs_describe_themselves() {
    assert_eq!(format!("{:?}", LogOutput::Stdout), "Stdout");
    let file = format!("{:?}", LogOutput::file("logs/app.log"));
    assert!(file.contains("logs/app.log"), "{file}");
}

#[test]
#[serial_test::serial]
fn a_sink_gets_the_place_that_asked_for_a_line_of_runique() {
    use std::sync::Mutex;

    #[derive(Clone, Default)]
    struct Capture(Arc<Mutex<Vec<(String, String, bool)>>>);
    impl LogSink for Capture {
        fn log(&self, record: &LogRecord<'_>) {
            self.0.lock().unwrap().push((
                record.target.to_string(),
                record.file.unwrap_or_default().to_string(),
                record.line.is_some() && record.fields.iter().all(|(name, _)| *name != "at"),
            ));
        }
    }

    reset_log_for_test();
    let seen = Capture::default();
    let (layers, _guards) =
        RuniqueLog::build_layers(FmtSpan::CLOSE, vec![LogOutput::sink(seen.clone())]);
    let subscriber = tracing_subscriber::registry().with(layers);
    tracing::subscriber::with_default(subscriber, || {
        crate::log::errors::not_found();
    });

    let lines = seen.0.lock().unwrap();
    let (target, file, placed) = &lines[0];
    assert_eq!(target, "runique::log::errors");
    assert!(file.ends_with(file!()), "{file}");
    assert!(placed);
}

/// For each channel: the level `RUNIQUE_ENV=dev` gives, the one `DEBUG=true`
/// gives, and the one its category's `dev()` gives.
macro_rules! channel_levels {
    ($($category:ident: $config:ident { $($channel:ident: $env:expr, $debug:expr, $dev:expr;)+ })+) => {
        let env = RuniqueLog::new().with_env_levels(true, false);
        let debug = RuniqueLog::new().with_env_levels(false, true);
        let mut channels = 0;
        $(
            let (from_env, from_debug) = (env.$category.unwrap(), debug.$category.unwrap());
            let dev = $config::new().dev();
            $(
                let name = concat!(stringify!($category), ".", stringify!($channel));
                assert_eq!(from_env.$channel, $env, "{name} with RUNIQUE_ENV=dev");
                assert_eq!(from_debug.$channel, $debug, "{name} with DEBUG=true");
                assert_eq!(dev.$channel, $dev, "{name} with dev()");
                assert_eq!($config::new().$channel, None, "{name} unset");
                assert_eq!($config::new().$channel(Level::WARN).$channel, Some(Level::WARN), "{name}");
                channels += 1;
            )+
        )+
        assert_eq!(channels, 47);
    };
}

#[test]
fn each_channel_has_its_own_levels() {
    let (info, debug) = (Some(Level::INFO), Some(Level::DEBUG));
    channel_levels! {
        forms: FormTracing {
            field: None, debug, debug;
            set_value: None, debug, debug;
            validate: None, debug, debug;
            render: None, debug, debug;
            finalize: None, debug, debug;
        }
        middleware: MiddlewareTracing {
            csrf: info, info, debug;
            csp: info, info, debug;
            cors: info, info, debug;
            rate_limit: info, info, debug;
            host_validation: info, info, debug;
            open_redirect: info, info, debug;
            anti_bot: info, info, debug;
            https: info, info, debug;
        }
        session: SessionTracing {
            store: info, info, debug;
            cleanup: info, info, debug;
            exclusive_login: info, info, debug;
            library: None, debug, debug;
        }
        auth: AuthTracing {
            login: info, info, debug;
            reset: info, info, debug;
            password_init: info, info, debug;
        }
        admin: AdminTracing {
            auth: None, debug, debug;
            crud: info, info, debug;
            list: None, debug, debug;
            bulk: info, info, debug;
        }
        db: DbTracing {
            connect: info, info, debug;
            query: info, info, debug;
            slow: info, info, debug;
        }
        mailer: MailerTracing {
            send: info, info, debug;
        }
        migration: MigrationTracing {
            plan: info, info, debug;
            apply: info, info, debug;
            rollback: info, info, debug;
        }
        templates: TemplatesTracing {
            load: info, info, debug;
            render: None, debug, debug;
        }
        errors: ErrorsTracing {
            http: info, info, debug;
            render: info, info, debug;
            request: None, debug, debug;
        }
        builder: BuilderTracing {
            templates: info, info, debug;
            registry: info, info, debug;
            middleware: info, info, debug;
            statics: info, info, debug;
            routes: info, info, debug;
        }
        subprocess: SubprocessTracing {
            spawn: info, info, debug;
            exit: None, None, None;
            restart: None, None, None;
            upstream: None, None, None;
            refused: None, None, None;
            headers: None, debug, debug;
        }
    }
}
