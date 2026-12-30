use sea_orm::{EntityTrait, TransactionTrait};

use super::*;
use crate::{
    auth::gate::test_support::fixtures::{NoteForm, db, note, pk, staff},
    db::ADb,
    forms::{form::Forms, traits::runique_form::FormAccess},
};

/// A note's form on a route declared `admin`, for an account with every
/// right on notes; `target` is the row in the URL.
fn gated_note(target: Option<&str>) -> NoteForm {
    let mut forms = Forms::new("");
    NoteForm::register_fields(&mut forms);
    forms.save_mode = SaveMode::Gated {
        user: staff(pk(10), "notes", [true; 7]).into(),
    };
    if let Some(id) = target {
        forms.set_name("note");
        forms.path_params.insert(
            crate::forms::data::save::row_param("note", "id"),
            id.to_string(),
        );
    }
    NoteForm::from_form(forms)
}

async fn note_ids(db: &ADb) -> Vec<i32> {
    let mut ids: Vec<i32> = note::Entity::find()
        .all(&**db)
        .await
        .unwrap()
        .into_iter()
        .map(|n| n.id)
        .collect();
    ids.sort_unstable();
    ids
}

/// The gate's write of `form`, with what it leaves on the form.
async fn gated_write<F: RuniqueForm + FormEntity>(
    mut form: F,
    action: SaveAction,
    db: &impl DbWrite,
) -> Result<F, F> {
    let result = super::gated_write::<F>(form.forms_mut(), action, db).await;
    written(form, result).await
}

/// The gate decides on what it reads through the connection: inside a
/// transaction it would judge what the handler hasn't committed yet.
#[tokio::test]
async fn a_gated_form_refuses_a_transaction_and_writes_nothing() {
    let db = db().await;
    let before = note_ids(&db).await;
    let message = Refusal::new(RefusalReason::InTransaction).message();

    for (action, target) in [
        (SaveAction::Save, None),
        (SaveAction::Save, Some("1")),
        (SaveAction::Delete, Some("1")),
    ] {
        let txn = db.begin().await.unwrap();
        let Err(refused) = gated_write(gated_note(target), action, &txn).await else {
            panic!("refused in a transaction");
        };
        assert_eq!(refused.forms().errors, vec![message.clone()]);
        txn.commit().await.unwrap();
        assert_eq!(note_ids(&db).await, before);
    }
}

/// The other side: the same form and account write through the connection,
/// so the refusal above comes from the transaction alone.
#[tokio::test]
async fn a_gated_form_writes_through_the_connection() {
    let db = db().await;
    let before = note_ids(&db).await;

    let created = gated_write(gated_note(None), SaveAction::Save, &db).await;
    assert!(created.is_ok(), "created through the gate");
    assert_eq!(note_ids(&db).await.len(), before.len() + 1);

    let deleted = gated_write(gated_note(Some("1")), SaveAction::Delete, &db).await;
    assert!(deleted.is_ok(), "deleted through the gate");
    assert!(!note_ids(&db).await.contains(&1));
}

/// A model with a list field: `genres` has no column on `gate_shelves`,
/// its values live in `gate_shelves_genres`.
// `model!` also writes `Shelf::objects`, which this test doesn't use.
#[cfg(feature = "admin")]
#[allow(dead_code)]
mod shelf {
    use runique::prelude::*;

    model! {
        Shelf,
        table: "gate_shelves",
        pk: id => Pk,
        enums: {
            Genre: [Roman, Policier],
        },
        {
            title: text [required],
            genres: checkbox [enum(Genre)],
        }
    }
}

#[cfg(feature = "admin")]
async fn shelf_db() -> ADb {
    use sea_orm::{ConnectionTrait, Schema};
    let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
    conn.execute(&schema.create_table_from_entity(shelf::Entity))
        .await
        .unwrap();
    conn.execute(&schema.create_table_from_entity(shelf::genres::Entity))
        .await
        .unwrap();
    // Every gated write leaves its history row in the same transaction.
    conn.execute(&crate::table_runique::create_eihwaz_history_table())
        .await
        .unwrap();
    ADb::from_connection(conn)
}

/// The model's own form, as the admin builds it, written as `user`;
/// `target` is the row in the URL (none: a create).
#[cfg(feature = "admin")]
fn shelf_form(
    user: &crate::auth::user::current_user::CurrentUser,
    target: Option<&str>,
    values: &[(&str, &str)],
) -> shelf::Form {
    let mut forms = Forms::new("");
    <shelf::Form as FormAccess>::register_fields(&mut forms);
    crate::auth::gate::write::change::type_fields::<shelf::Entity>(&mut forms);
    forms.save_mode = SaveMode::Gated {
        user: user.clone().into(),
    };
    if let Some(id) = target {
        forms.set_name("shelf");
        forms.path_params.insert(
            crate::forms::data::save::row_param("shelf", "id"),
            id.to_string(),
        );
    }
    for (name, value) in values {
        forms.add_value(name, value);
    }
    <shelf::Form as FormAccess>::from_form(forms)
}

