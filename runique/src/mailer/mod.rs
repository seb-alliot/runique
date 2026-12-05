//! E-mail client (`lettre`) — SMTP + console backends, async sending, Tera template support.
use std::{env::var, sync::OnceLock};

use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor, message::header::ContentType,
    transport::smtp::authentication::Credentials,
};
use tera::{Context, Tera};

use crate::{
    config::env::env_keyword,
    translation::{t, tf},
};

// ─── Backend ─────────────────────────────────────────────────────────────────

/// Which transport `Email::send()` uses to deliver a message.
#[derive(Debug, Clone, Default)]
pub enum MailerBackend {
    /// Sends over SMTP, using the credentials/host in [`MailerConfig`]. Default.
    #[default]
    Smtp,
    /// Prints the email to stdout instead of sending it — for local dev.
    Console,
}

// ─── Config ──────────────────────────────────────────────────────────────────

/// Global mailer configuration, set once via [`mailer_init`] or
/// [`mailer_init_from_env`] and read by every [`Email::send`] call.
pub static MAILER_CONFIG: OnceLock<MailerConfig> = OnceLock::new();

/// SMTP/console mailer configuration. Build it with [`MailerConfig::from_env`]
/// or construct it directly, then register it with [`mailer_init`].
#[derive(Clone)]
pub struct MailerConfig {
    /// Transport used to deliver emails.
    pub backend: MailerBackend,
    /// SMTP server host (unused for the `Console` backend).
    pub host: String,
    /// SMTP server port (unused for the `Console` backend).
    pub port: u16,
    /// SMTP authentication username (unused for the `Console` backend).
    pub username: String,
    /// SMTP authentication password (unused for the `Console` backend). Never
    /// printed — `Debug` redacts it as `***` to avoid leaking it via logs.
    pub password: String,
    /// `From:` address used on every sent email.
    pub from: String,
    /// Whether to upgrade the SMTP connection with STARTTLS.
    pub starttls: bool,
}

// Manual Debug: never print the SMTP password in plain text (it would leak through logs).
impl std::fmt::Debug for MailerConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MailerConfig")
            .field("backend", &self.backend)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("username", &self.username)
            .field("password", &"***")
            .field("from", &self.from)
            .field("starttls", &self.starttls)
            .finish()
    }
}

impl MailerConfig {
    /// Builds a config from environment variables: `EMAIL_BACKEND` (`"console"`
    /// or `"smtp"`, defaults to `"smtp"`), `SMTP_FROM`, and for the SMTP backend
    /// `SMTP_HOST`/`SMTP_USER`/`SMTP_PASS` (required — returns `None` if any is
    /// missing), plus optional `SMTP_PORT` (default `587`) and `SMTP_STARTTLS`
    /// (default `true`).
    pub fn from_env() -> Option<Self> {
        let backend = match env_keyword("EMAIL_BACKEND").as_deref().unwrap_or("smtp") {
            "console" => MailerBackend::Console,
            _ => MailerBackend::Smtp,
        };

        match backend {
            MailerBackend::Console => Some(Self {
                backend: MailerBackend::Console,
                host: String::new(),
                port: 0,
                username: String::new(),
                password: String::new(),
                from: var("SMTP_FROM").unwrap_or_else(|_| "noreply@localhost".to_string()),
                starttls: false,
            }),
            MailerBackend::Smtp => {
                let host = var("SMTP_HOST").ok()?;
                let username = var("SMTP_USER").ok()?;
                let password = var("SMTP_PASS").ok()?;
                let from = var("SMTP_FROM").unwrap_or_else(|_| username.clone());
                let port = var("SMTP_PORT")
                    .ok()
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(587);
                let starttls = var("SMTP_STARTTLS").map(|v| v == "true").unwrap_or(true);
                Some(Self {
                    backend: MailerBackend::Smtp,
                    host,
                    port,
                    username,
                    password,
                    from,
                    starttls,
                })
            }
        }
    }
}

/// Registers the mailer configuration globally. A no-op if it was already set
/// (e.g. called twice) — the first configuration wins.
pub fn mailer_init(config: MailerConfig) {
    if MAILER_CONFIG.set(config).is_err()
        && let Some(level) = crate::log::log_level!(mailer.send)
    {
        crate::runique_log!(
            level,
            "{}",
            t(runique_i18n::keys::framework::mailer::log::INIT_TWICE)
        );
    }
}

/// Builds a [`MailerConfig`] from environment variables (see
/// [`MailerConfig::from_env`]) and registers it via [`mailer_init`]. Leaves the
/// mailer unconfigured if the required SMTP variables are missing.
pub fn mailer_init_from_env() {
    if let Some(config) = MailerConfig::from_env() {
        mailer_init(config);
    }
}

