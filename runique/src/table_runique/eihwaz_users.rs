//! The accounts.
use sea_orm::DbErr;
use sea_query::{Alias, Check, ColumnDef, Expr, ExprTrait, Table, TableCreateStatement};

/// Generates the `TableCreateStatement` for the `eihwaz_users` table.
pub fn create_eihwaz_users_table() -> TableCreateStatement {
    let mut pk_col = ColumnDef::new(Alias::new("id"));
    #[cfg(feature = "pk-uuid")]
    pk_col.uuid();
    #[cfg(feature = "pk-string")]
    pk_col.string();
    #[cfg(feature = "big-pk")]
    pk_col.big_integer();
    #[cfg(not(any(feature = "big-pk", feature = "pk-uuid", feature = "pk-string")))]
    pk_col.integer();
    pk_col.not_null().primary_key();
    // UUID and text keys are generated application-side (Uuid::now_v7()), never DB auto-increment.
    #[cfg(not(any(feature = "pk-uuid", feature = "pk-string")))]
    pk_col.auto_increment();
    Table::create()
        .table(Alias::new("eihwaz_users"))
        .if_not_exists()
        .col(&mut pk_col)
        .col(
            ColumnDef::new(Alias::new("username"))
                .string()
                .not_null()
                .unique_key(),
        )
        .col(
            ColumnDef::new(Alias::new("email"))
                .string()
                .not_null()
                .unique_key(),
        )
        .col(ColumnDef::new(Alias::new("password")).string().not_null())
        .col(
            ColumnDef::new(Alias::new("is_active"))
                .boolean()
                .not_null()
                .default(false),
        )
        .col(
            ColumnDef::new(Alias::new("is_dirigeant"))
                .boolean()
                .not_null()
                .default(false),
        )
        .col(
            ColumnDef::new(Alias::new("is_admin"))
                .boolean()
                .not_null()
                .default(false),
        )
        .col(
            ColumnDef::new(Alias::new("is_superuser"))
                .boolean()
                .not_null()
                .default(false),
        )
        .col(ColumnDef::new(Alias::new("created_at")).date_time().null())
        .col(ColumnDef::new(Alias::new("updated_at")).date_time().null())
        // When the account's owner first took it over through the emailed link.
        .col(
            ColumnDef::new(Alias::new("activated_at"))
                .date_time()
                .null(),
        )
        .col(
            ColumnDef::new(Alias::new("session_version"))
                .integer()
                .not_null()
                .default(0),
        )
        // The database itself refuses an active account that was never
        // activated, whatever writes it — the ORM, raw SQL, a script.
        .check(Check::named(
            ACTIVE_NEEDS_ACTIVATION,
            Expr::col(Alias::new("is_active"))
                .not()
                .or(Expr::col(Alias::new("activated_at")).is_not_null()),
        ))
        // A boolean isn't a number on every engine: CASE turns each rank flag
        // into 0/1 the same way on the three.
        .check(Check::named(
            ONE_RANK_AT_MOST,
            rank_flag("is_superuser")
                .add(rank_flag("is_dirigeant"))
                .add(rank_flag("is_admin"))
                .lte(1),
        ))
        .to_owned()
}

fn rank_flag(column: &str) -> Expr {
    Expr::case(Expr::col(Alias::new(column)), 1)
        .finally(0)
        .into()
}

/// "Turnkey" migration to create the `eihwaz_users` table.
/// To be placed first in the `Migrator` `vec!`.
pub struct EihwazUsersMigration;

impl sea_orm_migration::MigrationName for EihwazUsersMigration {
    fn name(&self) -> &str {
        "m000000_000001_runique_eihwaz_users"
    }
}

#[async_trait::async_trait]
impl sea_orm_migration::MigrationTrait for EihwazUsersMigration {
    async fn up(&self, manager: &sea_orm_migration::SchemaManager) -> Result<(), DbErr> {
        manager.create_table(create_eihwaz_users_table()).await
    }

    async fn down(&self, manager: &sea_orm_migration::SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Alias::new("eihwaz_users")).to_owned())
            .await
    }
}

/// Name of the `CHECK` constraint "an active account has been activated", so a
/// refusal can be recognised whatever the engine.
pub const ACTIVE_NEEDS_ACTIVATION: &str = "eihwaz_users_active_needs_activation";

/// Name of the `CHECK` constraint "at most one of superuser, dirigeant, admin".
pub const ONE_RANK_AT_MOST: &str = "eihwaz_users_one_rank_at_most";
