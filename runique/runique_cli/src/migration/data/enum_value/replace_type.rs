//! The type of an enum replaced under PostgreSQL by one that holds other
//! values: what an added value and a merged one both come down to.
use runique_dsl::array_literal;
use sea_orm::{ConnectionTrait, DbErr};
use sea_orm_migration::SchemaManager;
use sea_query::{
    Alias, ColumnDef, ColumnType, Expr, ExprTrait, Func, IntoIden, Order, Query, RcOrArc, Table,
    all, extension::postgres::Type,
};

use super::partial_indexes::{put_back, take_aside};
use crate::migration::data::enum_type::quoted_name;

/// A column of the type, with its default as PostgreSQL writes it.
pub(super) struct Used {
    pub(super) table: String,
    pub(super) column: String,
    /// Whether the column holds an array of the type.
    pub(super) array: bool,
    default: Option<String>,
}

/// Replaces the enum type `name`, which holds `former`, by one that holds
/// `values`, under the same name: every column of `used` moves to it. The
/// default of a column can't be cast: it is taken away for the time of the
/// change, then set again; `merged`, a value and the one that replaces it,
/// applies to the defaults. So is a partial index whose condition compares
/// with a value of the enum.
///
/// The rows must hold none of the values left out of `values` by then:
/// PostgreSQL refuses the change otherwise.
pub(super) async fn replace_type(
    manager: &SchemaManager<'_>,
    name: &str,
    used: &[Used],
    former: &[String],
    values: &[&str],
    merged: Option<(&str, &str)>,
) -> Result<(), DbErr> {
    let tables: Vec<&str> = used.iter().map(|place| place.table.as_str()).collect();
    let aside = take_aside(manager, name, &tables).await?;
    let former_type = former_name(name);
    manager
        .alter_type(
            Type::alter()
                .name(Alias::new(name))
                .rename_to(Alias::new(&former_type))
                .to_owned(),
        )
        .await?;
    manager
        .create_type(
            Type::create()
                .as_enum(Alias::new(name))
                .values(values.iter().map(|value| Alias::new(*value)))
                .to_owned(),
        )
        .await?;
    for place in used {
        let kept = |value: &str| match merged {
            Some((from, to)) if value == from => to.to_string(),
            _ => value.to_string(),
        };
        let default = place.default.as_deref().and_then(|written| {
            if place.array {
                let values: Vec<String> = array_in(written)?.iter().map(|v| kept(v)).collect();
                return Some(array_literal::write(&values));
            }
            value_in(written, former).map(kept)
        });
        move_column(manager, place, name, default.as_deref()).await?;
    }
    manager
        .drop_type(Type::drop().name(Alias::new(former_type)).to_owned())
        .await?;
    put_back(manager, &aside).await
}

/// The name the former type has until it is dropped. PostgreSQL cuts a name
/// at 63 bytes: a long one is cut here, or it would be the same.
fn former_name(name: &str) -> String {
    let kept: String = name.chars().take(40).collect();
    format!("{kept}_former")
}

/// The value of the enum a default written by PostgreSQL (`'Roman'::genre`)
/// stands for; `None` when it is none of `values`.
fn value_in<'a>(written: &str, values: &'a [String]) -> Option<&'a str> {
    values
        .iter()
        .find(|value| written.starts_with(&format!("'{}'::", value.replace('\'', "''"))))
        .map(String::as_str)
}

/// The values of the array a default written by PostgreSQL stands for:
/// `'{Roman,Essai}'::genre[]`, or `ARRAY['Roman'::genre, 'Essai'::genre]`.
fn array_in(written: &str) -> Option<Vec<String>> {
    let Some(mut rest) = written.strip_prefix("ARRAY[") else {
        let (array, _) = quoted_text(written)?;
        return array_literal::read(&array);
    };
    let mut values = Vec::new();
    if rest.starts_with(']') {
        return Some(values);
    }
    loop {
        let (value, after) = quoted_text(rest)?;
        values.push(value);
        match after.split_once(", ") {
            Some((_, next)) => rest = next,
            None => return Some(values),
        }
    }
}

/// The text in quotes `written` starts with, and what follows it.
fn quoted_text(written: &str) -> Option<(String, &str)> {
    let mut rest = written.strip_prefix('\'')?;
    let mut text = String::new();
    loop {
        let (before, after) = rest.split_once('\'')?;
        text.push_str(before);
        match after.strip_prefix('\'') {
            Some(next) => {
                text.push('\'');
                rest = next;
            }
            None => return Some((text, after)),
        }
    }
}

/// Gives the column the new type `name`, its values read by their text, and
/// its default again. A default that is no value of the enum stays where it
/// is, and PostgreSQL refuses the change.
async fn move_column(
    manager: &SchemaManager<'_>,
    place: &Used,
    name: &str,
    default: Option<&str>,
) -> Result<(), DbErr> {
    let column = || Alias::new(&place.column);
    let alter = |change: &mut ColumnDef| {
        manager.alter_table(
            Table::alter()
                .table(Alias::new(&place.table))
                .modify_column(change.take())
                .to_owned(),
        )
    };
    if default.is_some() {
        alter(ColumnDef::new(column()).default(Option::<String>::None)).await?;
    }
    let of_enum = ColumnType::Enum {
        name: Alias::new(quoted_name(name)).into_iden(),
        variants: Vec::new(),
    };
    let (column_type, text, new_type) = if place.array {
        let array = ColumnType::Array(RcOrArc::new(of_enum));
        (array, "text[]", format!("{name}[]"))
    } else {
        (of_enum, "text", name.to_string())
    };
    alter(
        ColumnDef::new_with_type(column(), column_type).using(
            Expr::col(column())
                .cast_as(Alias::new(text))
                .as_enum(Alias::new(new_type)),
        ),
    )
    .await?;
    if let Some(value) = default {
        alter(ColumnDef::new(column()).default(value)).await?;
    }
    Ok(())
}

