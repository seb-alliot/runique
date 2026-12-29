//! SeaORM entity `eihwaz_users_groups`: user ↔ group junction table.
use sea_orm::entity::prelude::*;

use crate::schema::pk_type::Pk;

/// SeaORM model for `eihwaz_users_groups`, the user-to-group junction table
/// (composite primary key `(user_id, group_id)`). Read on every admin
/// request (`load_user_groups`), so a change applies to the next one.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, serde::Serialize, serde::Deserialize)]
#[sea_orm(table_name = "eihwaz_users_groups")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub user_id: Pk,
    // Always INTEGER, whatever `Pk` is — see group.rs::Model::id.
    #[sea_orm(primary_key)]
    pub group_id: i32,
}

/// SeaORM relations for `eihwaz_users_groups`.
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
        from = "Column::GroupId",
        to = "super::group::Column::Id",
        on_delete = "Cascade"
    )]
    Group,
}

impl Related<crate::auth::user::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::User.def()
    }
}

impl Related<super::group::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Group.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