/// The mailer's configuration: the one set by code ([`mailer_init`]),
/// otherwise the `.env`'s, read when first needed and kept once it is
/// complete. `None` while the `.env` gives none or an incomplete one: nothing
/// is kept then, so a corrected environment is seen at the next call.
fn config() -> Option<&'static MailerConfig> {
    if let Some(config) = MAILER_CONFIG.get() {
        return Some(config);
    }
    let from_env = MailerConfig::from_env()?;
    Some(MAILER_CONFIG.get_or_init(|| from_env))
}

/// Whether an email can be sent: the mailer's configuration is complete, in
/// the `.env` (`EMAIL_BACKEND`, `SMTP_*`) or set by [`mailer_init`]. Nothing
/// to declare in the application's builder.
pub fn mailer_configured() -> bool {
    config().is_some()
}

// ─── Email builder ────────────────────────────────────────────────────────────

/// Builder for a single outgoing email — chain the setters, then call
/// [`Email::send`]. Requires either [`Email::html`], [`Email::text`], or
/// [`Email::template`] to be called, and the global mailer to be configured
/// (see [`mailer_init`]/[`mailer_init_from_env`]).
pub struct Email {
    to: String,
    subject: String,
    html: Option<String>,
    text: Option<String>,
    reply_to: Option<String>,
}

impl Email {
    /// Starts a new, empty email builder.
    pub fn new() -> Self {
        Self {
            to: String::new(),
            subject: String::new(),
            html: None,
            text: None,
            reply_to: None,
        }
    }

    /// Sets the recipient address.
    pub fn to(mut self, address: impl Into<String>) -> Self {
        self.to = address.into();
        self
    }

