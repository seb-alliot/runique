//! Every form `search!` and `search_cond!` accept, run against the database,
//! with the exact rows each one gives back.
//!
//! `both!` writes each condition twice: alone, then among others. The macro
//! expands these two through separate arms, so one can work and not the other.
//!
//! `cargo test -p demo-app search_macro -- --nocapture --test-threads=1`
use runique::{
    macros::database::query::RuniqueQueryBuilder,
    prelude::*,
    runique_test::{TestFailure, runique_test},
    search_cond,
};
use sea_orm::{ColumnTrait, DbErr, QuerySelect};

use super::{form_save::named_request, model_into_form::AllFieldsForm};
use crate::entities::{
    test_all_field::{ActiveModel, Column, Entity as Row},
    test_relation_child as child, test_relation_parent as parent,
};

/// Held by every row of these tests: the table may already have others.
const MARK: &str = "runique-test-search";

/// `(label, f_text, f_integer)`. `%` and `_` are there to tell a wildcard from
/// a plain character, and `empty` to see what NULL does to each condition.
const ROWS: [(&str, Option<&str>, Option<i32>); 7] = [
    ("alpha", Some("Alpha"), Some(10)),
    ("beta", Some("beta"), Some(20)),
    ("percent", Some("50% off"), Some(30)),
    ("plain", Some("50x off"), Some(40)),
    ("snake", Some("a_c"), Some(50)),
    ("letters", Some("abc"), Some(60)),
    ("empty", None, None),
];

async fn insert_rows(db: &ADb) -> Result<(), DbErr> {
    for (label, text, integer) in ROWS {
        ActiveModel {
            f_select: Set(Some(label.to_string())),
            f_text: Set(text.map(str::to_string)),
            f_integer: Set(integer),
            f_slug: Set(Some(MARK.to_string())),
            ..Default::default()
        }
        .insert(db)
        .await?;
    }
    Ok(())
}

/// The labels of the rows `query` finds among those of the test, in its order.
async fn labels(db: &ADb, query: RuniqueQueryBuilder<Row>) -> Result<Vec<String>, DbErr> {
    let rows = query.filter(Column::FSlug.eq(MARK)).all(db).await?;
    Ok(rows.into_iter().filter_map(|row| row.f_select).collect())
}

/// `Err` naming `what` when `got` isn't `expected`, order included.
fn same<T, U>(what: &str, got: T, expected: U) -> Result<(), DbErr>
where
    T: std::fmt::Debug + PartialEq<U>,
    U: std::fmt::Debug,
{
    if got != expected {
        return Err(DbErr::Custom(format!(
            "{what}: got {got:?}, expected {expected:?}"
        )));
    }
    eprintln!("    ✓ {what}: {got:?}");
    Ok(())
}

/// [`same`], whatever the order.
fn same_rows(what: &str, mut got: Vec<String>, expected: &[&str]) -> Result<(), DbErr> {
    let mut expected = expected.to_vec();
    expected.sort_unstable();
    got.sort_unstable();
    same(what, got, expected)
}

/// The condition among others: the arms of `search_munch!`.
macro_rules! among {
    ($db:expr, [$($cond:tt)+] => $expected:expr) => {
        same_rows(
            concat!("among: ", stringify!($($cond)+)),
            labels($db, search!(Row => FSlug eq MARK, $($cond)+, asc FSelect)).await?,
            &$expected,
        )?
    };
}

/// The condition alone, the arms of `search!`, then [`among!`].
macro_rules! both {
    ($db:expr, [$($cond:tt)+] => $expected:expr) => {
        same_rows(
            concat!("alone: ", stringify!($($cond)+)),
            labels($db, search!(Row => $($cond)+)).await?,
            &$expected,
        )?;
        among!($db, [$($cond)+] => $expected)
    };
}

const ALL: [&str; 7] = [
    "alpha", "beta", "percent", "plain", "snake", "letters", "empty",
];

#[tokio::test]
async fn comparisons() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        insert_rows(db).await?;
        both!(db, [FInteger eq 10] => ["alpha"]);
        both!(db, [FInteger exact 10] => ["alpha"]);
        // SQL compares NULL to nothing: `ne` leaves `empty` out.
        both!(db, [FInteger ne 10] => ["beta", "percent", "plain", "snake", "letters"]);
        both!(db, [FInteger gt 40] => ["snake", "letters"]);
        both!(db, [FInteger gte 50] => ["snake", "letters"]);
        both!(db, [FInteger lt 20] => ["alpha"]);
        both!(db, [FInteger lte 20] => ["alpha", "beta"]);
        both!(db, [FInteger isnull] => ["empty"]);
        both!(db, [FInteger not_null] => ["alpha", "beta", "percent", "plain", "snake", "letters"]);
        Ok(())
    })
    .await
}

