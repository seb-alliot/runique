use super::shorten_sql;

#[test]
fn select_column_list_is_collapsed() {
    let sql = r#"SELECT "blog"."id", "blog"."title" FROM "blog" WHERE "blog"."id" = $1 LIMIT $2"#;
    assert_eq!(
        shorten_sql(sql),
        r#"SELECT … FROM "blog" WHERE "blog"."id" = $1 LIMIT $2"#
    );
}

#[test]
fn returning_clause_is_dropped() {
    let sql = r#"INSERT INTO "blog" ("title") VALUES ($1) RETURNING "id", "title""#;
    assert_eq!(
        shorten_sql(sql),
        r#"INSERT INTO "blog" ("title") VALUES ($1)"#
    );
}

#[test]
fn other_statements_are_left_alone() {
    let sql = r#"UPDATE "blog" SET "title" = $1 WHERE "blog"."id" = $2"#;
    assert_eq!(shorten_sql(sql), sql);
}

// Written from cargo-mutants survivors (2026-10-08): what the builder
// prints is the translation, with its arguments.
#[test]
fn messages_are_translated_with_their_arguments() {
    use super::{Issue, TestFailure, msg, msgf};
    let key = runique_i18n::keys::framework::runique_test::error::TRANSACTION_ENDED;
    let lang = crate::translation::Lang::from_env().unwrap_or_default();
    assert_eq!(msg(key), lang.get(key));
    assert_ne!(msg(key), key);
    assert_eq!(Issue::TransactionEnded.to_string(), msg(key));
    assert!(Issue::SwallowedFailures(3).to_string().contains('3'));
    assert!(
        Issue::RollbackFailed("lost".into())
            .to_string()
            .contains("lost")
    );
    let failure = TestFailure {
        name_test: "user::add_email".into(),
        message: String::new(),
    };
    assert!(format!("{failure:?}").contains("user::add_email"));
    assert_eq!(failure.to_string(), format!("{failure:?}"));
    assert!(
        msgf(
            runique_i18n::keys::framework::runique_test::error::SWALLOWED_FAILURES,
            &[7]
        )
        .contains('7')
    );
}

/// What a result prints, without the colors: they depend on who reads.
fn printed(result: &super::FormatResult<String>) -> String {
    result
        .to_string()
        .replace("\x1b[1;36m", "")
        .replace("\x1b[0m", "")
}

fn query(sql: &str, micros: u64, failed: bool, expected: bool) -> super::QueryTrace {
    super::QueryTrace {
        sql: sql.into(),
        elapsed: std::time::Duration::from_micros(micros),
        failed,
        expected,
    }
}

// Written from a cargo-mutants survivor (2026-12-02): nothing read what a
// result prints.
#[test]
fn a_result_prints_its_trace_then_what_went_wrong() {
    use runique_i18n::keys::framework::runique_test::{error, label};

    use super::{FormatResult, Issue, Reason, msg, msgf};

    let result = FormatResult::<String> {
        name_test: "blog::add".into(),
        reason: Reason::Panic("boom".into()),
        trace: vec![
            query(r#"SELECT "blog"."id" FROM "blog""#, 2_000, false, false),
            query(r#"UPDATE "blog" SET "title" = $1"#, 12_000, true, false),
            query(r#"DELETE FROM "blog""#, 500, true, true),
        ],
        issues: vec![Issue::TransactionEnded],
    };
    let failed = msg(error::QUERY_FAILED);
    let lines = [
        String::new(),
        r#"     1.    2.0 ms  SELECT … FROM "blog""#.to_string(),
        format!(r#"     2.   12.0 ms  UPDATE "blog" SET "title" = $1  ✗ {failed}"#),
        format!(
            r#"     3.    0.5 ms  DELETE FROM "blog"  ✗ {failed} ({})"#,
            msg(label::EXPECTED)
        ),
        format!("    ✗ {}", msgf(error::PANICKED, &["boom"])),
        format!("    ✗ {}", Issue::TransactionEnded),
        String::new(),
    ];
    assert_eq!(printed(&result), lines.join("\n"));
}

#[test]
fn a_test_that_passed_without_a_query_prints_an_empty_line() {
    let result = super::FormatResult::<String> {
        name_test: "blog::nothing".into(),
        reason: super::Reason::Win,
        trace: Vec::new(),
        issues: Vec::new(),
    };
    assert_eq!(printed(&result), "\n");
}