/// A director: every right on every field.
#[cfg(feature = "admin")]
fn boss() -> crate::auth::user::current_user::CurrentUser {
    use crate::auth::gate::test_support::fixtures::as_rank;
    as_rank(32, crate::auth::permissions::rank::Rank::Director)
}

/// An admin who may create and update shelves, on the fields `ticked`
/// alone (name, create, update).
#[cfg(feature = "admin")]
fn delegate(ticked: &[(&str, bool, bool)]) -> crate::auth::user::current_user::CurrentUser {
    use crate::auth::{
        gate::test_support::fixtures::as_rank,
        permissions::{ColumnRight, Permission},
    };

    let mut right = Permission::zeroed("gate_shelves".to_string());
    right.crud.can_create = true;
    right.crud.can_read = true;
    right.crud.can_update = true;
    right.columns = ticked
        .iter()
        .map(|(name, create, update)| ColumnRight {
            column_name: (*name).to_string(),
            can_read: true,
            can_create: *create,
            can_update: *update,
        })
        .collect();
    let mut user = as_rank(33, crate::auth::permissions::rank::Rank::Admin);
    user.rights = vec![right];
    user
}

#[cfg(feature = "admin")]
async fn write(db: &ADb, form: shelf::Form) {
    if let Err(refused) = gated_write(form, SaveAction::Save, db).await {
        panic!("the gate refused the form: {:?}", refused.forms().errors);
    }
}

/// The only shelf of the table, with its genres.
#[cfg(feature = "admin")]
async fn the_shelf(db: &ADb) -> (shelf::Model, Vec<shelf::Genre>) {
    let mut rows = shelf::Entity::find().all(&**db).await.unwrap();
    assert_eq!(rows.len(), 1, "one shelf in the table");
    let row = rows.remove(0);
    let genres = row.genres(&**db).await.unwrap();
    (row, genres)
}

/// The admin writes a model's form through this path (`save_through_gate`
/// → `ValidationForm::save` → `gated_write`). The values ticked in a list
/// field must be written with their row, in the list's own table.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_gated_form_writes_the_values_of_a_list_field() {
    use shelf::Genre;

    let db = shelf_db().await;
    let form = shelf_form(
        &boss(),
        None,
        &[("title", "Dune"), ("genres", "Roman,Policier")],
    );
    assert_eq!(
        form.forms().fields().get("genres").map(|f| f.value()),
        Some("Roman,Policier"),
        "the form holds both values before the write"
    );
    write(&db, form).await;

    let (row, genres) = the_shelf(&db).await;
    assert_eq!(row.title, "Dune");
    assert_eq!(
        genres,
        [Genre::Roman, Genre::Policier],
        "the list ticked in the form is written with its row"
    );

    // What the edit page reads back, by the row's key.
    let read = <shelf::Entity as crate::auth::model_meta::ModelMeta>::list_values(row.id, &*db)
        .await
        .unwrap();
    assert_eq!(read, [("genres", "Roman,Policier".to_string())]);
}

/// On update the list is replaced by what the form holds, even when no
/// column of the row changes; nothing ticked clears it.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_gated_form_replaces_then_clears_a_list_on_update() {
    use shelf::Genre;

    let db = shelf_db().await;
    write(
        &db,
        shelf_form(
            &boss(),
            None,
            &[("title", "Dune"), ("genres", "Roman,Policier")],
        ),
    )
    .await;
    let id = the_shelf(&db).await.0.id.to_string();

    // The list alone: no column is set, the row keeps its title.
    write(
        &db,
        shelf_form(&boss(), Some(&id), &[("genres", "Policier")]),
    )
    .await;
    let (row, genres) = the_shelf(&db).await;
    assert_eq!(row.title, "Dune");
    assert_eq!(genres, [Genre::Policier]);

    // A column and the list together.
    write(
        &db,
        shelf_form(
            &boss(),
            Some(&id),
            &[("title", "Dune II"), ("genres", "Roman")],
        ),
    )
    .await;
    let (row, genres) = the_shelf(&db).await;
    assert_eq!(row.title, "Dune II");
    assert_eq!(genres, [Genre::Roman]);

    // Nothing ticked: the form holds an empty value, the list is cleared.
    write(
        &db,
        shelf_form(&boss(), Some(&id), &[("title", "Dune III")]),
    )
    .await;
    let (row, genres) = the_shelf(&db).await;
    assert_eq!(row.title, "Dune III");
    assert!(genres.is_empty(), "{genres:?}");
    let read = <shelf::Entity as crate::auth::model_meta::ModelMeta>::list_values(row.id, &*db)
        .await
        .unwrap();
    assert_eq!(
        read,
        [("genres", String::new())],
        "an empty list reads empty"
    );
}

