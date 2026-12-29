//! Mailer tracing: email dispatch events.
use runique_i18n::keys;
use tracing::Level;

use crate::log::messages::messages;

const TARGET: &str = "runique::log::mailer";

/// Mailer tracing.
#[derive(Debug, Clone, Default)]
pub struct MailerTracing {
    /// `Email::send()`: backend used, recipient, subject, result (ok/err).
    pub send: Option<Level>,
}

impl MailerTracing {
    /// Creates a config with the mailer channel disabled.
    pub fn new() -> Self {
        Self::default()
    }
    /// Sets the level for `Email::send()` events (backend used, recipient, subject, result).
    #[must_use]
    pub fn send(mut self, level: Level) -> Self {
        self.send = Some(level);
        self
    }
    /// Enables the mailer channel at `Level::DEBUG`.
    pub fn dev(self) -> Self {
        self.send(Level::DEBUG)
    }
}

messages! {
    fn mailer_init_called_again() [mailer.send] => keys::framework::mailer::log::INIT_TWICE;
    fn mailer_not_configured(%to, %subject) [mailer.send] => keys::framework::mailer::log::SEND_MAILER_NOT_CONFIGURED;
    fn sending(%to, %subject, backend) [mailer.send] => keys::framework::mailer::log::SEND;
    fn not_sent(%error, backend) [mailer.send] => keys::framework::mailer::log::SEND_ERROR;
}