/// The values of the type `name`, in the order the type keeps them.
pub(super) async fn values_of(
    manager: &SchemaManager<'_>,
    name: &str,
) -> Result<Vec<String>, DbErr> {
    let of_type = Query::select()
        .column(Alias::new("oid"))
        .from((Alias::new("pg_catalog"), Alias::new("pg_type")))
        .and_where(Expr::col(Alias::new("typname")).eq(name))
        .and_where(
            Func::cust(Alias::new("pg_type_is_visible"))
                .arg(Expr::col(Alias::new("oid")))
                .into(),
        )
        .to_owned();
    manager
        .get_connection()
        .query_all(
            &Query::select()
                .column(Alias::new("enumlabel"))
                .from((Alias::new("pg_catalog"), Alias::new("pg_enum")))
                .and_where(Expr::col(Alias::new("enumtypid")).in_subquery(of_type))
                .order_by(Alias::new("enumsortorder"), Order::Asc)
                .to_owned(),
        )
        .await?
        .iter()
        .map(|row| row.try_get_by_index(0))
        .collect()
}

/// The columns of the current schema that are of the type `name` or of its
/// array (`_name`), those of the views left out.
pub(super) async fn columns_of(
    manager: &SchemaManager<'_>,
    name: &str,
) -> Result<Vec<Used>, DbErr> {
    const COLUMNS: &str = "columns";
    const TABLES: &str = "tables";
    let of = |from: &str, name: &str| Expr::col((Alias::new(from), Alias::new(name)));
    let same = |name: &str| of(COLUMNS, name).equals((Alias::new(TABLES), Alias::new(name)));
    let schema = || Alias::new("information_schema");
    let current = || Func::cust(Alias::new("current_schema"));
    manager
        .get_connection()
        .query_all(
            &Query::select()
                .column((Alias::new(COLUMNS), Alias::new("table_name")))
                .column((Alias::new(COLUMNS), Alias::new("column_name")))
                .column((Alias::new(COLUMNS), Alias::new("column_default")))
                .column((Alias::new(COLUMNS), Alias::new("data_type")))
                .from((schema(), Alias::new(COLUMNS)))
                .inner_join(
                    (schema(), Alias::new(TABLES)),
                    all![same("table_schema"), same("table_name")],
                )
                .and_where(of(TABLES, "table_type").eq("BASE TABLE"))
                .and_where(of(COLUMNS, "table_schema").eq(current()))
                .and_where(of(COLUMNS, "udt_schema").eq(current()))
                .and_where(of(COLUMNS, "udt_name").is_in([name.to_string(), format!("_{name}")]))
                .to_owned(),
        )
        .await?
        .iter()
        .map(|row| {
            Ok(Used {
                table: row.try_get_by_index(0)?,
                column: row.try_get_by_index(1)?,
                default: row.try_get_by_index(2)?,
                array: row.try_get_by_index::<String>(3)? == "ARRAY",
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_default_is_read_back_as_the_value_it_stands_for() {
        let values = ["Roman".to_string(), "L'été".into(), "Rom".into()];
        for (written, value) in [
            ("'Roman'::genre", Some("Roman")),
            ("'L''été'::genre", Some("L'été")),
            ("'Rom'::\"Genre\"", Some("Rom")),
            ("'Essai'::genre", None),
            ("NULL::genre", None),
            ("pick_one()", None),
        ] {
            assert_eq!(value_in(written, &values), value, "{written}");
        }
    }

    #[test]
    fn the_default_of_an_array_is_read_back_in_its_two_forms() {
        for (written, values) in [
            ("'{}'::genre[]", Some(vec![])),
            ("ARRAY[]::genre[]", Some(vec![])),
            (
                r#"'{Roman,"L''été"}'::"Genre"[]"#,
                Some(vec!["Roman", "L'été"]),
            ),
            (r#"ARRAY['Roman'::"Genre"]"#, Some(vec!["Roman"])),
            (
                "ARRAY['Roman'::genre, 'L''été, ici'::genre]",
                Some(vec!["Roman", "L'été, ici"]),
            ),
            ("pick_some()", None),
            ("ARRAY[pick_one()]", None),
        ] {
            let values =
                values.map(|values| values.iter().map(ToString::to_string).collect::<Vec<_>>());
            assert_eq!(array_in(written), values, "{written}");
        }
    }

    // As long as PostgreSQL allows, the two names still differ once cut.
    #[test]
    fn the_former_type_never_has_the_name_of_the_new_one() {
        assert_eq!(former_name("genre"), "genre_former");
        let long = "g".repeat(63);
        let former = former_name(&long);
        assert!(former.len() <= 63 && former != long, "{former}");
    }
}
