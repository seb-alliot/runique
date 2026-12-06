use runique_dsl::{ast::PkType, pk_alias};
use sea_query::{Alias, ColumnDef};

/// A column pointing at `eihwaz_users.id`, of the same type: a FK of another
/// type fails on Postgres.
pub(crate) fn user_pk_reference(name: &str) -> ColumnDef {
    let mut col = ColumnDef::new(Alias::new(name));
    match pk_alias() {
        PkType::Uuid => col.uuid(),
        PkType::I64 => col.big_integer(),
        PkType::I32 => col.integer(),
    };
    col
}
