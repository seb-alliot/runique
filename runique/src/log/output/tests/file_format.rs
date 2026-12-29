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
