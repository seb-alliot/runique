use sea_orm::{DbBackend, EntityTrait, QueryFilter, QueryTrait};

use super::search_condition;

/// Only the SQL is built, never run: no database, no driver feature.
mod note {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "notes")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub owner_id: Option<i32>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
use note::{Column, Entity};

fn sql(backend: DbBackend, cols: &[Column], term: &str) -> String {
    let cond = search_condition::<Entity>(backend, cols, term).unwrap();
    Entity::find().filter(cond).build(backend).to_string()
}

#[test]
fn the_term_is_lowered_and_wrapped() {
    let sql = sql(DbBackend::Sqlite, &[Column::OwnerId], "ABC");
    assert!(sql.contains(r#"LOWER(CAST("notes"."owner_id" AS"#), "{sql}");
    assert!(sql.contains("LIKE '%abc%' ESCAPE '!'"), "{sql}");
}

fn built(expr: sea_query::Expr) -> String {
    Entity::find()
        .filter(expr)
        .build(DbBackend::Sqlite)
        .to_string()
}

#[test]
fn search_operators_take_the_values_wildcards_literally() {
    let contains = built(super::like_term(Column::OwnerId, "%", "a_c%", "%"));
    assert!(
        contains.contains("LIKE '%a!_c!%%' ESCAPE '!'"),
        "{contains}"
    );
    let starts = built(super::like_term(Column::OwnerId, "", "ab", "%"));
    assert!(starts.contains("LIKE 'ab%' ESCAPE '!'"), "{starts}");
    let icontains = built(super::ci_like_term(Column::OwnerId, "%", "A%", "%"));
    assert!(
        icontains.contains("LOWER(\"notes\".\"owner_id\") LIKE '%a!%%' ESCAPE '!'"),
        "{icontains}"
    );
}

#[test]
fn the_search_macro_operators_go_through_the_escaped_helpers() {
    let value = "a_c%";
    for (sql, expected) in [
        (
            built(crate::search_apply_op!(Column::OwnerId, contains, value)),
            "LIKE '%a!_c!%%' ESCAPE '!'",
        ),
        (
            built(crate::search_apply_op!(Column::OwnerId, icontains, value)),
            "LIKE '%a!_c!%%' ESCAPE '!'",
        ),
        (
            built(crate::search_apply_op!(Column::OwnerId, startswith, value)),
            "LIKE 'a!_c!%%' ESCAPE '!'",
        ),
        (
            built(crate::search_apply_op!(Column::OwnerId, endswith, value)),
            "LIKE '%a!_c!%' ESCAPE '!'",
        ),
        (
            built(crate::search_apply_op!(Column::OwnerId, iexact, value)),
            "= LOWER('a_c%')",
        ),
    ] {
        assert!(sql.contains(expected), "{sql}");
    }
}

#[test]
fn iexact_is_an_equality_never_a_pattern() {
    let sql = built(super::eq_ci(Column::OwnerId, "a_min%"));
    assert!(sql.contains("= LOWER('a_min%')"), "{sql}");
    assert!(!sql.contains("LIKE"), "{sql}");
}

#[test]
fn a_developers_ilike_pattern_keeps_its_wildcards() {
    let sql = built(super::ci_like(Column::OwnerId, "a_c%", false));
    assert!(sql.contains("LIKE 'a_c%'"), "{sql}");
    assert!(!sql.contains("ESCAPE"), "{sql}");
}

#[test]
fn wildcards_typed_by_the_user_are_escaped() {
    let sql = sql(DbBackend::Sqlite, &[Column::OwnerId], "5_0%!");
    assert!(sql.contains("'%5!_0!%!!%'"), "{sql}");
}

#[test]
fn every_column_is_searched_with_or() {
    let sql = sql(DbBackend::Sqlite, &[Column::Id, Column::OwnerId], "a");
    assert!(sql.contains(r#""notes"."id""#), "{sql}");
    assert!(sql.contains(" OR "), "{sql}");
}

#[test]
fn the_cast_follows_the_backend() {
    assert!(sql(DbBackend::MySql, &[Column::Id], "a").contains("CHAR)"));
    assert!(sql(DbBackend::Postgres, &[Column::Id], "a").contains("TEXT)"));
}

#[test]
fn no_column_or_a_blank_term_is_no_search() {
    assert!(search_condition::<Entity>(DbBackend::Sqlite, &[], "a").is_none());
    assert!(search_condition::<Entity>(DbBackend::Sqlite, &[Column::Id], "   ").is_none());
}

fn ci_sql(backend: DbBackend, negate: bool) -> String {
    Entity::find()
        .filter(super::ci_like(Column::OwnerId, "%AbC%", negate))
        .build(backend)
        .to_string()
}

#[test]
fn a_case_insensitive_like_renders_on_every_engine() {
    for backend in [DbBackend::MySql, DbBackend::Sqlite, DbBackend::Postgres] {
        let sql = ci_sql(backend, false);
        assert!(sql.contains("LOWER("), "{sql}");
        assert!(sql.contains(" LIKE '%abc%'"), "{sql}");
        assert!(!sql.contains("ILIKE") && !sql.contains("NOT LIKE"), "{sql}");
    }
}

#[test]
fn a_negated_case_insensitive_like_is_not_like() {
    for backend in [DbBackend::MySql, DbBackend::Sqlite, DbBackend::Postgres] {
        let sql = ci_sql(backend, true);
        assert!(sql.contains(" NOT LIKE '%abc%'"), "{sql}");
    }
}

/// Past what a signed 64-bit offset holds, the offset stops there.
#[cfg(feature = "admin")]
#[test]
fn a_page_offset_never_leaves_the_databases_range() {
    use super::page_offset;
    assert_eq!(
        [0, 1, 2, 3].map(|page| page_offset(page, 25)),
        [0, 0, 25, 50]
    );
    let last = i64::MAX.unsigned_abs();
    assert_eq!(page_offset(u64::MAX, 25), last);
    assert_eq!(page_offset(u64::MAX, 1), last);
    assert_eq!(page_offset(last, 2), last);
}