    /// Sets the email subject.
    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = subject.into();
        self
    }

    /// Sets a raw HTML body directly. For a Tera-rendered body, use
    /// [`Email::template`] instead.
    pub fn html(mut self, body: impl Into<String>) -> Self {
        self.html = Some(body.into());
        self
    }

    /// Sets a plain-text body. Ignored if [`Email::html`]/[`Email::template`]
    /// was also called — `send()` prefers HTML when both are set.
    pub fn text(mut self, body: impl Into<String>) -> Self {
        self.text = Some(body.into());
        self
    }

    /// Sets the `Reply-To` address.
    pub fn reply_to(mut self, address: impl Into<String>) -> Self {
        self.reply_to = Some(address.into());
        self
    }

    /// Renders a Tera template with a `tera::Context` and sets it as the HTML body.
    ///
    /// Build the context with the `context!` macro:
    /// ```rust,no_run
    /// # use runique::prelude::Email;
    /// # use runique::context;
    /// # use runique::macros::helper::ContextBuilder;
    /// # async fn example(tera: &tera::Tera, user_email: &str, username: &str, confirm_url: &str) -> Result<(), String> {
    /// let ctx = context! { "username" => username, "url" => confirm_url };
    /// Email::new().to(user_email).subject("Bienvenue").template(tera, "emails/welcome.html", ctx.into())?.send().await?;
    /// # Ok(()) }
    /// ```
    pub fn template(
        mut self,
        tera: &Tera,
        template_name: &str,
        ctx: Context,
    ) -> Result<Self, String> {
        let rendered = tera.render(template_name, &ctx).map_err(|e| {
            tf(
                runique_i18n::keys::framework::mailer::error::TEMPLATE,
                &[template_name.to_string(), e.to_string()],
            )
        })?;
        self.html = Some(rendered);
        Ok(self)
    }

    /// A line break in a header would let a caller-supplied subject add
    /// headers of its own (CRLF injection): refused, never stripped.
    fn check_subject(&self) -> Result<(), String> {
        if self.subject.contains(['\r', '\n']) {
            return Err(
                t(runique_i18n::keys::framework::mailer::error::SUBJECT_LINE_BREAK).into_owned(),
            );
        }
        Ok(())
    }

    /// Sends the email through the globally configured backend. Fails if the
    /// mailer isn't configured, if neither an HTML nor a text body was set, or
    /// if the addresses/transport are invalid.
    pub async fn send(self) -> Result<(), String> {
        let config = config().ok_or_else(|| {
            if let Some(level) = crate::log::log_level!(mailer.send)
            {
                crate::runique_log!(level, to = %self.to, subject = %self.subject, "{}", crate::translation::t(runique_i18n::keys::framework::mailer::log::SEND_MAILER_NOT_CONFIGURED));
            }
            t(runique_i18n::keys::framework::mailer::error::NOT_CONFIGURED).into_owned()
        })?;

        if self.html.is_none() && self.text.is_none() {
            return Err(t(runique_i18n::keys::framework::mailer::error::NO_CONTENT).into_owned());
        }
        self.check_subject()?;

        let backend = match config.backend {
            MailerBackend::Console => "console",
            MailerBackend::Smtp => "smtp",
        };
        if let Some(level) = crate::log::log_level!(mailer.send) {
            crate::runique_log!(level, to = %self.to, subject = %self.subject, backend, "{}", crate::translation::t(runique_i18n::keys::framework::mailer::log::SEND));
        }
        let result = match config.backend {
            MailerBackend::Console => self.send_console(config),
            MailerBackend::Smtp => self.send_smtp(config).await,
        };
        if let Err(ref e) = result
            && let Some(level) = crate::log::log_level!(mailer.send)
        {
            crate::runique_log!(level, error = %e, backend, "{}", crate::translation::t(runique_i18n::keys::framework::mailer::log::SEND_ERROR));
        }
        result
    }

    fn send_console(self, config: &MailerConfig) -> Result<(), String> {
        self.send_console_to(config, &mut std::io::stdout())
    }

    /// Writes the mail the console backend shows into `out`.
    fn send_console_to(
        self,
        config: &MailerConfig,
        out: &mut impl std::io::Write,
    ) -> Result<(), String> {
        let body = self
            .html
            .as_deref()
            .or(self.text.as_deref())
            .map(str::to_string)
            .unwrap_or_else(|| {
                t(runique_i18n::keys::framework::mailer::label::NO_CONTENT).into_owned()
            });

        writeln!(
            out,
            "\n{}\n{}\n{}\n{}{}\n\n{}\n{}",
            "─".repeat(60),
            crate::translation::tf(
                runique_i18n::keys::framework::mailer::label::PREVIEW_FROM,
                &[&config.from]
            ),
            crate::translation::tf(
                runique_i18n::keys::framework::mailer::label::PREVIEW_TO,
                &[&self.to]
            ),
            crate::translation::tf(
                runique_i18n::keys::framework::mailer::label::PREVIEW_SUBJECT,
                &[&self.subject]
            ),
            self.reply_to
                .as_deref()
                .map(|r| format!(
                    "\n{}",
                    crate::translation::tf(
                        runique_i18n::keys::framework::mailer::label::PREVIEW_REPLY_TO,
                        &[r]
                    )
                ))
                .unwrap_or_default(),
            body,
            "─".repeat(60),
        )
        .map_err(|e| e.to_string())
    }

    async fn send_smtp(self, config: &MailerConfig) -> Result<(), String> {
        let from = config
            .from
            .parse::<lettre::message::Mailbox>()
            .map_err(|e| {
                tf(
                    runique_i18n::keys::framework::mailer::error::INVALID_SENDER,
                    &[e],
                )
            })?;

        let to = self.to.parse::<lettre::message::Mailbox>().map_err(|e| {
            tf(
                runique_i18n::keys::framework::mailer::error::INVALID_RECIPIENT,
                &[e],
            )
        })?;

        let mut builder = Message::builder().from(from).to(to).subject(self.subject);

        if let Some(reply_to) = &self.reply_to {
            let rt = reply_to.parse::<lettre::message::Mailbox>().map_err(|e| {
                tf(
                    runique_i18n::keys::framework::mailer::error::INVALID_REPLY_TO,
                    &[e],
                )
            })?;
            builder = builder.reply_to(rt);
        }

        let message = if let Some(html) = self.html {
            builder
                .header(ContentType::TEXT_HTML)
                .body(html)
                .map_err(|e| {
                    tf(
                        runique_i18n::keys::framework::mailer::error::BUILD_FAILED,
                        &[e],
                    )
                })?
        } else if let Some(text) = self.text {
            builder
                .header(ContentType::TEXT_PLAIN)
                .body(text)
                .map_err(|e| {
                    tf(
                        runique_i18n::keys::framework::mailer::error::BUILD_FAILED,
                        &[e],
                    )
                })?
        } else {
            return Err(t(runique_i18n::keys::framework::mailer::error::NO_CONTENT).into_owned());
        };

        let creds = Credentials::new(config.username.clone(), config.password.clone());

        let transport = if config.starttls {
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.host)
                .map_err(|e| {
                    tf(
                        runique_i18n::keys::framework::mailer::error::SMTP_CONNECTION,
                        &[e],
                    )
                })?
                .port(config.port)
                .credentials(creds)
                .build()
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::relay(&config.host)
                .map_err(|e| {
                    tf(
                        runique_i18n::keys::framework::mailer::error::SMTP_CONNECTION,
                        &[e],
                    )
                })?
                .port(config.port)
                .credentials(creds)
                .build()
        };

        transport.send(message).await.map_err(|e| {
            tf(
                runique_i18n::keys::framework::mailer::error::SEND_FAILED,
                &[e],
            )
        })?;

        Ok(())
    }
}

