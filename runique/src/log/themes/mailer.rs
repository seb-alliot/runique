//! Mailer tracing: email dispatch events.
use runique_i18n::keys;

use super::channels::channels;
use crate::log::messages::messages;

const TARGET: &str = "runique::log::mailer";

channels! {
    /// Mailer tracing.
    MailerTracing {
        /// `Email::send()`: backend used, recipient, subject, result (ok/err).
        send: Useful,
    }
}

messages! {
    fn mailer_init_called_again() [mailer.send] => keys::framework::mailer::log::INIT_TWICE;
    fn mailer_not_configured(%to, %subject) [mailer.send] => keys::framework::mailer::log::SEND_MAILER_NOT_CONFIGURED;
    fn sending(%to, %subject, backend) [mailer.send] => keys::framework::mailer::log::SEND;
    fn not_sent(%error, backend) [mailer.send] => keys::framework::mailer::log::SEND_ERROR;
}
