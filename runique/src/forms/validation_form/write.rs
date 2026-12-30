//! `save` and `delete` of a validated form: through the gate on a route
//! declared `admin`, through SeaORM elsewhere.
use sea_orm::{
    ActiveModelTrait, DbErr, EntityTrait, Iterable, PrimaryKeyToColumn, sea_query::IntoValueTuple,
};

use super::ValidationForm;
use crate::{
    auth::{
        gate::{
            decision::refusal::{Refusal, RefusalReason},
            write::{
                change::{RowWrite, Secrets, changes, keep_fractions, replaced_files},
                guarded_write::linked_delete_error,
                save::save_as,
            },
        },
        permissions::rights::ColumnRights,
    },
    db::DbWrite,
    forms::{
        FormEntity, Forms,
        data::save::{SaveAction, WriteError, on_fields, url_key},
        fields::upload::transaction::{write_replacing_uploads, write_with_uploads},
        form::SaveMode,
        traits::runique_form::RuniqueForm,
    },
};

/// Writing a validated form of an entity. The row comes from the URL:
/// `{<name>_<pk>}`, where `name` is the one given to
/// [`Request::form`](crate::http::Request::form); without it, `save` creates.
/// A plain `{<pk>}` is not the form's row: read it with
/// [`Request::get_path_as`](crate::http::Request::get_path_as) when the handler needs it. On a route
/// declared `admin` the gate writes, as the checked account, with its
/// history; elsewhere SeaORM does, and checking that the user may touch that
/// row is the handler's job.
///
/// Both give the form back: `Ok` once written (redirect, or `clear()` it and
/// render again), `Err` with the reason on its fields or its errors.
///
/// `db` is the connection, or a transaction from
/// [`Request::db_atomic`](crate::http::Request::db_atomic) to tie the write
/// to the handler's own: nothing is real before its `commit()`. A file moved by
/// the save stays on disk if that transaction is never committed. A form on a
/// route declared `admin` refuses a transaction: the gate decides on what it
/// reads through the connection.
///
/// ```rust,ignore
/// let form = request.form::<ArticleForm>("article");
/// match ValidationForm::try_form(form, &request).await {
///     Ok(form) => match form.save(&request.engine.db).await {
///         Ok(_) => Ok(Redirect::to("/articles").into_response()),
///         Err(form) => { context_update!(request => { "form" => &form }); request.render(template) }
///     },
///     Err(form) => { context_update!(request => { "form" => &form }); request.render(template) }
/// }
/// ```
impl<F> ValidationForm<F>
where
    F: RuniqueForm + FormEntity,
{
    /// Creates the row, or updates the one the URL points at. Outside the
    /// admin: every column the form carries, secret ones included (a password
    /// field only as its hash, an empty one on an update leaving it as it is),
    /// minus the locked fields and the key on an update.
    pub async fn save(self, db: &impl DbWrite) -> Result<F, F> {
        self.write(SaveAction::Save, db).await
    }

    /// Deletes the row the URL points at.
    pub async fn delete(self, db: &impl DbWrite) -> Result<F, F> {
        self.write(SaveAction::Delete, db).await
    }

    async fn write(self, action: SaveAction, db: &impl DbWrite) -> Result<F, F> {
        let mut form = self.form;
        // An error set since the validation (`database_error`) stops it too.
        if !form.forms().is_save_allowed() {
            return Err(form);
        }
        let forms = form.forms_mut();
        let result = match (gated(forms), action) {
            (true, action) => gated_write::<F>(forms, action, db).await,
            (false, SaveAction::Save) => save_row::<F>(forms, db).await,
            (false, SaveAction::Delete) => delete_row::<F>(forms, db)
                .await
                .map_err(linked_delete_error),
        };
        written(form, result).await
    }
}

