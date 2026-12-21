use crate::migration::types::{ColumnType, ParsedColumn};

/// The type of an enum column, chosen when the migration runs: the Postgres
/// enum type there, a plain string elsewhere: the entity `model!{}`
/// generates reads it as a string off Postgres, and sea-query would render
/// `ColumnType::Enum` as a native `ENUM(...)` on MySQL, whose value
/// list the later migrations (value added, renamed) never update.
///
/// sea-query writes the name of the type as it is given, without quotes of
/// its own: one that must keep its upper case comes with them (`"Genre"`).
///
/// An array has no other engine to choose from: `makemigrations` refuses it
/// off PostgreSQL.
pub(crate) fn enum_column_type(col: &ParsedColumn) -> String {
    let enum_name = col.enum_name.as_deref().unwrap_or(&col.name);
    let variants: Vec<String> = col
        .enum_string_values
        .iter()
        .map(|v| format!("Alias::new({v:?}).into_iden()"))
        .collect();
    let of_postgres = format!(
        "ColumnType::Enum {{ name: Alias::new({enum_name:?}).into_iden(), variants: vec![{}] }}",
        variants.join(", ")
    );
    if col.col_type == ColumnType::EnumArray {
        return format!("ColumnType::Array(sea_query::RcOrArc::new({of_postgres}))");
    }
    format!(
        "if manager.get_connection().get_database_backend() == sea_orm::DbBackend::Postgres {{ {of_postgres} }} else {{ ColumnType::String(Default::default()) }}",
    )
}