/// The history rows, oldest first: the action and its summary as JSON.
#[cfg(feature = "admin")]
async fn history(db: &ADb) -> Vec<(String, Option<serde_json::Value>)> {
    use sea_orm::QueryOrder;

    use crate::auth::history;
    history::Entity::find()
        .order_by_asc(history::Column::Id)
        .all(&**db)
        .await
        .unwrap()
        .into_iter()
        .map(|row| {
            let summary = row
                .summary
                .map(|text| serde_json::from_str(&text).expect("a JSON summary"));
            (row.action, summary)
        })
        .collect()
}

/// The trace of an update names a list like a column: its values before
/// and after, only when they differ.
#[cfg(feature = "admin")]
#[tokio::test]
async fn an_update_traces_a_list_only_when_it_changes() {
    use serde_json::json;

    let db = shelf_db().await;
    write(
        &db,
        shelf_form(
            &boss(),
            None,
            &[("title", "Dune"), ("genres", "Roman,Policier")],
        ),
    )
    .await;
    let id = the_shelf(&db).await.0.id.to_string();
    assert_eq!(history(&db).await, [("create".to_string(), None)]);

    // The list alone changes.
    write(
        &db,
        shelf_form(&boss(), Some(&id), &[("genres", "Policier")]),
    )
    .await;
    let rows = history(&db).await;
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[1],
        (
            "update".to_string(),
            Some(json!({ "genres": { "old": "Roman,Policier", "new": "Policier" } }))
        )
    );

    // The same list again, no column: nothing written, nothing traced.
    write(
        &db,
        shelf_form(&boss(), Some(&id), &[("genres", "Policier")]),
    )
    .await;
    assert_eq!(
        history(&db).await.len(),
        2,
        "an unchanged list leaves no trace"
    );

    // A column changes, the list doesn't: the list stays out of the trace.
    write(
        &db,
        shelf_form(
            &boss(),
            Some(&id),
            &[("title", "Dune II"), ("genres", "Policier")],
        ),
    )
    .await;
    let rows = history(&db).await;
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows[2].1,
        Some(json!({ "title": { "old": "Dune", "new": "Dune II" } }))
    );

    // Both change, the list is cleared: both are in the trace.
    write(
        &db,
        shelf_form(&boss(), Some(&id), &[("title", "Dune III")]),
    )
    .await;
    let rows = history(&db).await;
    assert_eq!(rows.len(), 4);
    assert_eq!(
        rows[3].1,
        Some(json!({
            "title": { "old": "Dune II", "new": "Dune III" },
            "genres": { "old": "Policier", "new": "" },
        }))
    );
    assert!(the_shelf(&db).await.1.is_empty());
}

/// A list follows the rights of its name, like a column: an admin not
/// ticked for it writes the row and leaves the list alone.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_list_is_written_only_with_the_right_on_its_name() {
    use shelf::Genre;
    let values = [("title", "Dune"), ("genres", "Roman,Policier")];

    // Create: `title` ticked, `genres` not.
    let db = shelf_db().await;
    let without = delegate(&[("title", true, true)]);
    write(&db, shelf_form(&without, None, &values)).await;
    let (row, genres) = the_shelf(&db).await;
    assert_eq!(row.title, "Dune", "the row is written");
    assert!(genres.is_empty(), "no right on the list: {genres:?}");

    // Update: `genres` ticked for create only is not enough. The list
    // holds a value first, so an unwanted write would show.
    let id = row.id.to_string();
    write(
        &db,
        shelf_form(&boss(), Some(&id), &[("genres", "Policier")]),
    )
    .await;
    let create_only = delegate(&[("title", true, true), ("genres", true, false)]);
    write(
        &db,
        shelf_form(
            &create_only,
            Some(&id),
            &[("title", "Dune II"), ("genres", "Roman")],
        ),
    )
    .await;
    let (row, genres) = the_shelf(&db).await;
    assert_eq!(row.title, "Dune II");
    assert_eq!(genres, [Genre::Policier], "create is not update");

    // The other side: ticked for update, the same form writes the list.
    let with = delegate(&[("title", true, true), ("genres", true, true)]);
    write(&db, shelf_form(&with, Some(&id), &[("genres", "Roman")])).await;
    assert_eq!(the_shelf(&db).await.1, [Genre::Roman]);

    // And ticked for create, a new row gets its list.
    let db = shelf_db().await;
    write(&db, shelf_form(&with, None, &values)).await;
    assert_eq!(the_shelf(&db).await.1, [Genre::Roman, Genre::Policier]);
}