// `like` and its kin: the pattern is the developer's, wildcards included.
#[tokio::test]
async fn written_patterns() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        insert_rows(db).await?;
        both!(db, [FText like "50%"] => ["percent", "plain"]);
        both!(db, [FText like "a_c"] => ["snake", "letters"]);
        both!(db, [FText not_like "50%"] => ["alpha", "beta", "snake", "letters"]);
        both!(db, [FText ilike "ALPHA"] => ["alpha"]);
        both!(db, [FText ilike "B%"] => ["beta"]);
        both!(db, [FText not_ilike "A%"] => ["beta", "percent", "plain"]);
        Ok(())
    })
    .await
}

// `contains` and its kin: `%` and `_` in the value are plain characters.
#[tokio::test]
async fn literal_texts() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        insert_rows(db).await?;
        both!(db, [FText contains "0% o"] => ["percent"]);
        both!(db, [FText contains "a_c"] => ["snake"]);
        both!(db, [FText icontains "ALP"] => ["alpha"]);
        both!(db, [FText icontains "50%"] => ["percent"]);
        both!(db, [FText startswith "50%"] => ["percent"]);
        both!(db, [FText startswith "be"] => ["beta"]);
        both!(db, [FText endswith "_c"] => ["snake"]);
        both!(db, [FText endswith "off"] => ["percent", "plain"]);
        both!(db, [FText iexact "ALPHA"] => ["alpha"]);
        both!(db, [FText iexact "A_C"] => ["snake"]);
        Ok(())
    })
    .await
}

// Only PostgreSQL has a `LIKE` that always tells `A` from `a`: SQLite's
// ignores the case of ASCII, MySQL's follows the collation.
#[cfg(feature = "postgres")]
#[tokio::test]
async fn the_case_counts_without_the_i() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        insert_rows(db).await?;
        both!(db, [FText like "alpha"] => []);
        both!(db, [FText contains "ALP"] => []);
        both!(db, [FText startswith "al"] => []);
        both!(db, [FText endswith "BC"] => []);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn lists_of_values() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        insert_rows(db).await?;
        let some = vec![10, 20];
        let none: Vec<i32> = Vec::new();
        both!(db, [FInteger in [10, 20]] => ["alpha", "beta"]);
        both!(db, [FInteger in [10]] => ["alpha"]);
        both!(db, [FText in ["Alpha", "beta"]] => ["alpha", "beta"]);
        both!(db, [FInteger not_in [10, 20]] => ["percent", "plain", "snake", "letters"]);
        both!(db, [FInteger in (some)] => ["alpha", "beta"]);
        both!(db, [FInteger not_in (some)] => ["percent", "plain", "snake", "letters"]);
        // An empty list: `in` finds nothing, `not_in` everything, NULL too.
        both!(db, [FInteger in (none)] => []);
        both!(db, [FInteger not_in (none)] => ALL);
        // With `?`, an empty list takes the condition away.
        both!(db, [?FInteger in (some)] => ["alpha", "beta"]);
        both!(db, [?FInteger not_in (some)] => ["percent", "plain", "snake", "letters"]);
        both!(db, [?FInteger in (none)] => ALL);
        both!(db, [?FInteger not_in (none)] => ALL);
        Ok(())
    })
    .await
}

// Both bounds belong to the range.
#[tokio::test]
async fn ranges() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        insert_rows(db).await?;
        both!(db, [FInteger range (20, 40)] => ["beta", "percent", "plain"]);
        both!(db, [FInteger not_range (20, 40)] => ["alpha", "snake", "letters"]);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn either_and_not() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        insert_rows(db).await?;
        both!(db, [or(FInteger eq 10, FText eq "beta")] => ["alpha", "beta"]);
        both!(db, [or(FText icontains "ALP", FInteger gte 60,)] => ["alpha", "letters"]);
        // NOT (NULL = 10) is NULL: `empty` stays out here too.
        both!(db, [!FInteger eq 10] => ["beta", "percent", "plain", "snake", "letters"]);
        both!(db, [!FText icontains "50"] => ["alpha", "beta", "snake", "letters"]);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn several_conditions_and_orders() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        insert_rows(db).await?;
        same_rows("no condition", labels(db, search!(Row)).await?, &ALL)?;

        let all_of_them = search!(Row =>
            FInteger gte 20,
            or(FText startswith "50", FText startswith "a"),
            !FText contains "_",
            ?FInteger not_in (vec![40]),
            desc FInteger,
        );
        same(
            "all of them",
            labels(db, all_of_them).await?,
            ["letters", "percent"],
        )?;

        let filled = |query: RuniqueQueryBuilder<Row>| query.filter(Column::FInteger.lte(30));
        let ascending = filled(search!(Row => asc FInteger));
        same(
            "asc",
            labels(db, ascending).await?,
            ["alpha", "beta", "percent"],
        )?;
        let descending = filled(search!(Row => desc FInteger));
        same(
            "desc",
            labels(db, descending).await?,
            ["percent", "beta", "alpha"],
        )?;
        // The first order wins, the second only settles its ties.
        let two = filled(search!(Row => asc FSlug, desc FInteger));
        same(
            "asc, desc",
            labels(db, two).await?,
            ["percent", "beta", "alpha"],
        )?;
        Ok(())
    })
    .await
}

