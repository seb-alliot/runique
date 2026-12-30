use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, QueryOrder, Schema, Set};

use super::*;
use sea_orm::ActiveModelTrait;

#[cfg(feature = "admin")]
use crate::auth::gate::{
    GateError,
    write::bulk::{BulkChange, bulk_as},
};
#[cfg(not(feature = "pk-uuid"))]
use crate::forms::fields::NumericField;
#[cfg(feature = "pk-uuid")]
use crate::forms::fields::UUIDField;
use crate::{
    auth::{
        gate::test_support::fixtures::{db, note, pk, staff},
        permissions::{ColumnRight, rank::Rank},
        user::current_user::CurrentUser,
    },
    forms::fields::TextField,
    schema::pk_type::Pk,
};

/// `save_tickets`: a NOT NULL `title` without default, a NOT NULL `level`
/// with one, and three columns the schema exempts from "required"
/// (`auto_now`, `auto_now_update`, ignored). Its `before_save` stamps
/// `stamp` on an update, like an `auto_now_update` column.
mod ticket {
    use sea_orm::{ConnectionTrait, DbErr, entity::prelude::*};

    use crate::schema::pk_type::Pk;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "save_tickets")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub owner_id: Option<Pk>,
        pub title: String,
        pub body: Option<String>,
        #[sea_orm(default_value = 0)]
        pub level: i32,
        pub stamp: Option<String>,
        pub made: Option<String>,
        pub edited: Option<String>,
        pub hidden: Option<String>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    #[async_trait::async_trait]
    impl ActiveModelBehavior for ActiveModel {
        async fn before_save<C>(mut self, _db: &C, insert: bool) -> Result<Self, DbErr>
        where
            C: ConnectionTrait,
        {
            if !insert {
                self.stamp = sea_orm::ActiveValue::Set(Some("stamped".to_string()));
            }
            Ok(self)
        }
    }
}

#[derive(serde::Serialize, Debug, Clone)]
#[serde(transparent)]
pub struct TicketForm {
    form: Forms,
}

impl crate::forms::traits::runique_form::FormAccess for TicketForm {
    fn register_fields(_form: &mut Forms) {}
    crate::impl_form_access!();
}

impl crate::forms::traits::runique_form::RuniqueForm for TicketForm {}

impl crate::forms::FormEntity for TicketForm {
    type Entity = ticket::Entity;
}

/// A form with no field for each other test model: `ModelMeta` ties
/// every model to its own form.
macro_rules! bare_form {
    ($form:ident, $entity:ty) => {
        #[derive(serde::Serialize, Debug, Clone)]
        #[serde(transparent)]
        pub struct $form {
            form: Forms,
        }

        impl crate::forms::traits::runique_form::FormAccess for $form {
            fn register_fields(_form: &mut Forms) {}
            crate::impl_form_access!();
        }

        impl crate::forms::traits::runique_form::RuniqueForm for $form {}

        impl crate::forms::FormEntity for $form {
            type Entity = $entity;
        }
    };
}

impl ModelMeta for ticket::Entity {
    const KEY: &'static str = "tickets";
    type Form = TicketForm;
    const OWNER: Option<ticket::Column> = Some(ticket::Column::OwnerId);
    fn schema() -> &'static crate::schema::ModelSchema {
        static SCHEMA: std::sync::LazyLock<crate::schema::ModelSchema> =
            std::sync::LazyLock::new(|| {
                use crate::schema::{ColumnDef, ModelSchema, PrimaryKeyDef};
                ModelSchema::new("Ticket")
                    .table_name("save_tickets")
                    .primary_key(PrimaryKeyDef::new("id").i32().auto_increment())
                    .column(ColumnDef::new("owner_id").integer().nullable())
                    .column(ColumnDef::new("title").text())
                    .column(ColumnDef::new("body").text().nullable())
                    .column(
                        ColumnDef::new("level")
                            .integer()
                            .default(sea_orm::Value::Int(Some(0))),
                    )
                    .column(ColumnDef::new("stamp").text().nullable())
                    .column(ColumnDef::new("made").text().auto_now())
                    .column(ColumnDef::new("edited").text().auto_now_update())
                    .column(ColumnDef::new("hidden").text().ignore())
                    .build()
                    .unwrap()
            });
        &SCHEMA
    }
}

/// Tickets: 1 owned by `pk(10)` titled "one", 2 owned by `pk(20)` titled "two".
async fn setup() -> ADb {
    let db = db().await;
    let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
    db.execute(&schema.create_table_from_entity(ticket::Entity))
        .await
        .unwrap();
    for (id, owner, title) in [(1, pk(10), "one"), (2, pk(20), "two")] {
        ticket::ActiveModel {
            id: Set(id),
            owner_id: Set(Some(owner)),
            title: Set(title.into()),
            ..Default::default()
        }
        .insert(&db)
        .await
        .unwrap();
    }
    db
}

fn all_columns<C: ColumnTrait>() -> Vec<ColumnRight> {
    C::iter()
        .map(|c| ColumnRight {
            column_name: sea_orm::IdenStatic::as_str(&c).into(),
            can_read: true,
            can_create: true,
            can_update: true,
        })
        .collect()
}

/// A member whose only group grants `rights` on `tickets`, every column ticked.
/// Order: create, read, read_own, update, delete, update_own, delete_own.
fn member(id: Pk, rights: [bool; 7]) -> CurrentUser {
    let mut user = staff(id, "tickets", rights);
    user.groups[0].permissions[0].columns = all_columns::<ticket::Column>();
    user
}

fn ranked(mut user: CurrentUser, rank: Rank) -> CurrentUser {
    user.rank = rank;
    user.rights = user.groups[0].permissions.clone();
    user
}

fn only_columns(mut user: CurrentUser, ticks: &[(&str, bool, bool)]) -> CurrentUser {
    user.groups[0].permissions[0].columns = ticks
        .iter()
        .map(|(name, create, update)| ColumnRight {
            column_name: (*name).into(),
            can_read: true,
            can_create: *create,
            can_update: *update,
        })
        .collect();
    user
}

const CREATE: [bool; 7] = [true, false, false, false, false, false, false];
const UPDATE: [bool; 7] = [false, false, false, true, false, false, false];
const UPDATE_OWN: [bool; 7] = [false, false, false, false, false, true, false];
const DELETE: [bool; 7] = [false, false, false, false, true, false, false];
const DELETE_OWN: [bool; 7] = [false, false, false, false, false, false, true];
const NOTHING: [bool; 7] = [false; 7];
const EVERYTHING: [bool; 7] = [true, true, true, true, true, true, true];

fn register(form: &mut Forms, name: &str) {
    if name == "owner_id" {
        #[cfg(feature = "pk-uuid")]
        form.field(&UUIDField::new(name));
        #[cfg(not(feature = "pk-uuid"))]
        form.field(&NumericField::integer(name));
    } else {
        form.field(&TextField::text(name));
    }
}

/// A form with one field per name in `values`, typed like `E`'s columns.
fn form_for<E: EntityTrait>(
    user: Option<CurrentUser>,
    target: Option<&str>,
    values: &[(&str, &str)],
) -> Forms {
    let mut form = Forms::new("");
    for (name, _) in values {
        register(&mut form, name);
    }
    for column in E::Column::iter() {
        if let Some(field) = form.field_mut(sea_orm::IdenStatic::as_str(&column)) {
            field.apply_column_type(column.def().get_column_type());
        }
    }
    form.save_mode = match user {
        Some(user) => SaveMode::Gated { user: user.into() },
        None => SaveMode::Open,
    };
    if let Some(key) = target {
        form.set_name("row");
        form.path_params.insert(
            crate::forms::data::save::row_param("row", "id"),
            key.to_string(),
        );
    }
    for (name, value) in values {
        form.add_value(name, value);
    }
    form
}

