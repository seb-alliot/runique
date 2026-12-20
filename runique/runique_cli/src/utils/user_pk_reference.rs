use runique_dsl::{ast::PkType, pk_alias};
use sea_query::{Alias, ColumnDef};

/// A column pointing at `eihwaz_users.id`, of the same type: a FK of another
/// type fails on Postgres.
pub(crate) fn user_pk_reference(name: &str) -> ColumnDef {
    let mut col = ColumnDef::new(Alias::new(name));
    match pk_alias() {
        PkType::Uuid => col.uuid(),
        PkType::String => col.string(),
        PkType::I64 => col.big_integer(),
        PkType::I32 => col.integer(),
    };
    col
}

#[cfg(test)]
mod tests {
    use runique_dsl::with_project_pk;
    use sea_query::{PostgresQueryBuilder, Table};

    use super::*;

    fn rendered(ty: PkType) -> String {
        with_project_pk(ty, || {
            let mut col = user_pk_reference("owner_id");
            Table::create()
                .table(Alias::new("t"))
                .col(&mut col)
                .to_string(PostgresQueryBuilder)
        })
    }

    #[test]
    fn the_column_has_the_type_of_the_key_it_points_at() {
        assert!(rendered(PkType::I32).contains(r#""owner_id" integer"#));
        assert!(rendered(PkType::I64).contains(r#""owner_id" bigint"#));
        assert!(rendered(PkType::Uuid).contains(r#""owner_id" uuid"#));
        assert!(rendered(PkType::String).contains(r#""owner_id" varchar"#));
    }

    #[test]
    fn the_column_takes_the_name_given_and_nothing_else() {
        for ty in [PkType::I32, PkType::I64, PkType::Uuid, PkType::String] {
            let sql = rendered(ty);
            assert!(!sql.contains("NOT NULL"), "{sql}");
            assert!(!sql.contains("PRIMARY KEY"), "{sql}");
            assert!(!sql.contains("UNIQUE"), "{sql}");
            assert!(!sql.contains("serial"), "{sql}");
            assert!(!sql.contains("DEFAULT"), "{sql}");
        }
    }

    #[test]
    fn the_caller_decides_whether_the_column_is_nullable() {
        let mut col = user_pk_reference("owner_id");
        col.not_null();
        let sql = Table::create()
            .table(Alias::new("t"))
            .col(&mut col)
            .to_string(PostgresQueryBuilder);
        assert!(sql.contains("NOT NULL"), "{sql}");
    }
}
