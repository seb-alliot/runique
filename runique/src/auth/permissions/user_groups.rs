//! SeaORM entity `eihwaz_users_groupes`: user ↔ group junction table.
use sea_orm::entity::prelude::*;

use crate::schema::pk_type::Pk;

/// SeaORM model for `eihwaz_users_groupes`, the user-to-group junction table
/// (composite primary key `(user_id, groupe_id)`). Read on every admin
/// request (`pull_groupes_db`), so a change applies to the next one.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, serde::Serialize, serde::Deserialize)]
#[sea_orm(table_name = "eihwaz_users_groupes")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub user_id: Pk,
    // Always INTEGER, whatever `Pk` is — see groupe.rs::Model::id.
    #[sea_orm(primary_key)]
    pub groupe_id: i32,
}

/// SeaORM relations for `eihwaz_users_groupes`.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    /// The member user; deleting the user cascades to this membership row.
    #[sea_orm(
        belongs_to = "crate::auth::user::Entity",
        from = "Column::UserId",
        to = "crate::auth::user::Column::Id",
        on_delete = "Cascade"
    )]
    User,
    /// The group this membership grants; deleting the group cascades here too.
    #[sea_orm(
        belongs_to = "super::group::Entity",
        from = "Column::GroupeId",
        to = "super::group::Column::Id",
        on_delete = "Cascade"
    )]
    Groupe,
}

impl Related<crate::auth::user::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::User.def()
    }
}

impl Related<super::group::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Groupe.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