impl Default for Email {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Shorthand ────────────────────────────────────────────────────────────────

/// Sends a plain-text email in one call.
/// For HTML, templates, or reply-to, use `Email::new()` instead.
pub async fn dispatch_email(to: &str, subject: &str, body: &str) -> Result<(), String> {
    Email::new().to(to).subject(subject).text(body).send().await
}

/// Written from cargo-mutants survivors (2026-10-02).
#[cfg(test)]
mod guarantees {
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
            backend: MailerBackend::Smtp,
            host: "smtp.example".into(),
            port: 587,
            username: "user".into(),
            password: "hunter2-secret".into(),
            from: "noreply@example.com".into(),
            starttls: true,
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
        let smtp = MailerConfig::from_env().expect("smtp");
        assert!(matches!(smtp.backend, MailerBackend::Smtp));
        assert_eq!(
            smtp.from, "user@example.com",
            "From defaults to the SMTP user"
        );
        assert_eq!(smtp.port, 587);
        assert!(smtp.starttls);

        set(&[("SMTP_PORT", Some("465")), ("SMTP_STARTTLS", Some("false"))]);
        let smtps = MailerConfig::from_env().unwrap();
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
        let ok = || Email::new().to("ada@example.com").subject("s").text("b");
        let err = |e: Email| async move { e.send_smtp(&smtp_config()).await.unwrap_err() };
        assert!(err(ok().to("not an address")).await.contains("recipient"));
        assert!(err(ok().reply_to("nope")).await.contains("Reply-To"));
        let mut bad_from = smtp_config();
        bad_from.from = "nope".into();
        assert!(
            ok().send_smtp(&bad_from)
                .await
                .unwrap_err()
                .contains("sender")
        );
        let empty = Email::new().to("ada@example.com").subject("s");
        assert!(
            empty
                .send_smtp(&smtp_config())
                .await
                .unwrap_err()
                .contains("content")
        );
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
}

/// What the console backend shows, read back from the writer it is given.
#[cfg(test)]
mod console_tests {
    use super::*;

    fn console() -> MailerConfig {
        MailerConfig {
            backend: MailerBackend::Console,
            host: String::new(),
            port: 0,
            username: String::new(),
            password: "never-shown".into(),
            from: "shop@example.com".into(),
            starttls: false,
        }
    }

    fn shown(email: Email) -> String {
        let mut out = Vec::new();
        email.send_console_to(&console(), &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn the_mail_shows_its_sender_recipient_subject_and_html_body() {
        let out = shown(
            Email::new()
                .to("ada@example.com")
                .subject("Welcome")
                .html("<p>hello</p>")
                .text("plain hello"),
        );
        assert!(out.contains("shop@example.com"), "{out}");
        assert!(out.contains("ada@example.com"), "{out}");
        assert!(out.contains("Welcome"), "{out}");
        assert!(out.contains("<p>hello</p>"), "the html wins: {out}");
        assert!(!out.contains("plain hello"), "{out}");
        assert!(!out.contains("never-shown"), "{out}");
    }

    #[test]
    fn the_text_body_is_shown_without_html() {
        let out = shown(
            Email::new()
                .to("ada@example.com")
                .subject("s")
                .text("plain hello"),
        );
        assert!(out.contains("plain hello"), "{out}");
        assert!(!out.contains(&*t(
            runique_i18n::keys::framework::mailer::label::NO_CONTENT
        )));
    }

    #[test]
    fn a_mail_without_body_says_so() {
        let out = shown(Email::new().to("ada@example.com").subject("s"));
        assert!(
            out.contains(&*t(
                runique_i18n::keys::framework::mailer::label::NO_CONTENT
            )),
            "{out}"
        );
    }

    #[test]
    fn the_reply_to_is_shown_only_when_given() {
        let with = shown(
            Email::new()
                .to("ada@example.com")
                .subject("s")
                .text("b")
                .reply_to("help@example.com"),
        );
        assert!(with.contains("help@example.com"), "{with}");
        let reply_to_label = crate::translation::tf(
            runique_i18n::keys::framework::mailer::label::PREVIEW_REPLY_TO,
            &["help@example.com"],
        );
        assert!(with.contains(&*reply_to_label), "{with}");
        let without = shown(Email::new().to("ada@example.com").subject("s").text("b"));
        assert!(!without.contains("help@example.com"), "{without}");
    }
}