/// A locked field is shown, never written: a list too, whatever the
/// request sends for it.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_locked_list_field_is_not_written() {
    use shelf::Genre;

    let db = shelf_db().await;
    write(
        &db,
        shelf_form(&boss(), None, &[("title", "Dune"), ("genres", "Roman")]),
    )
    .await;
    let id = the_shelf(&db).await.0.id.to_string();

    for readonly in [true, false] {
        let mut form = shelf_form(
            &boss(),
            Some(&id),
            &[("title", "x"), ("genres", "Policier")],
        );
        if readonly {
            form.forms_mut().field_readonly("genres", true);
        } else {
            form.forms_mut().field_disabled("genres", true);
        }
        write(&db, form).await;
        assert_eq!(the_shelf(&db).await.1, [Genre::Roman], "locked: untouched");
    }

    // The other side: unlocked, the same form replaces the list.
    write(
        &db,
        shelf_form(&boss(), Some(&id), &[("genres", "Policier")]),
    )
    .await;
    assert_eq!(the_shelf(&db).await.1, [Genre::Policier]);
}

/// A model whose columns have other names than its fields: `accessType`,
/// and `type` for `kind`.
// `model!` also writes `Guild::objects`, which this test doesn't use.
#[cfg(feature = "admin")]
#[allow(dead_code)]
mod guild {
    use runique::prelude::*;

    model! {
        Guild,
        table: "gate_guilds",
        columns: camelCase,
        pk: guild_id => Pk,
        {
            access_type: text [required, unique],
            kind: text [nullable, column: "type"],
        }
    }
}

#[cfg(feature = "admin")]
async fn guild_db() -> ADb {
    use sea_orm::{
        ConnectionTrait, Schema,
        sea_query::{Alias, Index},
    };
    let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
    conn.execute(&schema.create_table_from_entity(guild::Entity))
        .await
        .unwrap();
    // By its name in the database, as the migration writes it.
    conn.execute(
        &Index::create()
            .unique()
            .name("gate_guilds_accessType_key")
            .table(Alias::new("gate_guilds"))
            .col(Alias::new("accessType"))
            .to_owned(),
    )
    .await
    .unwrap();
    // Every gated write leaves its history row in the same transaction.
    conn.execute(&crate::table_runique::create_eihwaz_history_table())
        .await
        .unwrap();
    ADb::from_connection(conn)
}

/// The model's own form, written as `user`; `target` is the row in the URL,
/// under the name of the key's field.
#[cfg(feature = "admin")]
fn guild_form(
    user: crate::auth::user::current_user::CurrentUser,
    target: Option<&str>,
    values: &[(&str, &str)],
) -> guild::Form {
    let mut forms = Forms::new("");
    <guild::Form as FormAccess>::register_fields(&mut forms);
    crate::auth::gate::write::change::type_fields::<guild::Entity>(&mut forms);
    forms.save_mode = SaveMode::Gated { user: user.into() };
    if let Some(id) = target {
        forms.set_name("guild");
        forms.path_params.insert(
            crate::forms::data::save::row_param("guild", "guild_id"),
            id.to_string(),
        );
    }
    for (name, value) in values {
        forms.add_value(name, value);
    }
    <guild::Form as FormAccess>::from_form(forms)
}

/// Forms and history go by the names of the fields, the table by those of its
/// columns.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_gated_form_writes_columns_named_otherwise() {
    use serde_json::json;

    let db = guild_db().await;
    let form = guild_form(boss(), None, &[("access_type", "OPEN"), ("kind", "GAME")]);
    let created = gated_write(form, SaveAction::Save, &db).await;
    assert!(created.is_ok(), "created");
    let row = guild::Entity::find().one(&*db).await.unwrap().unwrap();
    assert_eq!(row.access_type, "OPEN");
    assert_eq!(row.kind.as_deref(), Some("GAME"));

    let id = row.guild_id.to_string();
    let form = guild_form(
        boss(),
        Some(&id),
        &[("access_type", "CLOSED"), ("kind", "GAME")],
    );
    let updated = gated_write(form, SaveAction::Save, &db).await;
    assert!(updated.is_ok(), "updated");
    let rows = guild::Entity::find().all(&*db).await.unwrap();
    assert_eq!(rows.len(), 1, "the key in the URL is read: no second row");
    assert_eq!(rows[0].access_type, "CLOSED");

    let last = history(&db).await.pop().unwrap();
    assert_eq!(
        last,
        (
            "update".to_string(),
            Some(json!({ "access_type": { "old": "OPEN", "new": "CLOSED" } }))
        )
    );
}