// `@Form` finds the entity of the form, whatever follows.
#[tokio::test]
async fn from_a_form() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        insert_rows(db).await?;
        let alone = search!(@AllFieldsForm => FInteger eq 10);
        same("@Form, alone", labels(db, alone).await?, ["alpha"])?;
        let among = search!(@AllFieldsForm => FInteger lte 20, desc FInteger);
        same("@Form, among", labels(db, among).await?, ["beta", "alpha"])?;
        Ok(())
    })
    .await
}

// What reads the rows. `first` takes one of several, `one` refuses to choose.
#[tokio::test]
async fn endings() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        insert_rows(db).await?;
        let label = |row: Option<crate::entities::test_all_field::Model>| {
            row.and_then(|row| row.f_select).unwrap_or_default()
        };
        let two = || search!(Row => FSlug eq MARK, FInteger lte 20, asc FInteger);
        let single = || search!(Row => FSlug eq MARK, FInteger eq 10);
        let nothing = || search!(Row => FSlug eq MARK, FInteger eq 999);

        same("count", two().count(db).await?, 2)?;
        same("count, nothing", nothing().count(db).await?, 0)?;
        same("first of two", label(two().first(db).await?), "alpha")?;
        same("first, nothing", nothing().first(db).await?.is_none(), true)?;
        same("one", label(single().one(db).await?), "alpha")?;
        same("one, nothing", nothing().one(db).await?.is_none(), true)?;
        same("one of two is an error", two().one(db).await.is_err(), true)?;
        // Past `into_select`, `one` is sea-orm's: it takes the first row.
        let select = two().into_select();
        same(
            "into_select, one of two",
            label(select.one(db).await?),
            "alpha",
        )?;

        let request = named_request(db, "search", &[], &[]);
        let found = two().get_or_404(db, &request, "no row").await;
        same(
            "get_or_404",
            found.ok().and_then(|row| row.f_integer),
            Some(10),
        )?;
        let missing = nothing().get_or_404(db, &request, "no row").await;
        let status = missing.err().map(|error| error.context.status_code);
        same("get_or_404, nothing", status, Some(404))?;
        Ok(())
    })
    .await
}

// What the builder adds after the macro.
#[tokio::test]
async fn complements() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        insert_rows(db).await?;
        let sorted = || search!(Row => FInteger not_null, asc FInteger);
        let integer = Column::FInteger;

        let query = sorted().filter(integer.gt(40));
        same("filter", labels(db, query).await?, ["snake", "letters"])?;
        let query = sorted().exclude(integer.lte(40));
        same("exclude", labels(db, query).await?, ["snake", "letters"])?;
        let query = sorted().filter_many([(Column::FText, "beta"), (Column::FSelect, "beta")]);
        same("filter_many", labels(db, query).await?, ["beta"])?;
        let query = sorted().exclude_many([(integer, 10), (integer, 20), (integer, 30)]);
        same(
            "exclude_many",
            labels(db, query).await?,
            ["plain", "snake", "letters"],
        )?;

        let page = search!(Row => FSlug eq MARK, FInteger not_null, asc FInteger)
            .limit(2)
            .offset(1);
        same(
            "limit, offset",
            labels(db, page).await?,
            ["beta", "percent"],
        )?;

        let few = || search!(Row => FInteger lte 20);
        same(
            "asc",
            labels(db, few().asc(integer)).await?,
            ["alpha", "beta"],
        )?;
        same(
            "desc",
            labels(db, few().desc(integer)).await?,
            ["beta", "alpha"],
        )?;
        let query = few().order_by_asc(integer);
        same("order_by_asc", labels(db, query).await?, ["alpha", "beta"])?;
        let query = few().order_by_desc(integer);
        same("order_by_desc", labels(db, query).await?, ["beta", "alpha"])?;
        let query = few().order_by_expr(integer, Order::Desc);
        same("order_by_expr", labels(db, query).await?, ["beta", "alpha"])?;
        let query = few().order_by_random();
        same_rows(
            "order_by_random",
            labels(db, query).await?,
            &["alpha", "beta"],
        )?;

        let texts: Vec<Option<String>> = few()
            .filter(Column::FSlug.eq(MARK))
            .asc(integer)
            .into_select()
            .select_only()
            .column(Column::FText)
            .into_tuple()
            .all(db)
            .await?;
        let expected = [Some("Alpha".to_string()), Some("beta".to_string())];
        same("into_select, one column", texts, expected)?;
        Ok(())
    })
    .await
}

