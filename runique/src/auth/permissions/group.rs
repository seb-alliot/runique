//! SeaORM entity `eihwaz_groups`: admin permission groups.
use sea_orm::entity::prelude::*;

use crate::schema::{ModelSchema, PrimaryKeyDef, pk_type::Pk};

/// SeaORM model for `eihwaz_groups`: a named permission group, linked to
/// users via `users_groups` and to resource permissions via `rights`.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, serde::Serialize, serde::Deserialize)]
#[sea_orm(table_name = "eihwaz_groups")]
pub struct Model {
    // `eihwaz_groups.id` is always INTEGER, whatever `Pk` is (big-pk/pk-uuid) —
    // see table_runique/eihwaz_groups.rs::create_eihwaz_groups_table, no #[cfg] on it.
    #[sea_orm(primary_key)]
    pub id: i32,
    pub name: String,
    pub is_staff: bool,
    pub manager_id: Pk,
    pub taken_back_by: Option<Pk>,
    pub is_active: bool,
}

/// SeaORM relations for `eihwaz_groups`.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    /// Memberships of this group in the `eihwaz_users_groups` junction table.
    #[sea_orm(has_many = "super::user_groups::Entity")]
    UsersGroups,
    /// The account answering for the group; can't be deleted while it does.
    #[sea_orm(
        belongs_to = "crate::auth::user::Entity",
        from = "Column::ManagerId",
        to = "crate::auth::user::Column::Id",
        on_delete = "Restrict"
    )]
    Manager,
    #[sea_orm(
        belongs_to = "crate::auth::user::Entity",
        from = "Column::TakenBackBy",
        to = "crate::auth::user::Column::Id",
        on_delete = "SetNull"
    )]
    TakenBackBy,
}

impl Related<super::user_groups::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::UsersGroups.def()
    }
}
impl Related<crate::auth::user::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Manager.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

/// The `eihwaz_groups` table as the migration creates it, for the admin's
/// form and its boot checks.
pub fn schema() -> &'static ModelSchema {
    static SCHEMA: std::sync::LazyLock<ModelSchema> = std::sync::LazyLock::new(|| {
        use crate::schema::ColumnDef;
        // The manager is an account: its column is typed like the accounts' key.
        #[cfg(feature = "pk-uuid")]
        let account = |name: &str| ColumnDef::new(name).uuid();
        #[cfg(feature = "pk-string")]
        let account = |name: &str| ColumnDef::new(name).string();
        #[cfg(feature = "big-pk")]
        let account = |name: &str| ColumnDef::new(name).big_integer();
        #[cfg(not(any(feature = "big-pk", feature = "pk-uuid", feature = "pk-string")))]
        let account = |name: &str| ColumnDef::new(name).integer();
        ModelSchema::new("EihwazGroups")
            .table_name("eihwaz_groups")
            .primary_key(PrimaryKeyDef::new("id").i32().auto_increment())
            .column(ColumnDef::new("name").string().required().unique())
            .column(
                // NOT NULL by default; `required` would make the box "must be checked".
                ColumnDef::new("is_staff").boolean().default(false.into()),
            )
            .column(ColumnDef::new("is_active").boolean().default(true.into()))
            .column(account("manager_id").required())
            .column(account("taken_back_by").nullable())
            .build()
            .unwrap()
    });
    &SCHEMA
}