/// Outside the admin, the database names its column in the error and the form
/// shows it on the field.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_value_taken_shows_on_the_field_of_its_column() {
    let db = guild_db().await;
    let open_form = async || {
        let mut form = guild_form(boss(), None, &[("access_type", "OPEN")]);
        form.forms_mut().save_mode = SaveMode::Open;
        assert!(form.is_valid().await);
        ValidationForm { form }
    };
    assert!(open_form().await.save(&db).await.is_ok(), "created");

    let Err(refused) = open_form().await.save(&db).await else {
        panic!("the value is taken");
    };
    let forms = refused.forms();
    assert!(forms.fields()["access_type"].error().is_some());
    assert!(forms.errors.is_empty(), "{:?}", forms.errors);
}

/// A right is given on the name of the field.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_right_on_a_field_opens_its_column_only() {
    use crate::auth::permissions::{ColumnRight, Permission};

    let db = guild_db().await;
    let mut right = Permission::zeroed("gate_guilds".to_string());
    right.crud.can_create = true;
    right.crud.can_read = true;
    right.columns = vec![ColumnRight {
        column_name: "access_type".to_string(),
        can_read: true,
        can_create: true,
        can_update: false,
    }];
    let mut user = delegate(&[]);
    user.rights = vec![right];

    let form = guild_form(user, None, &[("access_type", "OPEN"), ("kind", "GAME")]);
    let created = gated_write(form, SaveAction::Save, &db).await;
    assert!(created.is_ok(), "created");
    let row = guild::Entity::find().one(&*db).await.unwrap().unwrap();
    assert_eq!(row.access_type, "OPEN");
    assert_eq!(row.kind, None, "not ticked: left out");
}

/// A model whose key is the one of the row it belongs to: `NotebookCover`
/// takes the key of its `Notebook`.
// `model!` also writes `objects`, which these tests don't use.
#[cfg(feature = "admin")]
#[allow(dead_code)]
mod notebook {
    use runique::prelude::*;

    model! {
        Notebook,
        table: "gate_notebooks",
        pk: id => Pk,
        {
            title: text [required],
        }
    }
}

#[cfg(feature = "admin")]
#[allow(dead_code)]
mod notebook_cover {
    use runique::prelude::*;

    model! {
        NotebookCover,
        table: "gate_notebook_covers",
        pk: notebook_id => Pk,
        {
            color: text [required],
        },
        relations: {
            belongs_to: notebook via notebook_id [cascade],
        }
    }
}

/// The same model through a form of the project.
#[cfg(feature = "admin")]
mod cover_form {
    use runique::prelude::*;

    use super::notebook_cover;

    #[form(schema = notebook_cover, fields = [notebook_id, color])]
    pub struct CoverForm;
    impl RuniqueForm for CoverForm {}

    #[form(schema = notebook_cover, fields = All)]
    pub struct WholeCoverForm;
    impl RuniqueForm for WholeCoverForm {}

    #[form(schema = notebook_cover, exclude = [notebook_id])]
    pub struct ColorForm;
    impl RuniqueForm for ColorForm {}
}

/// Two notebooks and no cover; the keys of the notebooks.
#[cfg(feature = "admin")]
async fn covers_db() -> (ADb, [String; 2]) {
    use sea_orm::{ActiveModelTrait, ConnectionTrait, Schema, Set};

    let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
    conn.execute(&schema.create_table_from_entity(notebook::Entity))
        .await
        .unwrap();
    conn.execute(&schema.create_table_from_entity(notebook_cover::Entity))
        .await
        .unwrap();
    conn.execute(&crate::table_runique::create_eihwaz_history_table())
        .await
        .unwrap();
    let mut keys = Vec::new();
    for title in ["first", "second"] {
        let row = notebook::ActiveModel {
            title: Set(title.into()),
            ..Default::default()
        }
        .insert(&conn)
        .await
        .unwrap();
        keys.push(row.id.to_string());
    }
    let keys = keys.try_into().unwrap();
    (ADb::from_connection(conn), keys)
}

/// `F` as `request.form` builds it on a route whose row is `target`, its
/// fields typed as the admin types those of a model's own form.
#[cfg(feature = "admin")]
fn cover_form<F: RuniqueForm>(target: Option<&str>, values: &[(&str, &str)]) -> F {
    use axum::http::Method;

    let mut forms = Forms::new("");
    F::register_fields(&mut forms);
    crate::auth::gate::write::change::type_fields::<notebook_cover::Entity>(&mut forms);
    forms.set_name("cover");
    let path = target
        .map(|key| ("cover_notebook_id".to_string(), key.to_string()))
        .into_iter()
        .collect();
    forms.set_path_params(&path);
    let sent = values
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
    forms.fill(&sent, Method::POST);
    F::from_form(forms)
}

#[cfg(feature = "admin")]
async fn covers(db: &ADb) -> Vec<(String, String)> {
    notebook_cover::Entity::find()
        .all(&**db)
        .await
        .unwrap()
        .into_iter()
        .map(|cover| (cover.notebook_id.to_string(), cover.color))
        .collect()
}