fn gated(user: &CurrentUser, target: Option<&str>, values: &[(&str, &str)]) -> Forms {
    form_for::<ticket::Entity>(Some(user.clone()), target, values)
}

async fn run(form: &mut Forms, action: SaveAction, db: &ADb) -> Result<(), WriteError> {
    save_as::<ticket::Entity>(form, action, db).await
}

async fn tickets(db: &ADb) -> Vec<ticket::Model> {
    ticket::Entity::find()
        .order_by_asc(ticket::Column::Id)
        .all(&**db)
        .await
        .unwrap()
}

async fn ticket_of(db: &ADb, id: i32) -> Option<ticket::Model> {
    ticket::Entity::find_by_id(id).one(&**db).await.unwrap()
}

fn refusal_message() -> String {
    Refusal::new(RefusalReason::NoRight).message()
}

fn assert_refused(result: Result<(), impl Into<WriteError>>) {
    match result.map_err(Into::into) {
        Err(WriteError::Refused(refusal)) => assert_eq!(refusal.message(), refusal_message()),
        other => panic!("expected the gate's refusal, got {other:?}"),
    }
}

fn assert_fields_refused(result: Result<(), WriteError>) {
    match result {
        Err(WriteError::Fields) => {}
        other => panic!("expected the fields' refusal, got {other:?}"),
    }
}

// --- the form must be gated ---