/// Two parents, `runique_test with` and its two children, `runique_test without`.
async fn insert_family(db: &ADb) -> Result<(), DbErr> {
    for (name, children) in [("with", &["first", "second"][..]), ("without", &[])] {
        let parent = parent::ActiveModel {
            name: Set(format!("runique_test {name}")),
            ..Default::default()
        }
        .insert(db)
        .await?;
        for label in children {
            child::ActiveModel {
                parent_id: Set(parent.id),
                label: Set(format!("runique_test {label}")),
                ..Default::default()
            }
            .insert(db)
            .await?;
        }
    }
    Ok(())
}

#[tokio::test]
async fn joined_tables() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        insert_family(db).await?;
        let children = search!(child::Entity =>
            join ParentId, parent::Name eq "runique_test with", desc Label)
        .all(db)
        .await?;
        let children: Vec<_> = children.into_iter().map(|row| row.label).collect();
        let expected = ["runique_test second", "runique_test first"];
        same("join, module::Col", children, expected)?;

        // An inner join drops the parent without children, a left join keeps it.
        let ours = || search!(parent::Entity => Name startswith "runique_test with");
        let joined = search!(parent::Entity =>
            join Children, Name startswith "runique_test with")
        .count(db)
        .await?;
        same("join, one row per child", joined, 2)?;
        let childless = search!(parent::Entity =>
            left_join Children, Name startswith "runique_test with")
        .filter(child::Column::Id.is_null())
        .all(db)
        .await?;
        let childless: Vec<_> = childless.into_iter().map(|row| row.name).collect();
        same("left_join", childless, ["runique_test without"])?;

        let relation = || sea_orm::RelationTrait::def(&parent::Relation::Children);
        same(".join", ours().join(relation()).count(db).await?, 2)?;
        same(
            ".left_join",
            ours().left_join(relation()).count(db).await?,
            3,
        )?;

        let pairs = search!(child::Entity => Label startswith "runique_test ", asc Label)
            .also_related(parent::Entity)
            .all(db)
            .await?;
        let names: Vec<_> = pairs
            .into_iter()
            .map(|(row, parent)| (row.label, parent.map(|parent| parent.name)))
            .collect();
        let with = Some("runique_test with".to_string());
        let expected = [
            ("runique_test first".to_string(), with.clone()),
            ("runique_test second".to_string(), with),
        ];
        same("also_related", names, expected)?;
        Ok(())
    })
    .await
}

#[tokio::test]
async fn search_cond_forms() -> Result<(), TestFailure> {
    runique_test::<ADb>(super::ENV, async |db| {
        insert_rows(db).await?;
        let with = |condition| search!(Row).filter(condition);
        let some = vec![10, 20];
        let none: Vec<i32> = Vec::new();

        let cond = search_cond!(db => Row => all_columns icontains "ALPHA");
        same_rows("all_columns", labels(db, with(cond)).await?, &["alpha"])?;
        let cond = search_cond!(db => Row => all_columns icontains "50% OFF");
        same_rows(
            "all_columns, literal %",
            labels(db, with(cond)).await?,
            &["percent"],
        )?;

        let cond = search_cond!(db => Row => or("f_text" icontains "BETA"));
        same_rows("or, one column", labels(db, with(cond)).await?, &["beta"])?;
        // The column is read as text: a number is searched like the rest.
        let cond =
            search_cond!(db => Row => or("f_text" icontains "A_C", "f_integer" icontains "60"));
        same_rows(
            "or, a number",
            labels(db, with(cond)).await?,
            &["snake", "letters"],
        )?;

        let cond = search_cond!(db => Row => ?FInteger in (some));
        same_rows("?in", labels(db, with(cond)).await?, &["alpha", "beta"])?;
        let cond = search_cond!(db => Row => ?FInteger in (none));
        same_rows("?in, empty", labels(db, with(cond)).await?, &ALL)?;
        let cond = search_cond!(db => Row => ?FInteger not_in (some));
        let expected = ["percent", "plain", "snake", "letters"];
        same_rows("?not_in", labels(db, with(cond)).await?, &expected)?;
        let cond = search_cond!(db => Row => ?FInteger not_in (none));
        same_rows("?not_in, empty", labels(db, with(cond)).await?, &ALL)?;
        Ok(())
    })
    .await
}
