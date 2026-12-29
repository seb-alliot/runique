//! The accounts table (`eihwaz_users`), as the commands read it.
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "eihwaz_users")]
pub struct Model {
    // The key has the type of the project (`i32`, `i64` or a UUID), which
    // the command reads from the project's `Cargo.toml`. It is never
    // decoded through this model: the commands read it as text.
    #[sea_orm(primary_key)]
    pub id: i32,
    pub username: String,
    pub email: String,
    pub password: String,
    pub is_active: bool,
    pub is_dirigeant: bool,
    pub is_admin: bool,
    pub is_superuser: bool,
    pub created_at: Option<chrono::NaiveDateTime>,
    pub updated_at: Option<chrono::NaiveDateTime>,
    pub activated_at: Option<chrono::NaiveDateTime>,
    pub session_version: i32,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
