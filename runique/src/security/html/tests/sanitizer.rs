use super::*;

#[test]
fn strict_blocks_all_xss() {
    let payloads = [
        "<script>alert(1)</script>",
        "<img src=x onerror=alert(1)>",
        "javascript:alert(1)",
        "data:text/html;base64,PHNjcmlwdD5hbGVydCgxKTwvc2NyaXB0Pg==",
        "<svg/onload=alert(1)>",
        "<a href=\"javascript:alert(1)\">x</a>",
        "<iframe src=javascript:alert(1)>",
        "<object data=javascript:alert(1)>",
        "<embed src=javascript:alert(1)>",
        "<form action=javascript:alert(1)><button>click</button></form>",
        "<input onfocus=alert(1) autofocus>",
        "<marquee onstart=alert(1)>",
        "<details ontoggle=alert(1)>",
        "<math href=\"javascript:alert(1)\">CLICKME</math>",
        "<mml:math href=\"javascript:alert(1)\">CLICKME</mml:math>",
    ];

    for p in payloads {
        let out = sanitize_strict(p);
        assert!(!out.contains("<"), "Failed on: {}", p); // Must be completely escaped
    }
}

#[test]
fn rich_allows_basic_html() {
    let html = "<p><strong>Hello</strong> <a href=\"https://example.com\">link</a></p>";
    let out = sanitize_rich(html);

    assert!(out.contains("<p>"));
    assert!(out.contains("<strong>"));
    assert!(out.contains("href=\"https://example.com\""));
    assert!(out.contains("rel=\"noopener noreferrer\"") || !out.contains("target="));
}

#[test]
fn rich_blocks_script_and_events() {
    let html = "<p onclick=alert(1)>Test</p><script>alert(1)</script>";
    let out = sanitize_rich(html);

    assert!(!out.contains("script"));
    assert!(!out.contains("onclick"));
    assert!(out.contains("Test")); // Text is preserved
}

#[test]
fn rich_blocks_svg_mathml() {
    let html = r#"<svg onload=alert(1)><circle r=10></circle></svg><math href="javascript:alert(1)">x</math>"#;
    let out = sanitize_rich(html);

    assert!(!out.contains("<svg"));
    assert!(!out.contains("<math"));
    assert!(!out.contains("onload"));
    assert!(!out.contains("javascript"));
}

#[test]
fn rich_adds_rel_to_links() {
    let html = r#"<a href="https://example.com" target="_blank">link</a>"#;
    let out = sanitize_rich(html);

    assert!(out.contains("rel=\"noopener noreferrer\""));
}

#[test]
fn rich_blocks_mailto_if_not_allowed() {
    // If you haven't put "mailto" in url_schemes
    let html = r#"<a href="mailto:test@example.com">email</a>"#;
    let out = sanitize_rich(html);

    // The href must be removed or cleaned
    assert!(!out.contains("mailto:"));
}

#[test]
fn strict_preserves_legitimate_punctuation() {
    // Non-lossy: a lone `>` or `&` in prose must survive (the `=>` / `R&D` case),
    // while tags are still stripped. This is what makes input mutation safe to drop.
    assert_eq!(
        sanitize_strict("one bug => fix soon"),
        "one bug => fix soon"
    );
    assert_eq!(sanitize_strict("R&D budget"), "R&D budget");
    assert_eq!(sanitize_strict("a => b => c"), "a => b => c");
}

#[test]
fn strict_still_removes_script_around_punctuation() {
    // The reason input stripping was thought necessary — covered by strict alone.
    let out = sanitize_strict("hi => <script>alert(1)</script> bye");
    assert!(!out.contains('<'), "script must be gone: {out}");
    assert!(out.contains("=>"), "legitimate `=>` must survive: {out}");
}

#[test]
fn strict_handles_unicode_obfuscation() {
    let html = "<scr\u{0000}ipt>alert(1)</script>"; // Null byte injection
    let out = sanitize_strict(html);
    assert!(!out.contains("<")); // Eveything must be escaped, regardless of the word
}

#[test]
fn sanitize_routing_works() {
    assert_eq!(sanitize("content", "<p>Test</p>"), "<p>Test</p>");
    assert_eq!(sanitize("username", "<p>Test</p>"), "Test");
}