/// Creates the row, or updates the one the URL points at, outside the admin.
async fn save_row<F: RuniqueForm + FormEntity>(
    forms: &mut Forms,
    db: &impl DbWrite,
) -> Result<(), WriteError> {
    let key = url_key::<F::Entity>(forms).map_err(|()| WriteError::NotFound)?;
    let kind = match key {
        Some(_) => RowWrite::Update,
        None => RowWrite::Create,
    };
    let mut model = changes::<F::Entity>(forms, &ColumnRights::All, kind, Secrets::Write)
        .map_err(|e| on_fields(forms, e))?;
    let Some(id) = key else {
        // `insert`, not `save`: a key the form itself carries would
        // turn `save` into an update of that row.
        return write_with_uploads(forms, async {
            let txn = db.begin().await?;
            model.insert(&txn).await?;
            Ok(txn)
        })
        .await;
    };
    if !model.is_changed() {
        return Ok(());
    }
    // The row is read only for a field declared with `.replace()` that
    // is saving an upload (what it held is the file to remove), or for
    // a time the request sent (what it held may have a fraction).
    let replaces = forms.awaits_replaced_file();
    let times = forms.sent_to_the_second();
    // The model's own hooks write through the same transaction.
    write_replacing_uploads(forms, async {
        let txn = db.begin().await?;
        let mut replaced = Vec::new();
        if replaces || !times.is_empty() {
            let Some(old) = <F::Entity as EntityTrait>::find_by_id(id.clone())
                .one(&txn)
                .await?
            else {
                return Err(WriteError::NotFound);
            };
            keep_fractions::<F::Entity>(&old, &mut model, &times);
            if !model.is_changed() {
                return Ok((txn, replaced));
            }
            if replaces {
                replaced = replaced_files::<F::Entity>(&old, &model);
            }
        }
        for (column, value) in
            <F::Entity as EntityTrait>::PrimaryKey::iter().zip(id.into_value_tuple())
        {
            model.set(column.into_column(), value);
        }
        match model.save(&txn).await {
            Ok(_) => Ok((txn, replaced)),
            Err(DbErr::RecordNotUpdated) => Err(WriteError::NotFound),
            Err(e) => Err(e.into()),
        }
    })
    .await
}

async fn delete_row<F: RuniqueForm + FormEntity>(
    forms: &Forms,
    db: &impl DbWrite,
) -> Result<(), WriteError> {
    let Ok(Some(id)) = url_key::<F::Entity>(forms) else {
        return Err(WriteError::NotFound);
    };
    let txn = db.begin().await?;
    let deleted = <F::Entity as EntityTrait>::delete_by_id(id)
        .exec(&txn)
        .await?;
    if deleted.rows_affected == 0 {
        return Err(WriteError::NotFound);
    }
    Ok(txn.commit().await?)
}

fn gated(forms: &Forms) -> bool {
    matches!(forms.save_mode, SaveMode::Gated { .. })
}

/// The gate's write, through the connection only.
async fn gated_write<F: RuniqueForm + FormEntity>(
    forms: &mut Forms,
    action: SaveAction,
    db: &impl DbWrite,
) -> Result<(), WriteError> {
    match db.as_adb() {
        Some(db) => save_as::<F::Entity>(forms, action, db).await,
        None => Err(Refusal::new(RefusalReason::InTransaction).into()),
    }
}

/// The form back from its write: `Ok` once written, `Err` with the reason on
/// it: refused fields already carry theirs; otherwise the refusal's message,
/// or the database's error.
async fn written<F: RuniqueForm + FormEntity>(
    mut form: F,
    result: Result<(), WriteError>,
) -> Result<F, F> {
    let Err(err) = result else {
        return Ok(form);
    };
    crate::log::forms::form_write_failed(&err);
    let forms = form.forms_mut();
    // A refusal before the write (unreadable key, refused column) never went
    // through the upload's own rollback: the field would keep the destination
    // of a file that was never moved.
    forms.rollback_uploads().await;
    if !forms.has_errors() {
        match err {
            WriteError::Db(error) => forms.database_error_of::<F::Entity>(&error),
            other => forms.errors.push(other.to_string()),
        }
    }
    Err(form)
}

#[cfg(all(test, feature = "sqlite"))]
#[path = "tests/write.rs"]
mod tests;
