//! Who acts, on what: the accounts, the groups, the notes, and the rights
//! written for them.
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, IdenStatic, IntoActiveModel, Iterable, QueryFilter,
    QueryOrder, Set,
};

use super::expected::{Row, has};
use crate::{
    aliases::ADb,
    auth::{
        gate::test_support::fixtures::{account, pk},
        history,
        model_meta::ModelMeta,
        permissions::{
            ColumnRight, Permission, group, group_rights, load_rights, rank::Rank, rights::Crud,
            user_groups,
        },
        user::{self, current_user::CurrentUser},
    },
    forms::{
        data::save::row_param,
        fields::{BooleanField, TextField},
        form::{Forms, SaveMode},
    },
};

/// `title` and `body` can be left empty: a create is judged on its rights,
/// never on a missing value. `secret` is ticked everywhere and must stay out.
pub(super) mod note {
    use sea_orm::entity::prelude::*;

    use crate::schema::pk_type::Pk;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "rights_notes")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub owner_id: Option<Pk>,
        pub title: Option<String>,
        pub body: Option<String>,
        pub secret: Option<String>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

#[derive(serde::Serialize, Debug, Clone)]
#[serde(transparent)]
pub struct NoteForm {
    form: Forms,
}

impl crate::forms::traits::runique_form::FormAccess for NoteForm {
    fn register_fields(_form: &mut Forms) {}
    crate::impl_form_access!();
}

impl crate::forms::traits::runique_form::RuniqueForm for NoteForm {}

impl crate::forms::FormEntity for NoteForm {
    type Entity = note::Entity;
}

impl ModelMeta for note::Entity {
    const KEY: &'static str = "rights_notes";
    type Form = NoteForm;
    const OWNER: Option<note::Column> = Some(note::Column::OwnerId);
    const SECRET: &'static [note::Column] = &[note::Column::Secret];
    fn schema() -> &'static crate::schema::ModelSchema {
        static SCHEMA: std::sync::LazyLock<crate::schema::ModelSchema> =
            std::sync::LazyLock::new(|| {
                use crate::schema::{ColumnDef, ModelSchema, PrimaryKeyDef};
                ModelSchema::new("RightsNote")
                    .table_name("rights_notes")
                    .primary_key(PrimaryKeyDef::new("id").i32().auto_increment())
                    .column(ColumnDef::new("owner_id").integer().nullable())
                    .column(ColumnDef::new("title").text().nullable())
                    .column(ColumnDef::new("body").text().nullable())
                    .column(ColumnDef::new("secret").text().nullable())
                    .build()
                    .unwrap()
            });
        &SCHEMA
    }
}

pub(super) const NOTES: &str = note::Entity::KEY;

pub(super) const RANKS: [Rank; 4] = [Rank::Member, Rank::Admin, Rank::Director, Rank::Superuser];

/// The account of each rank that acts.
pub(super) const fn actor(rank: Rank) -> u8 {
    match rank {
        Rank::Member => 31,
        Rank::Admin => 33,
        Rank::Director => 32,
        Rank::Superuser => 30,
    }
}

/// An account that acts in no scenario: the owner of other people's rows.
pub(super) const STRANGER: u8 = 20;
/// A second director, who never leaves: the last one is protected by a rule
/// of its own.
pub(super) const SECOND_DIRECTOR: u8 = 34;
/// An admin whose grid holds everything.
pub(super) const FULL_ADMIN: u8 = 35;

/// Account `n`, written again with this rank.
pub(super) async fn put_account(db: &ADb, n: u8, rank: Rank, active: bool) {
    user::Entity::delete_by_id(pk(n)).exec(db).await.unwrap();
    let mut row = account(n, rank);
    row.is_active = active;
    row.activated_at = Some(chrono::Utc::now().naive_utc());
    row.into_active_model()
        .reset_all()
        .insert(db)
        .await
        .unwrap();
}

/// The acting accounts, the stranger, the second director and the full admin.
pub(super) async fn put_everyone(db: &ADb) {
    for rank in RANKS {
        put_account(db, actor(rank), rank, true).await;
    }
    put_account(db, STRANGER, Rank::Member, true).await;
    put_account(db, SECOND_DIRECTOR, Rank::Director, true).await;
    put_account(db, FULL_ADMIN, Rank::Admin, true).await;
    for key in [NOTES, user::Entity::KEY] {
        grant(
            db,
            Holder::Account(FULL_ADMIN),
            key,
            super::expected::ALL,
            &every_column(key),
        )
        .await;
    }
}

