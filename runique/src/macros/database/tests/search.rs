//! The SQL of each form `search!` accepts, alone then after another condition.
use sea_orm::{DbBackend, QueryTrait, entity::prelude::*};

use crate::macros::database::query::RuniqueQueryBuilder;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "notes")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub title: String,
    pub age: i32,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

/// What follows `FROM "notes"` in the query.
fn conditions(query: RuniqueQueryBuilder<Entity>) -> String {
    let sql = query.into_select().build(DbBackend::Sqlite).to_string();
    let (_, rest) = sql.split_once(r#"FROM "notes""#).unwrap();
    rest.trim().to_string()
}

macro_rules! alone_and_after {
    ([$($condition:tt)+] => $expected:literal) => {
        assert_eq!(
            conditions(search!(Entity => $($condition)+)),
            format!("WHERE {}", $expected)
        );
        assert_eq!(
            conditions(search!(Entity => $($condition)+,)),
            format!("WHERE {}", $expected)
        );
        assert_eq!(
            conditions(search!(Entity => Id gt 0, $($condition)+)),
            format!(r#"WHERE "notes"."id" > 0 AND {}"#, $expected)
        );
    };
}

#[test]
fn a_condition_reads_the_same_alone_and_after_another() {
    let ages = [1, 2];
    alone_and_after!([Age eq 3] => r#""notes"."age" = 3"#);
    alone_and_after!([Age ne 3] => r#""notes"."age" <> 3"#);
    alone_and_after!([Age gte 3] => r#""notes"."age" >= 3"#);
    alone_and_after!([Title like "a%"] => r#""notes"."title" LIKE 'a%'"#);
    alone_and_after!([Age isnull] => r#""notes"."age" IS NULL"#);
    alone_and_after!([Age not_null] => r#""notes"."age" IS NOT NULL"#);
    alone_and_after!([Age in [1, 2]] => r#""notes"."age" IN (1, 2)"#);
    alone_and_after!([Age not_in [1, 2]] => r#""notes"."age" NOT IN (1, 2)"#);
    alone_and_after!([Age in (ages)] => r#""notes"."age" IN (1, 2)"#);
    alone_and_after!([Age not_in (ages)] => r#""notes"."age" NOT IN (1, 2)"#);
    alone_and_after!([?Age in (ages)] => r#""notes"."age" IN (1, 2)"#);
}

#[test]
fn a_group_reads_the_same_alone_and_after_another() {
    let alone = [
        conditions(search!(Entity => Age range (1, 9))),
        conditions(search!(Entity => Age not_range (1, 9))),
        conditions(search!(Entity => or(Age eq 1, Title eq "a"))),
        conditions(search!(Entity => !Age eq 3)),
    ];
    let after = [
        conditions(search!(Entity => Id gt 0, Age range (1, 9))),
        conditions(search!(Entity => Id gt 0, Age not_range (1, 9))),
        conditions(search!(Entity => Id gt 0, or(Age eq 1, Title eq "a"))),
        conditions(search!(Entity => Id gt 0, !Age eq 3)),
    ];
    let expected = [
        [r#""notes"."age" >= 1"#, " AND ", r#""notes"."age" <= 9"#],
        [r#""notes"."age" < 1"#, " OR ", r#""notes"."age" > 9"#],
        [r#""notes"."age" = 1"#, " OR ", r#""notes"."title" = 'a'"#],
        ["NOT", "", r#""notes"."age" = 3"#],
    ];
    for ((alone, after), parts) in alone.iter().zip(&after).zip(&expected) {
        for part in parts {
            assert!(alone.contains(part), "{part} missing from {alone}");
            assert!(after.contains(part), "{part} missing from {after}");
        }
    }
}

#[test]
fn an_empty_optional_list_filters_nothing() {
    let none: [i32; 0] = [];
    assert_eq!(conditions(search!(Entity => ?Age in (none))), "");
    assert_eq!(conditions(search!(Entity => ?Age not_in (none))), "");
    assert_eq!(conditions(search!(Entity)), "");
}

#[test]
fn sorting_needs_no_condition() {
    assert_eq!(
        conditions(search!(Entity => desc Age, asc Id)),
        r#"ORDER BY "notes"."age" DESC, "notes"."id" ASC"#
    );
}