/// Whichever form carries it, the key of a new row is the one sent.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_key_given_with_the_row_is_the_one_written() {
    async fn creates<F>()
    where
        F: RuniqueForm + FormEntity<Entity = notebook_cover::Entity>,
    {
        let (db, [_, second]) = covers_db().await;
        let mut form = cover_form::<F>(None, &[("notebook_id", &second), ("color", "red")]);
        assert!(form.is_valid().await, "{:?}", form.forms().errors());
        assert!(ValidationForm { form }.save(&db).await.is_ok());
        assert_eq!(covers(&db).await, [(second, "red".to_string())]);
    }
    creates::<notebook_cover::Form>().await;
    creates::<cover_form::CoverForm>().await;
    creates::<cover_form::WholeCoverForm>().await;
}

/// Left empty, the key is asked for: none is made up.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_given_key_left_empty_is_an_error_on_its_field() {
    for key in ["", "  "] {
        let mut form =
            cover_form::<notebook_cover::Form>(None, &[("notebook_id", key), ("color", "red")]);
        assert!(!form.is_valid().await);
        assert!(form.forms().fields()["notebook_id"].error().is_some());
        assert!(form.forms().fields()["color"].error().is_none());
    }
}

/// A form without the key: the handler gives it, or nothing is written.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_form_without_the_given_key_waits_for_the_handler_to_set_it() {
    let (db, [first, _]) = covers_db().await;
    let form = async || {
        let mut form = cover_form::<cover_form::ColorForm>(None, &[("color", "red")]);
        assert!(form.forms().fields().get("notebook_id").is_none());
        assert!(form.is_valid().await);
        form
    };
    let refused = ValidationForm { form: form().await }.save(&db).await;
    assert!(refused.is_err());
    assert!(covers(&db).await.is_empty());

    let mut given = form().await;
    given.forms_mut().add_value("notebook_id", &first);
    assert!(ValidationForm { form: given }.save(&db).await.is_ok());
    assert_eq!(covers(&db).await, [(first, "red".to_string())]);
}

/// On the form of a row, the key is the one of the URL: shown, locked, and
/// what the request sends for it is never read.
#[cfg(feature = "admin")]
#[tokio::test]
async fn the_given_key_of_a_row_is_shown_and_never_changes() {
    let (db, [first, second]) = covers_db().await;
    let mut form =
        cover_form::<notebook_cover::Form>(None, &[("notebook_id", &first), ("color", "red")]);
    assert!(form.is_valid().await);
    assert!(ValidationForm { form }.save(&db).await.is_ok());

    for sent in [None, Some(second.as_str())] {
        let mut values = vec![("color", "blue")];
        values.extend(sent.map(|key| ("notebook_id", key)));
        let mut form = cover_form::<notebook_cover::Form>(Some(&first), &values);
        let key = &form.forms().fields()["notebook_id"];
        assert!(key.is_locked());
        assert_eq!(key.value(), first);
        assert!(form.is_valid().await, "{:?}", form.forms().errors());
        assert!(ValidationForm { form }.save(&db).await.is_ok());
        assert_eq!(covers(&db).await, [(first.clone(), "blue".to_string())]);
    }
}

/// The key of no notebook, or of one that already has its cover.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_given_key_unknown_or_taken_is_refused() {
    let (db, [first, second]) = covers_db().await;
    let save = async |key: &str| {
        let mut form =
            cover_form::<notebook_cover::Form>(None, &[("notebook_id", key), ("color", "red")]);
        assert!(form.is_valid().await);
        ValidationForm { form }.save(&db).await
    };
    assert!(save(&first).await.is_ok());

    let Err(taken) = save(&first).await else {
        panic!("the notebook has its cover");
    };
    assert!(taken.forms().fields()["notebook_id"].error().is_some());

    // A key of the right type that no notebook has.
    notebook::Entity::delete_by_id(second.parse::<crate::schema::pk_type::Pk>().unwrap())
        .exec(&*db)
        .await
        .unwrap();
    let Err(unknown) = save(&second).await else {
        panic!("no such notebook");
    };
    assert_eq!(
        unknown.forms().errors,
        [crate::translation::t(
            runique_i18n::keys::framework::forms::error::DB_FOREIGN_KEY
        )]
    );
    assert_eq!(covers(&db).await.len(), 1);
}

/// Written without a form, a row without its key is refused before the
/// database is asked: SQLite would number it.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_row_inserted_without_its_given_key_is_refused() {
    use sea_orm::{ActiveModelTrait, Set};

    let (db, _) = covers_db().await;
    let error = notebook_cover::ActiveModel {
        color: Set("red".into()),
        ..Default::default()
    }
    .insert(&*db)
    .await
    .unwrap_err();
    assert_eq!(error, DbErr::AttrNotSet("notebook_id".into()));
    assert!(covers(&db).await.is_empty());
}

