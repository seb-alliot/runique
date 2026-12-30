//! How an event is written on the console.
use std::fmt;

use tracing::{Event, Level, Metadata, Subscriber};
use tracing_subscriber::{
    fmt::{
        FmtContext, FormatEvent, FormatFields,
        format::{Format, Full, Writer},
        time::{ChronoLocal, FormatTime},
    },
    registry::LookupSpan,
};

const DIMMED: &str = "\u{1b}[2m";
const CYAN: &str = "\u{1b}[36m";
const RESET: &str = "\u{1b}[0m";

/// An event in the layout of `tracing-subscriber`. A query shows `SQL` where
/// the others show their level.
pub(in crate::log) struct ConsoleEvent {
    any: Format<Full, ChronoLocal>,
    /// What follows the label of a query.
    query: Format<Full, ()>,
    timer: ChronoLocal,
}

impl ConsoleEvent {
    pub(in crate::log) fn new() -> Self {
        // Read by a person: local time, to the second. The files keep the
        // offset and the fractions.
        let timer = ChronoLocal::new("%Y-%m-%d %H:%M:%S".to_owned());
        Self {
            any: Format::default().with_timer(timer.clone()),
            query: Format::default().without_time().with_level(false),
            timer,
        }
    }

    /// The time, then `SQL` on the width of a level.
    fn write_query_label(&self, writer: &mut Writer<'_>) -> fmt::Result {
        let (dimmed, cyan, reset) = if writer.has_ansi_escapes() {
            (DIMMED, CYAN, RESET)
        } else {
            ("", "", "")
        };
        write!(writer, "{dimmed}")?;
        self.timer.format_time(writer)?;
        write!(writer, "{reset} {cyan}  SQL{reset} ")
    }
}

impl<S, N> FormatEvent<S, N> for ConsoleEvent
where
    S: Subscriber + for<'lookup> LookupSpan<'lookup>,
    N: for<'writer> FormatFields<'writer> + 'static,
{
    fn format_event(
        &self,
        ctx: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        if !is_plain_query(event.metadata()) {
            return self.any.format_event(ctx, writer, event);
        }
        self.write_query_label(&mut writer)?;
        self.query.format_event(ctx, writer, event)
    }
}

/// A query of `DB_LOGGING`. `sqlx` warns about a slow one under the same
/// target: that one keeps its level.
fn is_plain_query(event: &Metadata<'_>) -> bool {
    event.target() == "sqlx::query" && *event.level() > Level::WARN
}

#[cfg(test)]
#[path = "tests/console_format.rs"]
mod tests;
