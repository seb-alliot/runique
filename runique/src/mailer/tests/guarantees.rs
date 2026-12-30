use super::*;

// `from_env` reads the process environment: one test at a time.
static ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn set(vars: &[(&str, Option<&str>)]) {
    for (k, v) in vars {
        match v {
            Some(v) => unsafe { std::env::set_var(k, v) },
            None => unsafe { std::env::remove_var(k) },
        }
    }
}

const SMTP_VARS: [&str; 7] = [
    "EMAIL_BACKEND",
    "SMTP_HOST",
    "SMTP_USER",
    "SMTP_PASS",
    "SMTP_FROM",
    "SMTP_PORT",
    "SMTP_STARTTLS",
];

fn clear() {
    set(&SMTP_VARS.map(|k| (k, None)));
}

fn smtp_config() -> MailerConfig {
    MailerConfig {
        from: "noreply@example.com".into(),
        backend: MailerBackend::Smtp(SmtpConfig {
            host: "smtp.example".into(),
            port: 587,
            username: "user".into(),
            password: "hunter2-secret".into(),
            starttls: true,
        }),
    }
}

/// The SMTP server the environment names.
fn smtp_from_env() -> (String, SmtpConfig) {
    let config = MailerConfig::from_env().expect("a complete smtp configuration");
    match config.backend {
        MailerBackend::Smtp(smtp) => (config.from, smtp),
        MailerBackend::Console => panic!("smtp was asked for"),
    }
}

#[test]
fn debug_never_prints_the_smtp_password() {
    let shown = format!("{:?}", smtp_config());
    assert!(
        shown.contains("smtp.example") && shown.contains("***"),
        "{shown}"
    );
    assert!(!shown.contains("hunter2-secret"), "{shown}");
}

#[tokio::test]
async fn from_env_reads_each_backend() {
    let _g = ENV_LOCK.lock().await;
    clear();
    set(&[("EMAIL_BACKEND", Some("console"))]);
    let console = MailerConfig::from_env().expect("console needs no credentials");
    assert!(matches!(console.backend, MailerBackend::Console));
    assert_eq!(console.from, "noreply@localhost");

    set(&[
        ("EMAIL_BACKEND", Some("smtp")),
        ("SMTP_HOST", Some("smtp.example")),
    ]);
    assert!(
        MailerConfig::from_env().is_none(),
        "smtp without credentials"
    );
    set(&[
        ("SMTP_USER", Some("user@example.com")),
        ("SMTP_PASS", Some("pw")),
    ]);
    let (from, smtp) = smtp_from_env();
    assert_eq!(from, "user@example.com", "From defaults to the SMTP user");
    assert_eq!(smtp.port, 587);
    assert!(smtp.starttls);

    // A backend nobody knows is smtp.
    set(&[
        ("EMAIL_BACKEND", Some("pigeon")),
        ("SMTP_PORT", Some("465")),
        ("SMTP_STARTTLS", Some("false")),
    ]);
    let (_, smtps) = smtp_from_env();
    assert_eq!(smtps.port, 465);
    assert!(!smtps.starttls);
    clear();
}

#[test]
fn builders_set_what_they_name() {
    let mut tera = tera::Tera::default();
    tera.add_raw_template("mail.html", "Bonjour {{ name }}")
        .unwrap();
    let mut ctx = tera::Context::new();
    ctx.insert("name", "Ada");
    let email = Email::new()
        .to("ada@example.com")
        .subject("Sujet")
        .reply_to("support@example.com")
        .template(&tera, "mail.html", ctx)
        .unwrap();
    assert_eq!(email.to, "ada@example.com");
    assert_eq!(email.subject, "Sujet");
    assert_eq!(email.reply_to.as_deref(), Some("support@example.com"));
    assert_eq!(email.html.as_deref(), Some("Bonjour Ada"));
    assert!(
        Email::new()
            .template(&tera, "missing.html", tera::Context::new())
            .is_err()
    );
}

#[test]
fn a_line_break_in_the_subject_is_refused() {
    for subject in ["Hi\r\nBcc: victim@example.com", "Hi\nX: y", "Hi\rX: y"] {
        assert!(
            Email::new().subject(subject).check_subject().is_err(),
            "{subject:?}"
        );
    }
    assert!(
        Email::new()
            .subject("Réinitialisation — 3 étapes")
            .check_subject()
            .is_ok()
    );
}

#[tokio::test]
async fn smtp_refuses_invalid_addresses_before_connecting() {
    let MailerBackend::Smtp(smtp) = smtp_config().backend else {
        unreachable!("smtp_config is an smtp configuration");
    };
    let refused = async |from: &str, email: Email| email.send_smtp(from, &smtp).await.unwrap_err();
    let from = "noreply@example.com";
    let ok = || Email::new().to("ada@example.com").subject("s").text("b");
    assert!(
        refused(from, ok().to("not an address"))
            .await
            .contains("recipient")
    );
    assert!(
        refused(from, ok().reply_to("nope"))
            .await
            .contains("Reply-To")
    );
    assert!(refused("nope", ok()).await.contains("sender"));
    let empty = Email::new().to("ada@example.com").subject("s");
    assert!(refused(from, empty).await.contains("content"));
}

#[tokio::test]
async fn sending_needs_a_configured_mailer() {
    let _g = ENV_LOCK.lock().await;
    // The global config is set at most once per process: only this test sets it.
    if !mailer_configured() {
        assert!(dispatch_email("ada@example.com", "s", "b").await.is_err());
        clear();
        set(&[("EMAIL_BACKEND", Some("console"))]);
        mailer_init_from_env();
        clear();
    }
    assert!(mailer_configured());
    assert!(dispatch_email("ada@example.com", "s", "b").await.is_ok());
}
