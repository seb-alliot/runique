use super::html_escape;

#[test]
fn test_html_escape_ampersand() {
    assert_eq!(html_escape("a & b"), "a &amp; b");
}

#[test]
fn test_html_escape_lt_gt() {
    assert_eq!(html_escape("<script>"), "&lt;script&gt;");
}

#[test]
fn test_html_escape_double_quote() {
    assert_eq!(html_escape(r#"say "hi""#), "say &quot;hi&quot;");
}

#[test]
fn test_html_escape_single_quote() {
    assert_eq!(html_escape("it's"), "it&#x27;s");
}

#[test]
fn test_html_escape_empty() {
    assert_eq!(html_escape(""), "");
}

#[test]
fn test_html_escape_mixed() {
    assert_eq!(
        html_escape("<b>\"Hello\" & 'World'</b>"),
        "&lt;b&gt;&quot;Hello&quot; &amp; &#x27;World&#x27;&lt;/b&gt;"
    );
}