/// A staff group with this id, answered for by account `manager`.
pub(super) async fn put_group(db: &ADb, id: i32, manager: u8) {
    group::Entity::delete_by_id(id).exec(db).await.unwrap();
    group::ActiveModel {
        id: Set(id),
        name: Set(format!("g{id}")),
        is_staff: Set(true),
        manager_id: Set(pk(manager)),
        taken_back_by: Set(None),
        is_active: Set(true),
    }
    .insert(db)
    .await
    .unwrap();
}

pub(super) async fn join(db: &ADb, n: u8, group: i32) {
    user_groups::ActiveModel {
        user_id: Set(pk(n)),
        group_id: Set(group),
    }
    .insert(db)
    .await
    .unwrap();
}

/// Who holds rows of `eihwaz_rights`.
#[derive(Clone, Copy, Debug)]
pub(super) enum Holder {
    Account(u8),
    Group(i32),
}

impl Holder {
    fn rows(self) -> sea_orm::Condition {
        let mine = match self {
            Self::Account(n) => group_rights::Column::UserId.eq(pk(n)),
            Self::Group(id) => group_rights::Column::GroupId.eq(id),
        };
        sea_orm::Condition::all().add(mine)
    }
}

pub(super) fn column(name: &str, read: bool, create: bool, update: bool) -> ColumnRight {
    ColumnRight {
        column_name: name.into(),
        can_read: read,
        can_create: create,
        can_update: update,
    }
}

/// Every column of the table `key`, the key and the secrets included, with
/// every right.
pub(super) fn every_column(key: &str) -> Vec<ColumnRight> {
    fn of<E: EntityTrait>() -> Vec<ColumnRight> {
        E::Column::iter()
            .map(|c| column(c.as_str(), true, true, true))
            .collect()
    }
    if key == NOTES {
        of::<note::Entity>()
    } else if key == user::Entity::KEY {
        of::<user::Entity>()
    } else {
        of::<group::Entity>()
    }
}

/// `holder`'s rows on the table `key`, replaced with these rights.
pub(super) async fn grant(db: &ADb, holder: Holder, key: &str, table: u8, columns: &[ColumnRight]) {
    group_rights::Entity::delete_many()
        .filter(holder.rows())
        .filter(group_rights::Column::ResourceKey.eq(key))
        .exec(db)
        .await
        .unwrap();
    let (group_id, account) = match holder {
        Holder::Account(n) => (None, Some(n)),
        Holder::Group(id) => (Some(id), None),
    };
    let row = |name: &str, right: &dyn Fn(Crud) -> bool| group_rights::ActiveModel {
        group_id: Set(group_id),
        user_id: Set(account.map(pk)),
        resource_key: Set(key.to_string()),
        column_name: Set(name.to_string()),
        can_create: Set(right(Crud::Create)),
        can_read: Set(right(Crud::Read)),
        can_read_own: Set(right(Crud::ReadOwn)),
        can_update: Set(right(Crud::Update)),
        can_update_own: Set(right(Crud::UpdateOwn)),
        can_delete: Set(right(Crud::Delete)),
        can_delete_own: Set(right(Crud::DeleteOwn)),
        ..Default::default()
    };
    let mut rows = vec![row("", &|right| has(table, right))];
    rows.extend(columns.iter().map(|c| {
        row(&c.column_name, &|right| match right {
            Crud::Create => c.can_create,
            Crud::Read => c.can_read,
            Crud::Update => c.can_update,
            _ => false,
        })
    }));
    group_rights::Entity::insert_many(rows)
        .exec(db)
        .await
        .unwrap();
}

/// The table rights `holder` has stored on `key`, as a mask.
pub(super) async fn stored(db: &ADb, holder: Holder, key: &str) -> u8 {
    group_rights::Entity::find()
        .filter(holder.rows())
        .filter(group_rights::Column::ResourceKey.eq(key))
        .filter(group_rights::Column::ColumnName.eq(""))
        .one(db)
        .await
        .unwrap()
        .map_or(0, |row| {
            // Read flag by flag, not through the code under test.
            mask_where(|right| match right {
                Crud::Create => row.can_create,
                Crud::Read => row.can_read,
                Crud::ReadOwn => row.can_read_own,
                Crud::Update => row.can_update,
                Crud::UpdateOwn => row.can_update_own,
                Crud::Delete => row.can_delete,
                Crud::DeleteOwn => row.can_delete_own,
            })
        })
}