/// In the admin the key is a column like another on create: an account needs
/// its right, without which the field is refused, never filled for it.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_given_key_is_written_through_the_gate_with_its_right() {
    use crate::auth::permissions::{ColumnRight, Permission};

    let (db, [first, _]) = covers_db().await;
    let user = |ticked: &[&str]| {
        let mut right = Permission::zeroed("gate_notebook_covers".to_string());
        right.crud.can_create = true;
        right.crud.can_read = true;
        right.columns = ticked
            .iter()
            .map(|name| ColumnRight {
                column_name: name.to_string(),
                can_read: true,
                can_create: true,
                can_update: true,
            })
            .collect();
        let mut user = delegate(&[]);
        user.rights = vec![right];
        user
    };
    let save = async |ticked: &[&str]| {
        let mut form =
            cover_form::<notebook_cover::Form>(None, &[("notebook_id", &first), ("color", "red")]);
        form.forms_mut().save_mode = SaveMode::Gated {
            user: user(ticked).into(),
        };
        gated_write(form, SaveAction::Save, &db).await
    };

    let Err(refused) = save(&["color"]).await else {
        panic!("the key isn't ticked");
    };
    assert!(refused.forms().fields()["notebook_id"].error().is_some());
    assert!(covers(&db).await.is_empty());

    assert!(save(&["notebook_id", "color"]).await.is_ok());
    assert_eq!(covers(&db).await, [(first, "red".to_string())]);
}

/// A model whose key is made of three of its fields, the last of which has a
/// default.
#[cfg(feature = "admin")]
#[allow(dead_code)]
mod day_stat {
    use runique::prelude::*;

    model! {
        DayStat,
        table: "gate_day_stats",
        pk: (guild_id, day, channel),
        {
            guild_id: text [required],
            day: date [required],
            channel: text [default: ""],
            messages: int [required],
        }
    }
}

#[cfg(feature = "admin")]
async fn day_stats_db() -> ADb {
    use sea_orm::{ConnectionTrait, Schema};

    let conn = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
    conn.execute(&schema.create_table_from_entity(day_stat::Entity))
        .await
        .unwrap();
    ADb::from_connection(conn)
}

/// The form `stat` on a route whose parameters are `path`, filled with `values`.
#[cfg(feature = "admin")]
fn day_stat_form(path: &[(&str, &str)], values: &[(&str, &str)]) -> day_stat::Form {
    use axum::http::Method;

    let owned = |pairs: &[(&str, &str)]| {
        pairs
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect()
    };
    let mut forms = Forms::new("");
    <day_stat::Form as FormAccess>::register_fields(&mut forms);
    crate::auth::gate::write::change::type_fields::<day_stat::Entity>(&mut forms);
    forms.set_name("stat");
    forms.set_path_params(&owned(path));
    forms.fill(&owned(values), Method::POST);
    <day_stat::Form as FormAccess>::from_form(forms)
}

/// Every row, as `guild_id|day|channel|messages`.
#[cfg(feature = "admin")]
async fn day_stats(db: &ADb) -> Vec<String> {
    let mut rows: Vec<String> = day_stat::Entity::find()
        .all(&**db)
        .await
        .unwrap()
        .into_iter()
        .map(|r| format!("{}|{}|{}|{}", r.guild_id, r.day, r.channel, r.messages))
        .collect();
    rows.sort();
    rows
}

/// Saves the row `guild`, `day` with the default channel, on a route that
/// names no row.
#[cfg(feature = "admin")]
async fn create_day_stat(
    db: &ADb,
    guild: &str,
    day: &str,
    messages: &str,
) -> Result<day_stat::Form, day_stat::Form> {
    let values = [("guild_id", guild), ("day", day), ("messages", messages)];
    let mut form = day_stat_form(&[], &values);
    assert!(form.is_valid().await, "{:?}", form.forms().errors());
    ValidationForm { form }.save(db).await
}

/// A guild has a row per day and a day one per guild: only the whole key is
/// unique, and its refusal blames no field alone.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_key_of_several_fields_is_unique_as_a_whole() {
    let db = day_stats_db().await;
    for (guild, day) in [
        ("111", "2026-12-20"),
        ("111", "2026-12-21"),
        ("222", "2026-12-20"),
    ] {
        assert!(create_day_stat(&db, guild, day, "5").await.is_ok());
    }
    let rows = [
        "111|2026-12-20||5",
        "111|2026-12-21||5",
        "222|2026-12-20||5",
    ];
    assert_eq!(day_stats(&db).await, rows);

    let Err(taken) = create_day_stat(&db, "111", "2026-12-20", "9").await else {
        panic!("the row exists");
    };
    assert_eq!(
        taken.forms().errors,
        [crate::translation::tf(
            runique_i18n::keys::framework::forms::error::UNIQUE_FIELDS_TAKEN,
            &["guild id, day, channel"],
        )]
    );
    assert!(taken.forms().fields().values().all(|f| f.error().is_none()));
    assert_eq!(day_stats(&db).await, rows);
}

