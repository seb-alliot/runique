//! How a log file is written: its format, and what that format needs.
use std::{
    fmt::{self, Write as _},
    path::Path,
};

use tracing::{Event, Subscriber};
use tracing_subscriber::{
    field::RecordFields,
    fmt::{
        FmtContext, FormatEvent, FormatFields, FormattedFields,
        format::{DefaultFields, Writer},
        time::{ChronoLocal, FormatTime},
    },
    registry::LookupSpan,
};

/// The format of a log file.
///
/// [`LogOutput::file`](super::LogOutput::file) reads it from the extension;
/// [`LogOutput::format`](super::LogOutput::format) sets it whatever the name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LogFormat {
    /// The layout of the console, without its colors. Any extension but the others'.
    #[default]
    Text,
    /// One JSON object per line (`.json`).
    Json,
    /// One list item per event (`.md`, `.markdown`).
    Markdown,
}

impl LogFormat {
    /// The format the extension of `path` asks for.
    pub(super) fn of(path: &Path) -> Self {
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_lowercase);
        match extension.as_deref() {
            Some("json") => Self::Json,
            Some("md" | "markdown") => Self::Markdown,
            _ => Self::Text,
        }
    }
}

/// The fields of a span, for a file. `tracing-subscriber` formats them once and
/// keeps the text under the type that wrote it: with the console's own type, a
/// file would get the text the console colored.
pub(super) struct FileFields(DefaultFields);

impl FileFields {
    pub(super) fn new() -> Self {
        Self(DefaultFields::new())
    }
}

impl<'writer> FormatFields<'writer> for FileFields {
    fn format_fields<R: RecordFields>(&self, writer: Writer<'writer>, fields: R) -> fmt::Result {
        self.0.format_fields(writer, fields)
    }
}

/// An event as a Markdown list item: `- **WARN** time: what the text format says`.
pub(super) struct MarkdownEvent(ChronoLocal);

impl MarkdownEvent {
    pub(super) fn new() -> Self {
        Self(ChronoLocal::rfc_3339())
    }
}

impl<S, N> FormatEvent<S, N> for MarkdownEvent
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
        let mut time = String::new();
        self.0.format_time(&mut Writer::new(&mut time))?;

        let mut said = String::new();
        for span in ctx.event_scope().into_iter().flat_map(|s| s.from_root()) {
            said.push_str(span.name());
            if let Some(fields) = span.extensions().get::<FormattedFields<N>>()
                && !fields.is_empty()
            {
                write!(said, "{{{fields}}}")?;
            }
            said.push_str(": ");
        }
        write!(said, "{}: ", event.metadata().target())?;
        ctx.field_format()
            .format_fields(Writer::new(&mut said), event)?;

        writeln!(
            writer,
            "- **{}** {time}: {}",
            event.metadata().level(),
            code_span(&said)
        )
    }
}

/// `text` as a Markdown code span, on one line. An event carries what a visitor
/// sent (an address, a name): nothing in it may be read as Markdown or HTML, so
/// the fence is longer than any run of backticks inside.
fn code_span(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let longest = line
        .split(|character| character != '`')
        .map(str::len)
        .max()
        .unwrap_or_default();
    let fence = "`".repeat(longest.saturating_add(1));
    if longest == 0 {
        format!("{fence}{line}{fence}")
    } else {
        // The spaces keep the fence apart from a backtick at either end.
        format!("{fence} {line} {fence}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_format_follows_the_extension() {
        for (path, format) in [
            ("logs/app.json", LogFormat::Json),
            ("APP.JSON", LogFormat::Json),
            ("logs/app.md", LogFormat::Markdown),
            ("logs/app.Markdown", LogFormat::Markdown),
            ("app.log", LogFormat::Text),
            ("app.txt", LogFormat::Text),
            ("app", LogFormat::Text),
        ] {
            assert_eq!(LogFormat::of(Path::new(path)), format, "{path}");
        }
    }

    #[test]
    fn a_code_span_cannot_be_closed_by_what_it_holds() {
        assert_eq!(code_span("plain <b>text</b>"), "`plain <b>text</b>`");
        assert_eq!(code_span("a `quoted` word"), "`` a `quoted` word ``");
        assert_eq!(code_span("``two"), "``` ``two ```");
        assert_eq!(code_span("two\n\nlines"), "`two lines`");
    }
}