#[tokio::test]
async fn an_open_form_is_refused_on_every_context_and_writes_nothing() {
    let db = setup().await;
    let before = tickets(&db).await;
    let mut form = form_for::<ticket::Entity>(None, None, &[("title", "x")]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    let mut form = form_for::<ticket::Entity>(None, Some("1"), &[("title", "x")]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    let mut form = form_for::<ticket::Entity>(None, Some("1"), &[]);
    assert_refused(run(&mut form, SaveAction::Delete, &db).await);
    assert_eq!(tickets(&db).await, before);
}

// --- create ---

#[tokio::test]
async fn a_create_writes_the_row_and_the_column_defaults_apply() {
    let db = setup().await;
    let creator = member(pk(10), CREATE);
    let mut form = gated(&creator, None, &[("title", "fresh"), ("body", "text")]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    let rows = tickets(&db).await;
    assert_eq!(rows.len(), 3);
    let row = &rows[2];
    assert_eq!(row.title, "fresh");
    assert_eq!(row.body.as_deref(), Some("text"));
    assert_eq!(row.owner_id, Some(pk(10)));
    assert_eq!(row.level, 0, "the column default, not a required error");
    assert_eq!(row.stamp, None, "an insert is not an update");
}

#[tokio::test]
async fn the_creator_owns_the_row_whatever_the_form_sends() {
    let db = setup().await;
    let creator = member(pk(10), CREATE);
    let forged = pk(20).to_string();
    let mut form = gated(&creator, None, &[("title", "t"), ("owner_id", &forged)]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    assert_eq!(tickets(&db).await[2].owner_id, Some(pk(10)));
}

#[tokio::test]
async fn the_creator_owns_the_row_when_the_form_has_no_owner_field() {
    let db = setup().await;
    let creator = member(pk(10), CREATE);
    let mut form = gated(&creator, None, &[("title", "t")]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    assert_eq!(tickets(&db).await[2].owner_id, Some(pk(10)));
}

#[tokio::test]
async fn the_owner_is_imposed_even_when_its_column_is_not_ticked() {
    let db = setup().await;
    let creator = only_columns(member(pk(10), CREATE), &[("title", true, true)]);
    let forged = pk(20).to_string();
    let mut form = gated(&creator, None, &[("title", "t"), ("owner_id", &forged)]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    assert_eq!(tickets(&db).await[2].owner_id, Some(pk(10)));
}

#[tokio::test]
async fn a_create_without_the_create_right_is_refused_and_writes_nothing() {
    let db = setup().await;
    for rights in [NOTHING, UPDATE, UPDATE_OWN, DELETE] {
        let user = member(pk(10), rights);
        let mut form = gated(&user, None, &[("title", "t")]);
        assert_refused(run(&mut form, SaveAction::Save, &db).await);
    }
    assert_eq!(tickets(&db).await.len(), 2);
}

#[tokio::test]
async fn a_missing_required_column_is_put_on_its_field_and_nothing_is_written() {
    let db = setup().await;
    let creator = member(pk(10), CREATE);
    let mut form = gated(&creator, None, &[("title", ""), ("body", "b")]);
    assert_fields_refused(run(&mut form, SaveAction::Save, &db).await);
    let expected = t(runique_i18n::keys::framework::forms::error::REQUIRED).into_owned();
    assert_eq!(form.fields().get("title").unwrap().error(), Some(&expected));
    assert_eq!(form.fields().get("body").unwrap().error(), None);
    assert_eq!(tickets(&db).await.len(), 2);
}

#[tokio::test]
async fn a_required_column_without_a_field_is_refused_too() {
    let db = setup().await;
    let creator = member(pk(10), CREATE);
    let mut form = gated(&creator, None, &[("body", "b")]);
    assert_fields_refused(run(&mut form, SaveAction::Save, &db).await);
    assert_eq!(tickets(&db).await.len(), 2);
}

#[tokio::test]
async fn a_required_column_the_rights_do_not_tick_is_missing_not_written() {
    let db = setup().await;
    let creator = only_columns(member(pk(10), CREATE), &[("body", true, true)]);
    let mut form = gated(&creator, None, &[("title", "forged"), ("body", "b")]);
    assert_fields_refused(run(&mut form, SaveAction::Save, &db).await);
    assert_eq!(tickets(&db).await.len(), 2);
}

#[tokio::test]
async fn the_exempt_columns_are_not_reported_as_required() {
    let db = setup().await;
    let creator = member(pk(10), CREATE);
    // Only `title` is declared: `level` (default), `body` (nullable),
    // `made`, `edited`, `hidden` (exempt) stay unset and the insert goes.
    let mut form = gated(&creator, None, &[("title", "t")]);
    assert!(run(&mut form, SaveAction::Save, &db).await.is_ok());
    assert_eq!(tickets(&db).await.len(), 3);
}

#[tokio::test]
async fn an_unreadable_value_on_create_is_put_on_its_field_and_nothing_is_written() {
    let db = setup().await;
    let creator = member(pk(10), CREATE);
    let mut form = gated(&creator, None, &[("title", "t"), ("owner_id", "abc")]);
    assert_fields_refused(run(&mut form, SaveAction::Save, &db).await);
    assert!(form.fields().get("owner_id").unwrap().error().is_some());
    assert_eq!(form.fields().get("title").unwrap().error(), None);
    assert_eq!(tickets(&db).await.len(), 2);
}

// --- update ---

#[tokio::test]
async fn a_full_update_writes_the_columns_and_may_reassign_the_row() {
    let db = setup().await;
    let editor = member(pk(10), UPDATE);
    let to = pk(30).to_string();
    let mut form = gated(
        &editor,
        Some("2"),
        &[("title", "renamed"), ("body", "b"), ("owner_id", &to)],
    );
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    let row = ticket_of(&db, 2).await.unwrap();
    assert_eq!(row.title, "renamed");
    assert_eq!(row.body.as_deref(), Some("b"));
    assert_eq!(row.owner_id, Some(pk(30)), "the full right may reassign");
    assert_eq!(row.stamp.as_deref(), Some("stamped"), "before_save ran");
    assert_eq!(ticket_of(&db, 1).await.unwrap().title, "one");
}

#[tokio::test]
async fn the_full_right_beside_the_own_right_still_reassigns() {
    let db = setup().await;
    let editor = member(pk(10), [false, false, false, true, false, true, false]);
    let to = pk(30).to_string();
    let mut form = gated(&editor, Some("1"), &[("owner_id", &to)]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    assert_eq!(ticket_of(&db, 1).await.unwrap().owner_id, Some(pk(30)));
}

#[tokio::test]
async fn an_own_update_writes_the_columns_but_never_hands_the_row_over() {
    let db = setup().await;
    let owner = member(pk(10), UPDATE_OWN);
    let to = pk(20).to_string();
    let mut form = gated(&owner, Some("1"), &[("title", "mine"), ("owner_id", &to)]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    let row = ticket_of(&db, 1).await.unwrap();
    assert_eq!(row.title, "mine");
    assert_eq!(row.owner_id, Some(pk(10)), "the row stays the account's");
    assert_eq!(row.stamp.as_deref(), Some("stamped"));
}

#[tokio::test]
async fn an_own_update_sending_only_the_owner_changes_nothing_and_succeeds() {
    let db = setup().await;
    let owner = member(pk(10), UPDATE_OWN);
    let to = pk(20).to_string();
    let before = tickets(&db).await;
    let mut form = gated(&owner, Some("1"), &[("owner_id", &to)]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    assert_eq!(tickets(&db).await, before, "not even the stamp");
}

#[tokio::test]
async fn an_own_update_cannot_take_a_row_of_another() {
    let db = setup().await;
    let owner = member(pk(10), UPDATE_OWN);
    let mine = pk(10).to_string();
    let before = tickets(&db).await;
    let mut form = gated(
        &owner,
        Some("2"),
        &[("title", "taken"), ("owner_id", &mine)],
    );
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    assert_eq!(tickets(&db).await, before);
}

#[tokio::test]
async fn an_update_without_any_right_is_refused() {
    let db = setup().await;
    let before = tickets(&db).await;
    for rights in [NOTHING, CREATE, DELETE, DELETE_OWN] {
        let user = member(pk(10), rights);
        let mut form = gated(&user, Some("1"), &[("title", "x")]);
        assert_refused(run(&mut form, SaveAction::Save, &db).await);
    }
    assert_eq!(tickets(&db).await, before);
}

#[tokio::test]
async fn an_update_without_change_succeeds_and_writes_nothing() {
    let db = setup().await;
    let editor = member(pk(10), UPDATE);
    let before = tickets(&db).await;
    let mut form = gated(&editor, Some("1"), &[]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    assert_eq!(tickets(&db).await, before, "no stamp: nothing was written");
}

#[tokio::test]
async fn an_update_without_change_still_goes_through_the_gate() {
    let db = setup().await;
    let before = tickets(&db).await;
    let user = member(pk(10), NOTHING);
    let mut form = gated(&user, Some("1"), &[]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    let owner = member(pk(10), UPDATE_OWN);
    let mut form = gated(&owner, Some("2"), &[]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    assert_eq!(tickets(&db).await, before);
}

#[tokio::test]
async fn an_update_only_writes_the_columns_ticked_for_update() {
    let db = setup().await;
    let editor = only_columns(
        member(pk(10), UPDATE),
        &[("title", false, true), ("body", true, false)],
    );
    let to = pk(30).to_string();
    let mut form = gated(
        &editor,
        Some("1"),
        &[("title", "t"), ("body", "b"), ("owner_id", &to)],
    );
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    let row = ticket_of(&db, 1).await.unwrap();
    assert_eq!(row.title, "t");
    assert_eq!(row.body, None);
    assert_eq!(row.owner_id, Some(pk(10)));
}

#[tokio::test]
async fn an_update_never_writes_the_key_nor_a_missing_row() {
    let db = setup().await;
    let editor = member(pk(10), UPDATE);
    let before = tickets(&db).await;
    let mut form = gated(&editor, Some("99"), &[("title", "ghost")]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    assert_eq!(tickets(&db).await, before);

    let mut form = gated(&editor, Some("1"), &[("id", "2"), ("title", "t")]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    assert_eq!(ticket_of(&db, 1).await.unwrap().title, "t");
    assert_eq!(ticket_of(&db, 2).await.unwrap().title, "two");
}

#[tokio::test]
async fn an_unreadable_value_on_update_is_put_on_its_field_and_nothing_is_written() {
    let db = setup().await;
    let editor = member(pk(10), UPDATE);
    let before = tickets(&db).await;
    let mut form = gated(&editor, Some("1"), &[("title", "t"), ("owner_id", "abc")]);
    assert_fields_refused(run(&mut form, SaveAction::Save, &db).await);
    assert!(form.fields().get("owner_id").unwrap().error().is_some());
    assert_eq!(form.fields().get("title").unwrap().error(), None);
    assert_eq!(tickets(&db).await, before);
}

// --- delete ---

#[tokio::test]
async fn a_delete_removes_the_row_and_only_that_one() {
    let db = setup().await;
    let user = member(pk(10), DELETE);
    let mut form = gated(&user, Some("2"), &[]);
    run(&mut form, SaveAction::Delete, &db).await.unwrap();
    assert!(ticket_of(&db, 2).await.is_none());
    assert!(ticket_of(&db, 1).await.is_some());
}

#[tokio::test]
async fn an_own_delete_removes_the_row_of_the_account_and_keeps_another() {
    let db = setup().await;
    let user = member(pk(10), DELETE_OWN);
    let mut form = gated(&user, Some("2"), &[]);
    assert_refused(run(&mut form, SaveAction::Delete, &db).await);
    assert!(ticket_of(&db, 2).await.is_some(), "another's row kept");
    let mut form = gated(&user, Some("1"), &[]);
    run(&mut form, SaveAction::Delete, &db).await.unwrap();
    assert!(ticket_of(&db, 1).await.is_none());
}

#[tokio::test]
async fn a_delete_without_the_right_is_refused_and_keeps_the_rows() {
    let db = setup().await;
    let before = tickets(&db).await;
    for rights in [NOTHING, CREATE, UPDATE, UPDATE_OWN] {
        let user = member(pk(10), rights);
        let mut form = gated(&user, Some("1"), &[]);
        assert_refused(run(&mut form, SaveAction::Delete, &db).await);
    }
    assert_eq!(tickets(&db).await, before);
}

#[tokio::test]
async fn deleting_a_missing_row_is_refused() {
    let db = setup().await;
    let user = member(pk(10), DELETE);
    let mut form = gated(&user, Some("99"), &[]);
    assert_refused(run(&mut form, SaveAction::Delete, &db).await);
    assert_eq!(tickets(&db).await.len(), 2);
}

// --- the key ---

#[tokio::test]
async fn an_unreadable_target_is_refused_like_the_gate_and_writes_nothing() {
    let db = setup().await;
    let user = member(pk(10), EVERYTHING);
    let before = tickets(&db).await;
    for target in [
        "abc",
        "",
        "1x",
        "1/2",
        "../1",
        "1 OR 1=1",
        "99999999999",
        "-",
    ] {
        for action in [SaveAction::Save, SaveAction::Delete] {
            let mut form = gated(&user, Some(target), &[("title", "x")]);
            assert_refused(run(&mut form, action, &db).await);
        }
    }
    assert_eq!(tickets(&db).await, before);
}

#[tokio::test]
async fn a_very_long_target_is_refused() {
    let db = setup().await;
    let user = member(pk(10), EVERYTHING);
    let long = "9".repeat(10_000);
    let mut form = gated(&user, Some(&long), &[]);
    assert_refused(run(&mut form, SaveAction::Delete, &db).await);
    assert_eq!(tickets(&db).await.len(), 2);
}

#[tokio::test]
async fn a_delete_without_a_key_is_refused_and_writes_nothing() {
    let db = setup().await;
    let user = member(pk(10), EVERYTHING);
    let before = tickets(&db).await;
    let mut form = gated(&user, None, &[]);
    assert_refused(run(&mut form, SaveAction::Delete, &db).await);
    assert_eq!(tickets(&db).await, before);
}

// --- ranks ---

#[tokio::test]
async fn the_superuser_and_the_director_do_everything_without_a_group() {
    for (rank, id) in [(Rank::Superuser, 30), (Rank::Director, 32)] {
        let db = setup().await;
        let mut user = ranked(member(pk(id), NOTHING), rank);
        user.groups.clear();
        let to = pk(20).to_string();

        let mut form = gated(&user, None, &[("title", "t"), ("owner_id", &to)]);
        run(&mut form, SaveAction::Save, &db).await.unwrap();
        assert_eq!(tickets(&db).await[2].owner_id, Some(pk(id)));

        let mut form = gated(&user, Some("1"), &[("title", "t"), ("owner_id", &to)]);
        run(&mut form, SaveAction::Save, &db).await.unwrap();
        let row = ticket_of(&db, 1).await.unwrap();
        assert_eq!((row.title.as_str(), row.owner_id), ("t", Some(pk(20))));

        let mut form = gated(&user, Some("2"), &[]);
        run(&mut form, SaveAction::Delete, &db).await.unwrap();
        assert!(ticket_of(&db, 2).await.is_none());
    }
}

#[tokio::test]
async fn an_admin_writes_with_the_box_ticked_and_is_refused_without() {
    let db = setup().await;
    let before = tickets(&db).await;
    let without = ranked(member(pk(33), NOTHING), Rank::Admin);
    let mut form = gated(&without, None, &[("title", "t")]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    let mut form = gated(&without, Some("1"), &[("title", "t")]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    let mut form = gated(&without, Some("1"), &[]);
    assert_refused(run(&mut form, SaveAction::Delete, &db).await);
    assert_eq!(tickets(&db).await, before);

    let with = ranked(member(pk(33), EVERYTHING), Rank::Admin);
    let mut form = gated(&with, None, &[("title", "t")]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    let mut form = gated(&with, Some("1"), &[("title", "u")]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    let mut form = gated(&with, Some("2"), &[]);
    run(&mut form, SaveAction::Delete, &db).await.unwrap();
    let rows = tickets(&db).await;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].title, "u");
}

#[tokio::test]
async fn an_admin_rights_come_from_his_account_not_from_a_group() {
    let db = setup().await;
    let mut admin = ranked(member(pk(33), NOTHING), Rank::Admin);
    admin.groups[0].permissions[0].crud.can_create = true;
    let mut form = gated(&admin, None, &[("title", "t")]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    assert_eq!(tickets(&db).await.len(), 2);
}

#[tokio::test]
async fn a_member_of_a_group_granting_the_right_writes_and_one_without_is_refused() {
    let db = setup().await;
    let granted = member(pk(31), CREATE);
    let mut form = gated(&granted, None, &[("title", "t")]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    assert_eq!(tickets(&db).await[2].owner_id, Some(pk(31)));

    let mut other_key = member(pk(31), CREATE);
    other_key.groups[0].permissions[0].resource_key = "other".into();
    let mut form = gated(&other_key, None, &[("title", "t")]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);

    let mut no_group = member(pk(31), CREATE);
    no_group.groups.clear();
    let mut form = gated(&no_group, None, &[("title", "t")]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    assert_eq!(tickets(&db).await.len(), 3);
}

// --- an entity with the default behavior ---

#[tokio::test]
async fn an_entity_without_a_custom_before_save_is_written_as_sent() {
    let db = setup().await;
    let boss = ranked(staff(pk(32), "notes", NOTHING), Rank::Director);
    let to = pk(20).to_string();
    let mut form = form_for::<note::Entity>(Some(boss), Some("1"), &[("owner_id", &to)]);
    save_as::<note::Entity>(&mut form, SaveAction::Save, &db)
        .await
        .unwrap();
    let rows = note::Entity::find()
        .order_by_asc(note::Column::Id)
        .all(&*db)
        .await
        .unwrap();
    assert_eq!(rows[0].owner_id, Some(pk(20)));
    assert_eq!(rows[1].owner_id, Some(pk(20)));
    assert_eq!(rows[2].owner_id, None);
}

#[tokio::test]
async fn an_own_update_on_the_notes_cannot_give_the_row_away() {
    let db = setup().await;
    let owner = staff(pk(10), "notes", UPDATE_OWN);
    let to = pk(20).to_string();
    let mut form = form_for::<note::Entity>(Some(owner), Some("1"), &[("owner_id", &to)]);
    save_as::<note::Entity>(&mut form, SaveAction::Save, &db)
        .await
        .unwrap();
    let row = note::Entity::find_by_id(1)
        .one(&*db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.owner_id, Some(pk(10)));
}

// --- the trace: entities with a label, a secret, a token ---

/// `save_vaults`: `nick` is the LABEL, `hash` is SECRET, `api_token` holds
/// a sensitive name without being declared SECRET.
mod vault {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "save_vaults")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub name: String,
        pub nick: Option<String>,
        pub api_token: Option<String>,
        pub hash: Option<String>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

bare_form!(VaultForm, vault::Entity);

impl ModelMeta for vault::Entity {
    const KEY: &'static str = "vaults";
    type Form = VaultForm;
    const SECRET: &'static [vault::Column] = &[vault::Column::Hash];
    const LABEL: Option<vault::Column> = Some(vault::Column::Nick);
    fn schema() -> &'static crate::schema::ModelSchema {
        static SCHEMA: std::sync::LazyLock<crate::schema::ModelSchema> =
            std::sync::LazyLock::new(|| {
                use crate::schema::{ColumnDef, ModelSchema, PrimaryKeyDef};
                ModelSchema::new("Vault")
                    .table_name("save_vaults")
                    .primary_key(PrimaryKeyDef::new("id").i32().auto_increment())
                    .column(ColumnDef::new("name").text())
                    .column(ColumnDef::new("nick").text().nullable())
                    .column(ColumnDef::new("api_token").text().nullable())
                    .column(ColumnDef::new("hash").text().nullable())
                    .build()
                    .unwrap()
            });
        &SCHEMA
    }
}

/// `save_locked`: its LABEL is a SECRET column, which must never be shown.
mod locked {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "save_locked")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub hash: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

bare_form!(LockedForm, locked::Entity);

impl ModelMeta for locked::Entity {
    const KEY: &'static str = "locked";
    type Form = LockedForm;
    const SECRET: &'static [locked::Column] = &[locked::Column::Hash];
    const LABEL: Option<locked::Column> = Some(locked::Column::Hash);
    fn schema() -> &'static crate::schema::ModelSchema {
        static SCHEMA: std::sync::LazyLock<crate::schema::ModelSchema> =
            std::sync::LazyLock::new(|| {
                use crate::schema::{ColumnDef, ModelSchema, PrimaryKeyDef};
                ModelSchema::new("Locked")
                    .table_name("save_locked")
                    .primary_key(PrimaryKeyDef::new("id").i32().auto_increment())
                    .column(ColumnDef::new("hash").text())
                    .build()
                    .unwrap()
            });
        &SCHEMA
    }
}

/// Tickets of `setup()`, plus vaults 1 (nick "Al", token "tok-old",
/// hash "H1") and 2 (nothing optional set), and locked 1 (hash "S3CR3T").
async fn setup_vaults() -> ADb {
    let db = setup().await;
    let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
    db.execute(&schema.create_table_from_entity(vault::Entity))
        .await
        .unwrap();
    db.execute(&schema.create_table_from_entity(locked::Entity))
        .await
        .unwrap();
    vault::ActiveModel {
        id: Set(1),
        name: Set("alpha".into()),
        nick: Set(Some("Al".into())),
        api_token: Set(Some("tok-old".into())),
        hash: Set(Some("H1".into())),
    }
    .insert(&db)
    .await
    .unwrap();
    vault::ActiveModel {
        id: Set(2),
        name: Set("beta".into()),
        ..Default::default()
    }
    .insert(&db)
    .await
    .unwrap();
    locked::ActiveModel {
        id: Set(1),
        hash: Set("S3CR3T".into()),
    }
    .insert(&db)
    .await
    .unwrap();
    db
}

fn member_on<C: ColumnTrait>(id: Pk, key: &str, rights: [bool; 7]) -> CurrentUser {
    let mut user = staff(id, key, rights);
    user.groups[0].permissions[0].columns = all_columns::<C>();
    user
}

async fn run_on<E: ModelMeta>(
    user: &CurrentUser,
    target: Option<&str>,
    values: &[(&str, &str)],
    action: SaveAction,
    db: &ADb,
) -> Result<(), WriteError>
where
    E::Model: sea_orm::IntoActiveModel<E::ActiveModel>,
{
    let mut form = form_for::<E>(Some(user.clone()), target, values);
    save_as::<E>(&mut form, action, db).await
}

async fn history(db: &ADb) -> Vec<crate::auth::history::Model> {
    crate::auth::history::Entity::find()
        .order_by_asc(crate::auth::history::Column::Id)
        .all(&**db)
        .await
        .unwrap()
}

async fn vault_of(db: &ADb, id: i32) -> Option<vault::Model> {
    vault::Entity::find_by_id(id).one(&**db).await.unwrap()
}

/// Every field of a history row but its summary.
fn assert_trace(
    row: &crate::auth::history::Model,
    action: &str,
    resource_key: &str,
    object_pk: &str,
    object_repr: &str,
    user: &CurrentUser,
) {
    assert_eq!(row.action, action);
    assert_eq!(row.resource_key, resource_key);
    assert_eq!(row.object_pk, object_pk);
    assert_eq!(row.object_repr, object_repr);
    assert_eq!(row.user_id, user.id);
    assert_eq!(row.username, user.username);
    assert_eq!(row.batch_id, None);
}

// --- the assertion helpers must refuse what they should ---

#[test]
fn assert_refused_accepts_only_the_gates_refusal() {
    assert_refused(Err(Refusal::new(RefusalReason::NotFound)));
}

#[test]
#[should_panic(expected = "expected the gate's refusal")]
fn assert_refused_panics_on_success() {
    assert_refused(Ok::<_, WriteError>(()));
}

#[test]
#[should_panic]
fn assert_refused_panics_on_another_message() {
    assert_refused(Err(Refusal::new(RefusalReason::LinkedRecords)));
}

#[test]
#[should_panic(expected = "expected the gate's refusal")]
fn assert_refused_panics_on_a_database_failure() {
    assert_refused(Err(DbErr::Custom(refusal_message())));
}

#[test]
fn assert_fields_refused_accepts_only_the_fields_refusal() {
    assert_fields_refused(Err(WriteError::Fields));
}

#[test]
#[should_panic(expected = "expected the fields' refusal")]
fn assert_fields_refused_panics_on_success() {
    assert_fields_refused(Ok(()));
}

#[test]
#[should_panic]
fn assert_fields_refused_panics_on_another_message() {
    assert_fields_refused(Err(WriteError::NotFound));
}

fn trace_row(user: &CurrentUser) -> crate::auth::history::Model {
    crate::auth::history::Model {
        id: 1,
        resource_key: "tickets".into(),
        object_pk: "1".into(),
        object_repr: "one".into(),
        action: "update".into(),
        user_id: user.id,
        username: user.username.clone(),
        created_at: chrono::NaiveDateTime::default(),
        summary: None,
        batch_id: None,
    }
}

#[test]
fn assert_trace_accepts_a_matching_row() {
    let user = member(pk(10), NOTHING);
    assert_trace(&trace_row(&user), "update", "tickets", "1", "one", &user);
}

#[test]
#[should_panic]
fn assert_trace_panics_on_another_action() {
    let user = member(pk(10), NOTHING);
    assert_trace(&trace_row(&user), "delete", "tickets", "1", "one", &user);
}

fn summary_of(row: &crate::auth::history::Model) -> serde_json::Value {
    serde_json::from_str(row.summary.as_deref().expect("a summary")).unwrap()
}

// --- the trace: create ---

#[tokio::test]
async fn a_create_leaves_one_history_row_with_every_field() {
    let db = setup().await;
    let creator = member(pk(10), CREATE);
    let mut form = gated(&creator, None, &[("title", "fresh")]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    let rows = history(&db).await;
    assert_eq!(rows.len(), 1);
    let created = tickets(&db).await[2].id.to_string();
    assert_eq!(created, "3");
    assert_trace(&rows[0], "create", "tickets", &created, &created, &creator);
    assert_eq!(rows[0].summary, None, "a create has no diff");
}

#[tokio::test]
async fn a_create_is_known_by_its_label_or_by_its_key_when_the_label_is_null() {
    let db = setup_vaults().await;
    let creator = member_on::<vault::Column>(pk(10), "vaults", CREATE);
    run_on::<vault::Entity>(
        &creator,
        None,
        &[("name", "gamma"), ("nick", "Gam")],
        SaveAction::Save,
        &db,
    )
    .await
    .unwrap();
    run_on::<vault::Entity>(&creator, None, &[("name", "delta")], SaveAction::Save, &db)
        .await
        .unwrap();
    let rows = history(&db).await;
    assert_eq!(rows.len(), 2);
    assert_trace(&rows[0], "create", "vaults", "3", "Gam", &creator);
    assert_trace(&rows[1], "create", "vaults", "4", "4", &creator);
}

#[tokio::test]
async fn a_refused_create_leaves_no_history_and_no_row() {
    let db = setup().await;
    for rights in [NOTHING, UPDATE, UPDATE_OWN, DELETE] {
        let user = member(pk(10), rights);
        let mut form = gated(&user, None, &[("title", "t")]);
        assert_refused(run(&mut form, SaveAction::Save, &db).await);
    }
    let creator = member(pk(10), CREATE);
    let mut form = gated(&creator, None, &[("title", ""), ("body", "b")]);
    assert_fields_refused(run(&mut form, SaveAction::Save, &db).await);
    let mut form = gated(&creator, None, &[("body", "b")]);
    assert_fields_refused(run(&mut form, SaveAction::Save, &db).await);
    let mut form = gated(&creator, None, &[("title", "t"), ("owner_id", "abc")]);
    assert_fields_refused(run(&mut form, SaveAction::Save, &db).await);
    let mut form = form_for::<ticket::Entity>(None, None, &[("title", "t")]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    // A key makes it an update, which `CREATE` alone doesn't grant.
    let mut form = gated(&creator, Some("1"), &[("title", "t")]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    assert!(history(&db).await.is_empty());
    assert_eq!(tickets(&db).await.len(), 2);
}

#[tokio::test]
async fn the_database_net_on_a_create_leaves_no_history() {
    // `body` is nullable for the schema but NOT NULL in the table: the
    // insert fails after `missing_required` let it through.
    let db = setup().await;
    db.execute_unprepared("DROP TABLE save_tickets")
        .await
        .unwrap();
    db.execute_unprepared(
        "CREATE TABLE save_tickets (id INTEGER PRIMARY KEY AUTOINCREMENT, owner_id INTEGER, \
             title TEXT NOT NULL, body TEXT NOT NULL, level INTEGER NOT NULL DEFAULT 0, \
             stamp TEXT, made TEXT, edited TEXT, hidden TEXT)",
    )
    .await
    .unwrap();
    let creator = member(pk(10), CREATE);
    let mut form = gated(&creator, None, &[("title", "t")]);
    assert!(run(&mut form, SaveAction::Save, &db).await.is_err());
    assert!(history(&db).await.is_empty());
    assert!(tickets(&db).await.is_empty());
}

// --- the trace: update ---

#[tokio::test]
async fn an_update_traces_only_the_columns_that_really_changed() {
    let db = setup().await;
    let editor = member(pk(10), UPDATE);
    let same_owner = pk(10).to_string();
    let mut form = gated(
        &editor,
        Some("1"),
        &[
            ("title", "renamed"),
            ("body", "b"),
            ("owner_id", &same_owner),
        ],
    );
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    let rows = history(&db).await;
    assert_eq!(rows.len(), 1);
    assert_trace(&rows[0], "update", "tickets", "1", "1", &editor);
    assert_eq!(
        summary_of(&rows[0]),
        serde_json::json!({
            "title": { "old": "one", "new": "renamed" },
            "body": { "old": "null", "new": "b" },
        }),
        "owner_id sent back unchanged and the stamp are not in it"
    );
}

#[tokio::test]
async fn an_update_traces_a_reassigned_owner_with_old_and_new() {
    let db = setup().await;
    let editor = member(pk(10), UPDATE);
    let to = pk(30).to_string();
    let mut form = gated(&editor, Some("1"), &[("owner_id", &to)]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    let rows = history(&db).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(
        summary_of(&rows[0]),
        serde_json::json!({
            "owner_id": { "old": pk(10).to_string(), "new": to },
        })
    );
}

#[tokio::test]
async fn an_update_sending_the_current_values_traces_without_a_summary() {
    let db = setup().await;
    let editor = member(pk(10), UPDATE);
    let mut form = gated(&editor, Some("1"), &[("title", "one")]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    let rows = history(&db).await;
    assert_eq!(rows.len(), 1);
    assert_trace(&rows[0], "update", "tickets", "1", "1", &editor);
    assert_eq!(rows[0].summary, None);
    assert_eq!(
        ticket_of(&db, 1).await.unwrap().stamp.as_deref(),
        Some("stamped"),
        "the write itself still happened"
    );
}

#[tokio::test]
async fn an_update_without_change_traces_nothing() {
    let db = setup().await;
    let editor = member(pk(10), UPDATE);
    let mut form = gated(&editor, Some("1"), &[]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    let owner = member(pk(10), UPDATE_OWN);
    let to = pk(20).to_string();
    let mut form = gated(&owner, Some("1"), &[("owner_id", &to)]);
    run(&mut form, SaveAction::Save, &db).await.unwrap();
    assert!(history(&db).await.is_empty());
}

#[tokio::test]
async fn a_refused_update_leaves_no_history_and_no_change() {
    let db = setup().await;
    let before = tickets(&db).await;
    let owner = member(pk(10), UPDATE_OWN);
    let mut form = gated(&owner, Some("2"), &[("title", "taken")]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    for rights in [NOTHING, CREATE, DELETE, DELETE_OWN] {
        let user = member(pk(10), rights);
        let mut form = gated(&user, Some("1"), &[("title", "x")]);
        assert_refused(run(&mut form, SaveAction::Save, &db).await);
    }
    let editor = member(pk(10), UPDATE);
    let mut form = gated(&editor, Some("99"), &[("title", "ghost")]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    let mut form = gated(&editor, Some("abc"), &[("title", "x")]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    let mut form = gated(&editor, Some("1"), &[("title", "t"), ("owner_id", "abc")]);
    assert_fields_refused(run(&mut form, SaveAction::Save, &db).await);
    let mut form = form_for::<ticket::Entity>(None, Some("1"), &[("title", "x")]);
    assert_refused(run(&mut form, SaveAction::Save, &db).await);
    assert!(history(&db).await.is_empty());
    assert_eq!(tickets(&db).await, before);
}

#[tokio::test]
async fn a_sensitive_column_is_listed_masked_never_with_its_value() {
    let db = setup_vaults().await;
    let editor = member_on::<vault::Column>(pk(10), "vaults", UPDATE);
    run_on::<vault::Entity>(
        &editor,
        Some("1"),
        &[
            ("name", "alpha2"),
            ("api_token", "tok-new"),
            ("hash", "HACK"),
        ],
        SaveAction::Save,
        &db,
    )
    .await
    .unwrap();
    let rows = history(&db).await;
    assert_eq!(rows.len(), 1);
    let masked = crate::auth::history::REDACTED;
    assert_eq!(
        summary_of(&rows[0]),
        serde_json::json!({
            "name": { "old": "alpha", "new": "alpha2" },
            "api_token": { "old": masked, "new": masked },
        }),
        "the SECRET hash is never written, so never traced"
    );
    let raw = rows[0].summary.as_deref().unwrap();
    for leaked in ["tok-old", "tok-new", "H1", "HACK"] {
        assert!(!raw.contains(leaked), "{leaked} leaked in {raw}");
    }
    let row = vault_of(&db, 1).await.unwrap();
    assert_eq!(row.api_token.as_deref(), Some("tok-new"));
    assert_eq!(row.hash.as_deref(), Some("H1"));
}

#[tokio::test]
async fn an_update_is_known_by_its_old_label_and_the_new_one_is_in_the_summary() {
    let db = setup_vaults().await;
    let editor = member_on::<vault::Column>(pk(10), "vaults", UPDATE);
    run_on::<vault::Entity>(&editor, Some("1"), &[("nick", "Bo")], SaveAction::Save, &db)
        .await
        .unwrap();
    run_on::<vault::Entity>(
        &editor,
        Some("2"),
        &[("name", "beta2")],
        SaveAction::Save,
        &db,
    )
    .await
    .unwrap();
    let rows = history(&db).await;
    assert_eq!(rows.len(), 2);
    assert_trace(&rows[0], "update", "vaults", "1", "Al", &editor);
    assert_eq!(
        summary_of(&rows[0]),
        serde_json::json!({ "nick": { "old": "Al", "new": "Bo" } })
    );
    assert_trace(&rows[1], "update", "vaults", "2", "2", &editor);
}

// --- the trace: delete ---

#[tokio::test]
async fn a_delete_leaves_one_history_row_with_the_deleted_rows_label() {
    let db = setup_vaults().await;
    let user = member(pk(10), DELETE);
    let mut form = gated(&user, Some("2"), &[]);
    run(&mut form, SaveAction::Delete, &db).await.unwrap();
    let vaulter = member_on::<vault::Column>(pk(10), "vaults", DELETE);
    run_on::<vault::Entity>(&vaulter, Some("1"), &[], SaveAction::Delete, &db)
        .await
        .unwrap();
    let rows = history(&db).await;
    assert_eq!(rows.len(), 2);
    assert_trace(&rows[0], "delete", "tickets", "2", "2", &user);
    assert_eq!(rows[0].summary, None);
    assert_trace(&rows[1], "delete", "vaults", "1", "Al", &vaulter);
    assert_eq!(rows[1].summary, None);
    assert!(vault_of(&db, 1).await.is_none());
}

#[tokio::test]
async fn an_own_delete_is_traced_as_the_account_that_made_it() {
    let db = setup().await;
    let user = member(pk(10), DELETE_OWN);
    let mut form = gated(&user, Some("1"), &[]);
    run(&mut form, SaveAction::Delete, &db).await.unwrap();
    let rows = history(&db).await;
    assert_eq!(rows.len(), 1);
    assert_trace(&rows[0], "delete", "tickets", "1", "1", &user);
}

#[tokio::test]
async fn a_label_that_is_a_secret_column_is_replaced_by_the_key() {
    let db = setup_vaults().await;
    let user = member_on::<locked::Column>(pk(10), "locked", DELETE);
    run_on::<locked::Entity>(&user, Some("1"), &[], SaveAction::Delete, &db)
        .await
        .unwrap();
    let rows = history(&db).await;
    assert_eq!(rows.len(), 1);
    assert_trace(&rows[0], "delete", "locked", "1", "1", &user);
    assert!(!format!("{:?}", rows[0]).contains("S3CR3T"));
}

#[tokio::test]
async fn a_refused_delete_leaves_no_history_and_keeps_the_rows() {
    let db = setup().await;
    let before = tickets(&db).await;
    for rights in [NOTHING, CREATE, UPDATE, UPDATE_OWN] {
        let user = member(pk(10), rights);
        let mut form = gated(&user, Some("1"), &[]);
        assert_refused(run(&mut form, SaveAction::Delete, &db).await);
    }
    let own = member(pk(10), DELETE_OWN);
    let mut form = gated(&own, Some("2"), &[]);
    assert_refused(run(&mut form, SaveAction::Delete, &db).await);
    let user = member(pk(10), DELETE);
    let mut form = gated(&user, Some("99"), &[]);
    assert_refused(run(&mut form, SaveAction::Delete, &db).await);
    let mut form = gated(&user, Some("1/2"), &[]);
    assert_refused(run(&mut form, SaveAction::Delete, &db).await);
    let mut form = form_for::<ticket::Entity>(None, Some("1"), &[]);
    assert_refused(run(&mut form, SaveAction::Delete, &db).await);
    assert!(history(&db).await.is_empty());
    assert_eq!(tickets(&db).await, before);
}

// --- no write without its trace ---

#[tokio::test]
async fn a_create_whose_trace_fails_is_rolled_back() {
    let db = setup().await;
    db.execute_unprepared("DROP TABLE eihwaz_history")
        .await
        .unwrap();
    let creator = member(pk(10), CREATE);
    let mut form = gated(&creator, None, &[("title", "fresh")]);
    let result = run(&mut form, SaveAction::Save, &db).await;
    assert!(matches!(result, Err(WriteError::Db(_))), "{result:?}");
    assert_eq!(tickets(&db).await.len(), 2, "the row was not kept");
}

#[tokio::test]
async fn an_update_whose_trace_fails_is_rolled_back() {
    let db = setup().await;
    db.execute_unprepared("DROP TABLE eihwaz_history")
        .await
        .unwrap();
    let before = tickets(&db).await;
    let editor = member(pk(10), UPDATE);
    let mut form = gated(&editor, Some("1"), &[("title", "renamed")]);
    let result = run(&mut form, SaveAction::Save, &db).await;
    assert!(matches!(result, Err(WriteError::Db(_))), "{result:?}");
    assert_eq!(
        tickets(&db).await,
        before,
        "neither the title nor the stamp"
    );
}

#[tokio::test]
async fn a_delete_whose_trace_fails_is_rolled_back() {
    let db = setup().await;
    db.execute_unprepared("DROP TABLE eihwaz_history")
        .await
        .unwrap();
    let before = tickets(&db).await;
    let user = member(pk(10), DELETE);
    let mut form = gated(&user, Some("2"), &[]);
    let result = run(&mut form, SaveAction::Delete, &db).await;
    assert!(matches!(result, Err(WriteError::Db(_))), "{result:?}");
    assert_eq!(tickets(&db).await, before, "the row is still there");
}

#[test]
fn shown_gives_a_text_without_quotes_and_the_json_of_anything_else() {
    assert_eq!(shown(&Value::String(Some("abc".into()))), "abc");
    assert_eq!(
        shown(&Value::String(Some("a\"b".into()))),
        "a\"b",
        "the text itself, not its JSON escape"
    );
    assert_eq!(shown(&Value::String(Some(String::new()))), "");
    assert_eq!(shown(&Value::Int(Some(42))), "42");
    assert_eq!(shown(&Value::BigInt(Some(-7))), "-7");
    assert_eq!(shown(&Value::Bool(Some(true))), "true");
    assert_eq!(shown(&Value::Int(None)), "null");
    assert_eq!(shown(&Value::String(None)), "null");
}

/// The key of a row is read back from this text: a quote around its date
/// would name no row.
#[test]
fn shown_gives_a_date_or_a_time_without_the_quotes_of_sql() {
    let date = chrono::NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
    let time = chrono::NaiveTime::from_hms_opt(8, 30, 0).unwrap();
    for value in [
        Value::from(date),
        Value::from(time),
        Value::from(date.and_time(time)),
        Value::from(date.and_time(time).and_utc()),
    ] {
        let text = shown(&value);
        assert!(!text.contains('\''), "{text}");
    }
    assert_eq!(shown(&Value::from(date)), "2026-12-20");
    assert_eq!(shown(&Value::ChronoDate(None)), "null");
    assert_eq!(shown(&Value::from("'quoted'".to_string())), "'quoted'");
}

fn ticket_row(id: i32) -> ticket::Model {
    ticket::Model {
        id,
        owner_id: None,
        title: "t".into(),
        body: None,
        level: 0,
        stamp: None,
        made: None,
        edited: None,
        hidden: None,
    }
}

fn vault_row(id: i32, nick: Option<&str>) -> vault::Model {
    vault::Model {
        id,
        name: "n".into(),
        nick: nick.map(str::to_string),
        api_token: None,
        hash: None,
    }
}

#[test]
fn key_of_is_the_key_as_text() {
    assert_eq!(key_of::<ticket::Entity>(&ticket_row(7)), "7");
    assert_eq!(key_of::<ticket::Entity>(&ticket_row(0)), "0");
    assert_eq!(key_of::<vault::Entity>(&vault_row(123, None)), "123");
}

#[test]
fn label_of_is_the_label_column_and_falls_back_to_the_key() {
    assert_eq!(label_of::<vault::Entity>(&vault_row(5, Some("Al"))), "Al");
    assert_eq!(label_of::<vault::Entity>(&vault_row(5, None)), "5", "NULL");
    assert_eq!(
        label_of::<vault::Entity>(&vault_row(5, Some(""))),
        "5",
        "empty"
    );
    assert_eq!(
        label_of::<vault::Entity>(&vault_row(5, Some("null"))),
        "null",
        "the text \"null\" is a label, only a real NULL falls back"
    );
    assert_eq!(label_of::<vault::Entity>(&vault_row(5, Some(" "))), " ");
    assert_eq!(label_of::<ticket::Entity>(&ticket_row(9)), "9", "no LABEL");
}

#[test]
fn label_of_never_shows_a_secret_column() {
    let row = locked::Model {
        id: 4,
        hash: "S3CR3T".into(),
    };
    assert_eq!(label_of::<locked::Entity>(&row), "4");
}

// --- accounts ---

mod extended_users {
    use crate::prelude::*;

    extend! {
        table: "eihwaz_users",
        fields: {
            pin: password [required],
            spare: password [nullable],
        }
    }
}

/// The admin never types a password: a required one is filled, so the
/// account can still be created; an optional one stays empty.
#[test]
fn a_new_account_gets_every_password_it_needs() {
    let mut model = <extended_users::ActiveModel as ActiveModelTrait>::default();
    set_unknown_passwords::<extended_users::Entity>(&mut model).unwrap();
    let (ActiveValue::Set(password), ActiveValue::Set(pin)) = (&model.password, &model.pin) else {
        panic!("both set");
    };
    assert!(password.starts_with("$argon2") && pin.starts_with("$argon2"));
    assert_ne!(password, pin);
    assert!(model.spare.is_not_set());
}

// --- managers ---

/// The fixtures, with the delegate (33) answering for one group.
#[cfg(feature = "admin")]
async fn with_a_manager() -> (ADb, CurrentUser) {
    use sea_orm::{ActiveValue::Set, Schema};

    use crate::auth::permissions::group;
    let db = db().await;
    let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
    db.execute(&schema.create_table_from_entity(group::Entity))
        .await
        .unwrap();
    group::ActiveModel {
        id: Set(1),
        name: Set("g".into()),
        is_staff: Set(true),
        manager_id: Set(pk(33)),
        taken_back_by: Set(None),
        is_active: Set(true),
    }
    .insert(&db)
    .await
    .unwrap();
    let mut su = ranked(member(pk(30), NOTHING), Rank::Superuser);
    su.groups.clear();
    (db, su)
}

#[cfg(feature = "admin")]
async fn account_exists(db: &ADb, n: u8) -> bool {
    crate::auth::user::Entity::find_by_id(pk(n))
        .one(db)
        .await
        .unwrap()
        .is_some()
}

#[cfg(feature = "admin")]
async fn group_one(db: &ADb) -> crate::auth::permissions::group::Model {
    crate::auth::permissions::group::Entity::find_by_id(1)
        .one(db)
        .await
        .unwrap()
        .unwrap()
}

/// A manager deactivated or deleted by the superuser hands his group
/// to him, taken back; deleted, he is gone.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_manager_leaving_hands_his_groups_back() {
    use crate::auth::user::{Column, Entity};
    let (db, su) = with_a_manager().await;
    let off = BulkChange::<Entity>::Set(Column::IsActive, Value::from(false));
    bulk_as::<Entity>(&su, &[pk(33)], &off, &db).await.unwrap();
    let group = group_one(&db).await;
    assert_eq!(
        (group.manager_id, group.taken_back_by),
        (pk(30), Some(pk(30)))
    );

    let (db, su) = with_a_manager().await;
    assert!(account_exists(&db, 33).await, "there before the delete");
    bulk_as::<Entity>(&su, &[pk(33)], &BulkChange::Delete, &db)
        .await
        .unwrap();
    assert!(!account_exists(&db, 33).await);
    assert_eq!(group_one(&db).await.manager_id, pk(30));
}

/// The last active director is neither deactivated nor deleted while an
/// admin remains, whatever the path; he leaves with the last admin.
#[cfg(feature = "admin")]
#[tokio::test]
async fn the_last_director_does_not_leave_the_admins() {
    use crate::auth::{
        gate::test_support::fixtures::groups_db,
        user::{Column, Entity},
    };
    let db = groups_db(pk(30)).await;
    let mut su = ranked(member(pk(30), NOTHING), Rank::Superuser);
    su.groups.clear();
    let off = BulkChange::<Entity>::Set(Column::IsActive, Value::from(false));
    assert_refused(
        bulk_as::<Entity>(&su, &[pk(32)], &off, &db)
            .await
            .map(|_| ()),
    );
    assert_refused(
        bulk_as::<Entity>(&su, &[pk(32)], &BulkChange::Delete, &db)
            .await
            .map(|_| ()),
    );
    let boss = Entity::find_by_id(pk(32)).one(&db).await.unwrap().unwrap();
    assert!(boss.is_active, "both writes rolled back");

    // An account that is no director leaves freely.
    bulk_as::<Entity>(&su, &[pk(31)], &off, &db).await.unwrap();
    bulk_as::<Entity>(&su, &[pk(32), pk(33)], &BulkChange::Delete, &db)
        .await
        .unwrap();
    assert!(!account_exists(&db, 32).await);
}

/// A director takes the groups back as the superuser does; an update
/// that keeps the account active takes nothing.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_director_takes_back_and_a_plain_update_takes_nothing() {
    use crate::auth::user::{Column, Entity};
    let (db, _) = with_a_manager().await;
    let mut boss = ranked(member(pk(32), NOTHING), Rank::Director);
    boss.groups.clear();
    let renamed = BulkChange::<Entity>::Set(Column::Username, Value::from("renamed"));
    bulk_as::<Entity>(&boss, &[pk(33)], &renamed, &db)
        .await
        .unwrap();
    assert_eq!(group_one(&db).await.manager_id, pk(33), "still his");

    let off = BulkChange::<Entity>::Set(Column::IsActive, Value::from(false));
    bulk_as::<Entity>(&boss, &[pk(33)], &off, &db)
        .await
        .unwrap();
    let group = group_one(&db).await;
    assert_eq!(
        (group.manager_id, group.taken_back_by),
        (pk(32), Some(pk(32)))
    );
}

/// A grouped action never sets the key; the owner only with the full
/// update right, never through `_own` alone.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_grouped_action_keeps_the_key_and_the_owner_floor() {
    use ticket::{Column, Entity};
    let db = setup().await;
    let full = member(pk(10), [false, true, false, true, false, false, false]);
    let own = member(pk(10), [false, false, true, false, false, true, false]);
    let key = BulkChange::<Entity>::Set(Column::Id, Value::from(9));
    assert!(bulk_as::<Entity>(&full, &[1], &key, &db).await.is_err());
    let owner = BulkChange::<Entity>::Set(Column::OwnerId, Value::from(pk(10)));
    assert!(bulk_as::<Entity>(&own, &[1], &owner, &db).await.is_err());
    bulk_as::<Entity>(&full, &[2], &owner, &db).await.unwrap();
    assert_eq!(ticket_of(&db, 2).await.unwrap().owner_id, Some(pk(10)));
}

/// Below director, nothing is taken back: an admin deactivating a
/// manager is refused, the refusal naming why.
#[cfg(feature = "admin")]
#[tokio::test]
async fn an_admin_takes_no_group_back() {
    use crate::auth::user::{Column, Entity};
    let (db, _) = with_a_manager().await;
    crate::auth::permissions::group::Entity::update_many()
        .col_expr(
            crate::auth::permissions::group::Column::ManagerId,
            sea_orm::sea_query::Expr::value(pk(31)),
        )
        .exec(&db)
        .await
        .unwrap();
    let admin = ranked(staff(pk(33), "users", EVERYTHING), Rank::Admin);
    let off = BulkChange::<Entity>::Set(Column::IsActive, Value::from(false));
    let err = bulk_as::<Entity>(&admin, &[pk(31)], &off, &db)
        .await
        .unwrap_err();
    assert!(
        matches!(&err, GateError::Refused(r)
            if r.message() == t(runique_i18n::keys::admin::access::error::STILL_MANAGER)),
        "{err:?}"
    );
    assert_eq!(group_one(&db).await.manager_id, pk(31));
}

/// A list as it is stored: trimmed, in order, an empty value and a repeat
/// dropped, a value kept once it differs.
#[test]
fn a_list_is_stored_trimmed_without_empties_or_repeats() {
    assert_eq!(joined("a,b,c"), "a,b,c");
    assert_eq!(joined(" a , b ,c "), "a,b,c");
    assert_eq!(joined("a,,b"), "a,b");
    assert_eq!(joined(",a,"), "a");
    assert_eq!(joined("a,a"), "a");
    assert_eq!(joined("b,a,b,a"), "b,a");
    assert_eq!(joined("a, a ,b"), "a,b");
    assert_eq!(joined("ab,a"), "ab,a", "a prefix is no repeat");
    assert_eq!(joined("a,,"), "a");
    assert_eq!(joined("a,, ,a"), "a");
    assert_eq!(joined(""), "");
    assert_eq!(joined(" , ,"), "");
    assert_eq!(joined("solo"), "solo");
}
