use tera::ErrorKind;

/// The template a Tera error was raised in, read from its report: with
/// `{% extends %}` or `{% include %}` it is not the page asked for. `None` for
/// a kind without a report (`Msg`, a template not found).
#[must_use]
pub(crate) fn tera_error_template(error: &tera::Error) -> Option<&str> {
    match error.kind() {
        ErrorKind::RenderingError(report) | ErrorKind::SyntaxError(report)
            if !report.filename().is_empty() =>
        {
            Some(report.filename())
        }
        _ => None,
    }
}
