use super::literal;

#[test]
fn a_key_that_could_leave_its_string_is_refused() {
    assert_eq!(literal("blog_posts"), Ok("blog_posts"));
    for key in ["", "a\"b", "a\\b", "{{ x }}", "{% x %}", "a#b", "a\nb"] {
        assert!(literal(key).is_err(), "{key:?}");
    }
}
