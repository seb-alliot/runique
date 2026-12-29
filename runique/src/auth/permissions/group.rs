//! SeaORM entity `eihwaz_groupes`: admin permission groups.
use sea_orm::entity::prelude::*;

use crate::schema::{ModelSchema, PrimaryKeyDef, pk_type::Pk};

/// SeaORM model for `eihwaz_groupes`: a named permission group, linked to
/// users via `users_groupes` and to resource permissions via `groupes_droits`.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, serde::Serialize, serde::Deserialize)]
#[sea_orm(table_name = "eihwaz_groupes")]
pub struct Model {
    // `eihwaz_groupes.id` is always INTEGER, whatever `Pk` is (big-pk/pk-uuid) —
    // see table_runique/eihwaz_groupes.rs::create_eihwaz_groupes_table, no #[cfg] on it.
    #[sea_orm(primary_key)]
    pub id: i32,
    pub nom: String,
    pub is_staff: bool,
    pub responsable_id: Pk,
    pub repris_par: Option<Pk>,
    pub is_active: bool,
}

/// SeaORM relations for `eihwaz_groupes`.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    /// Memberships of this group in the `eihwaz_users_groupes` junction table.
    #[sea_orm(has_many = "super::user_groups::Entity")]
    UsersGroupes,
    /// The account answering for the group; can't be deleted while it does.
    #[sea_orm(
        belongs_to = "crate::auth::user::Entity",
        from = "Column::ResponsableId",
        to = "crate::auth::user::Column::Id",
        on_delete = "Restrict"
    )]
    Responsable,
    #[sea_orm(
        belongs_to = "crate::auth::user::Entity",
        from = "Column::ReprisPar",
        to = "crate::auth::user::Column::Id",
        on_delete = "SetNull"
    )]
    ReprisPar,
}

impl Related<super::user_groups::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::UsersGroupes.def()
    }
}
impl Related<crate::auth::user::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Responsable.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

/// The `eihwaz_groupes` table as the migration creates it, for the admin's
/// form and its boot checks.
pub fn schema() -> ModelSchema {
    use crate::schema::ColumnDef;
    // The responsable is an account: its column is typed like the accounts' key.
    #[cfg(feature = "pk-uuid")]
    let account = |name: &str| ColumnDef::new(name).uuid();
    #[cfg(feature = "pk-string")]
    let account = |name: &str| ColumnDef::new(name).string();
    #[cfg(feature = "big-pk")]
    let account = |name: &str| ColumnDef::new(name).big_integer();
    #[cfg(not(any(feature = "big-pk", feature = "pk-uuid", feature = "pk-string")))]
    let account = |name: &str| ColumnDef::new(name).integer();
    ModelSchema::new("EihwazGroupes")
        .table_name("eihwaz_groupes")
        .primary_key(PrimaryKeyDef::new("id").i32().auto_increment())
        .column(ColumnDef::new("nom").string().required().unique())
        .column(
            // NOT NULL by default; `required` would make the box "must be checked".
            ColumnDef::new("is_staff").boolean().default(false.into()),
        )
        .column(ColumnDef::new("is_active").boolean().default(true.into()))
        .column(account("responsable_id").required())
        .column(account("repris_par").nullable())
        .build()
        .unwrap()
}
