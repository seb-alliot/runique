//! Table `eihwaz_rights`: the rights of a group or of an admin
//! account, on a whole table (`column_name = ""`) or on one of its columns.
use sea_orm::entity::prelude::*;

use crate::schema::pk_type::Pk;

/// SeaORM model for `eihwaz_rights`. Exactly one of `group_id` /
/// `user_id` is set (CHECK). A column row only carries read/create/update
/// (CHECK). Read on every admin request, so a change applies to the next one.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, serde::Serialize)]
#[sea_orm(table_name = "eihwaz_rights")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    // Always INTEGER, whatever `Pk` is — see group.rs::Model::id.
    pub group_id: Option<i32>,
    pub user_id: Option<Pk>,
    pub resource_key: String,
    pub column_name: String,
    pub can_create: bool,
    pub can_read: bool,
    pub can_read_own: bool,
    pub can_update: bool,
    pub can_update_own: bool,
    pub can_delete: bool,
    pub can_delete_own: bool,
}

/// SeaORM relations for `eihwaz_rights`.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    /// The group holding the row; deleting the group cascades to its rows.
    #[sea_orm(
        belongs_to = "super::group::Entity",
        from = "Column::GroupId",
        to = "super::group::Column::Id",
        on_delete = "Cascade"
    )]
    Group,
    /// The admin account holding the row; deleting the account cascades too.
    #[sea_orm(
        belongs_to = "crate::auth::user::Entity",
        from = "Column::UserId",
        to = "crate::auth::user::Column::Id",
        on_delete = "Cascade"
    )]
    User,
}

impl Related<super::group::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Group.def()
    }
}

impl Related<crate::auth::user::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::User.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
