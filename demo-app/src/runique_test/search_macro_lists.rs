//! The list fields (`checkbox`, `multichoice`) in `search!`: `has`, `has_any`,
//! `has_all`, alone and among other conditions.
//!
//! The model is declared here, not in `entities`: no table of the app has a
//! list field. Its tables are created in the transaction of the test and go
//! with it, which only PostgreSQL and SQLite do.
use runique::{
    macros::database::query::RuniqueQueryBuilder,
    prelude::*,
    runique_test::{TestFailure, runique_test},
};
use sea_orm::{
    ConnectionTrait, DbErr,
    sea_query::{Alias, ColumnDef, Table},
};

use self::hike::{Entity as Hike, Level};

mod hike {
    use runique::prelude::*;

    model! {
        Hike,
        table: "runique_test_search_hike",
        pk: id => i32,
        enums: {
            Level: i16 [Easy = 1, Steady = 2, Hard = 3],
        },
        {
            name: text [required],
            levels: multichoice [enum(Level)],
        }
    }
}

fn column(name: &str) -> ColumnDef {
    ColumnDef::new(Alias::new(name))
}

/// `easy` has one level, `mixed` two, `none` none at all.
async fn insert_hikes(db: &ADb) -> Result<(), DbErr> {
    let hikes = Table::create()
        .table(Alias::new("runique_test_search_hike"))
        .col(
            column("id")
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
        .col(column("name").text().not_null())
        .to_owned();
    db.execute(&hikes).await?;
    let levels = Table::create()
        .table(Alias::new("runique_test_search_hike_levels"))
        .col(
            column("id")
                .big_integer()
                .not_null()
                .auto_increment()
                .primary_key(),
        )
        .col(column("owner_id").integer().not_null())
        .col(column("value").small_integer().not_null())
        .to_owned();
    db.execute(&levels).await?;

    let rows = [
        ("easy", vec![Level::Easy]),
        ("mixed", vec![Level::Easy, Level::Hard]),
        ("none", vec![]),
    ];
    for (name, levels) in rows {
        hike::ActiveModel {
            name: Set(name.to_string()),
            ..Default::default()
        }
        .insert(db)
        .await?
        .set_levels(db, levels)
        .await?;
    }
    Ok(())
}

/// `query`, sorted by name, against the names `expected`.
async fn check(
    db: &ADb,
    what: &str,
    query: RuniqueQueryBuilder<Hike>,
    expected: &[&str],
) -> Result<(), DbErr> {
    let rows = query.asc(hike::Column::Name).all(db).await?;
    let got: Vec<String> = rows.into_iter().map(|row| row.name).collect();
    if got != expected {
        return Err(DbErr::Custom(format!(
            "{what}: got {got:?}, expected {expected:?}"
        )));
    }
    eprintln!("    ✓ {what}: {got:?}");
    Ok(())
}

/// The condition alone, then among others: two separate arms of the macro.
macro_rules! both {
    ($db:expr, [$($cond:tt)+] => $expected:expr) => {
        let what = stringify!($($cond)+);
        check($db, &format!("alone: {what}"), search!(Hike => $($cond)+), &$expected).await?;
        let among = search!(Hike => Name not_null, $($cond)+, asc Id);
        check($db, &format!("among: {what}"), among, &$expected).await?;
    };
}

#[tokio::test]
async fn values_of_a_list_field() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        insert_hikes(db).await?;
        both!(db, [Levels has Level::Easy] => ["easy", "mixed"]);
        both!(db, [Levels has Level::Steady] => []);
        both!(db, [Levels has_any [Level::Steady, Level::Hard]] => ["mixed"]);
        both!(db, [Levels has_all [Level::Easy, Level::Hard]] => ["mixed"]);
        both!(db, [!Levels has Level::Hard] => ["easy", "none"]);
        both!(db, [!Levels has_any [Level::Easy, Level::Hard]] => ["none"]);
        // No value asked: `has_any` finds nothing, `has_all` everything.
        both!(db, [Levels has_any Vec::<Level>::new()] => []);
        both!(db, [Levels has_all Vec::<Level>::new()] => ["easy", "mixed", "none"]);
        Ok(())
    })
    .await
}