fn mask_where(ticked: impl Fn(Crud) -> bool) -> u8 {
    let rights: Vec<Crud> = Crud::ALL.into_iter().filter(|r| ticked(*r)).collect();
    super::expected::mask(&rights)
}

/// The table rights of a loaded permission, as a mask.
pub(super) fn loaded(permission: Option<&Permission>) -> u8 {
    permission.map_or(0, |p| mask_where(|right| p.crud.has(right)))
}

/// Account `n` as an admin request builds it.
pub(super) async fn signed_in(db: &ADb, n: u8) -> CurrentUser {
    let row = user::Entity::find_by_id(pk(n))
        .one(db)
        .await
        .unwrap()
        .unwrap();
    let mut user = CurrentUser {
        id: pk(n),
        rank: Rank::from(&row),
        username: row.username,
        groups: Vec::new(),
        rights: Vec::new(),
    };
    load_rights(&**db, &mut user).await;
    user
}

/// The rows start far above what a PostgreSQL sequence gives a created one.
pub(super) const FIRST: i32 = 1_000_001;
/// The note of the account that acts, the stranger's, nobody's, and none.
pub(super) const ROWS: [(i32, Row); 4] = [
    (FIRST, Row::Own),
    (FIRST + 1, Row::Another),
    (FIRST + 2, Row::WithoutOwner),
    (FIRST + 3, Row::Missing),
];

/// The three notes as every operation finds them, the first one `owner`'s.
pub(super) async fn put_notes(db: &ADb, owner: u8) -> Vec<note::Model> {
    note::Entity::delete_many().exec(db).await.unwrap();
    let rows: Vec<note::Model> = [
        (FIRST, Some(owner)),
        (FIRST + 1, Some(STRANGER)),
        (FIRST + 2, None),
    ]
    .into_iter()
    .map(|(id, owner)| note::Model {
        id,
        owner_id: owner.map(pk),
        title: Some(format!("title {id}")),
        body: Some(format!("body {id}")),
        secret: Some("kept".into()),
    })
    .collect();
    let models = rows
        .iter()
        .cloned()
        .map(|row| row.into_active_model().reset_all());
    note::Entity::insert_many(models).exec(db).await.unwrap();
    rows
}

pub(super) async fn notes(db: &ADb) -> Vec<note::Model> {
    note::Entity::find()
        .order_by_asc(note::Column::Id)
        .all(db)
        .await
        .unwrap()
}

/// The history's actions, oldest first, the table emptied.
pub(super) async fn take_history(db: &ADb) -> Vec<String> {
    let rows = history::Entity::find()
        .order_by_asc(history::Column::Id)
        .all(db)
        .await
        .unwrap();
    if !rows.is_empty() {
        history::Entity::delete_many().exec(db).await.unwrap();
    }
    rows.into_iter().map(|row| row.action).collect()
}

/// A form of `E` sent by `user` with these values, on the row `target`.
pub(super) fn sent<E: EntityTrait>(
    user: &CurrentUser,
    target: Option<&str>,
    values: &[(&str, &str)],
) -> Forms {
    let mut form = Forms::new("");
    for (name, _) in values {
        if name.ends_with("_id") {
            #[cfg(feature = "pk-uuid")]
            form.field(&crate::forms::fields::UUIDField::new(name));
            #[cfg(not(feature = "pk-uuid"))]
            form.field(&crate::forms::fields::NumericField::integer(name));
        } else if name.starts_with("is_") {
            form.field(&BooleanField::new(name));
        } else {
            form.field(&TextField::text(name));
        }
    }
    crate::auth::gate::write::change::type_fields::<E>(&mut form);
    form.save_mode = SaveMode::Gated {
        user: user.clone().into(),
    };
    if let Some(key) = target {
        form.set_name("row");
        form.path_params
            .insert(row_param("row", "id"), key.to_string());
    }
    for (name, value) in values {
        form.add_value(name, value);
    }
    form
}