/// The URL names the row by one parameter per field: the row it names is
/// written, its key locked, the others untouched.
#[cfg(feature = "admin")]
#[tokio::test]
async fn the_url_names_a_row_by_every_field_of_its_key() {
    let db = day_stats_db().await;
    for guild in ["111", "222"] {
        assert!(create_day_stat(&db, guild, "2026-12-20", "5").await.is_ok());
    }
    let path = [
        ("stat_guild_id", "111"),
        ("stat_day", "2026-12-20"),
        ("stat_channel", ""),
    ];
    let mut form = day_stat_form(
        &path,
        &[
            ("guild_id", "222"),
            ("day", "2020-01-01"),
            ("channel", "x"),
            ("messages", "8"),
        ],
    );
    for (field, value) in [("guild_id", "111"), ("day", "2026-12-20"), ("channel", "")] {
        let field = &form.forms().fields()[field];
        assert!(field.is_locked());
        assert_eq!(field.value(), value);
    }
    assert!(form.is_valid().await, "{:?}", form.forms().errors());
    assert!(ValidationForm { form }.save(&db).await.is_ok());
    assert_eq!(
        day_stats(&db).await,
        ["111|2026-12-20||8", "222|2026-12-20||5"]
    );

    let mut form = day_stat_form(&path, &[("messages", "8")]);
    assert!(form.is_valid().await, "{:?}", form.forms().errors());
    assert!(ValidationForm { form }.delete(&db).await.is_ok());
    assert_eq!(day_stats(&db).await, ["222|2026-12-20||5"]);
}

/// A route that names a part of the key, or a value its column doesn't hold,
/// points at no row: nothing is created or deleted in its place.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_key_given_in_part_is_not_found() {
    let db = day_stats_db().await;
    assert!(create_day_stat(&db, "111", "2026-12-20", "5").await.is_ok());
    let values = [
        ("guild_id", "333"),
        ("day", "2026-12-20"),
        ("messages", "1"),
    ];
    let not_found =
        crate::translation::t(runique_i18n::keys::framework::app::error::NOT_FOUND).into_owned();
    let paths: [&[(&str, &str)]; 2] = [
        &[("stat_guild_id", "111")],
        &[("stat_guild_id", "111"), ("stat_day", "2026-12-20")],
    ];
    for path in paths {
        // Validated first: the refusal is the key's, not the form's.
        let valid = async || {
            let mut form = day_stat_form(path, &values);
            assert!(form.is_valid().await, "{:?}", form.forms().errors());
            ValidationForm { form }
        };
        let Err(saved) = valid().await.save(&db).await else {
            panic!("saved with {path:?}");
        };
        let Err(deleted) = valid().await.delete(&db).await else {
            panic!("deleted with {path:?}");
        };
        for refused in [saved, deleted] {
            assert_eq!(refused.forms().errors, [not_found.as_str()], "{path:?}");
        }
        assert_eq!(day_stats(&db).await, ["111|2026-12-20||5"]);
    }

    // The whole key, one value of which is no date: the form is refused on
    // that field, and the address reads as no key, never as a create.
    let path = [
        ("stat_guild_id", "111"),
        ("stat_day", "yesterday"),
        ("stat_channel", ""),
    ];
    let mut form = day_stat_form(&path, &values);
    assert!(url_key::<day_stat::Entity>(form.forms()).is_err());
    assert!(!form.is_valid().await);
    assert!(form.forms().fields()["day"].error().is_some());
}

/// Written without a form: a field of the key left out is refused, one with a
/// default takes it.
#[cfg(feature = "admin")]
#[tokio::test]
async fn a_row_inserted_without_a_field_of_its_key_is_refused_unless_it_has_a_default() {
    use sea_orm::{ActiveModelTrait, Set};

    let db = day_stats_db().await;
    let row = day_stat::ActiveModel {
        guild_id: Set("111".into()),
        messages: Set(1),
        ..Default::default()
    };
    assert_eq!(
        row.clone().insert(&*db).await.unwrap_err(),
        DbErr::AttrNotSet("day".into())
    );
    let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
    let written = day_stat::ActiveModel {
        day: Set(day),
        ..row
    }
    .insert(&*db)
    .await
    .unwrap();
    assert_eq!(written.channel, "");
    assert_eq!(day_stats(&db).await, ["111|2026-12-20||1"]);
}
