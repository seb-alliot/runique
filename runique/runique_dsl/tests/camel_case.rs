use runique_dsl::camel_case;

#[test]
fn camel_case_joins_the_words_after_the_first() {
    for (name, expected) in [
        ("id", "id"),
        ("access_type", "accessType"),
        ("last_read_at", "lastReadAt"),
        ("day_7", "day7"),
        ("accessType", "accessType"),
        ("", ""),
    ] {
        assert_eq!(camel_case(name), expected, "{name}");
    }
}
