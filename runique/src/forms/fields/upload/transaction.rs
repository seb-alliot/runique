//! A write and the files it depends on: both kept, or both undone.
use std::future::Future;

use sea_orm::DatabaseTransaction;

use crate::forms::{data::save::WriteError, form::Forms};

/// `write` runs the form's writes in a transaction it hands back uncommitted;
/// the files move in between, then the commit. A refused write leaves them in
/// staging, where the request's end removes them: only a failing commit has a
/// published file to take back. Uncommitted, the row is seen by no one, so no
/// reader meets it before its file is in place.
pub(crate) async fn write_with_uploads(
    forms: &mut Forms,
    write: impl Future<Output = Result<DatabaseTransaction, WriteError>>,
) -> Result<(), WriteError> {
    write_replacing_uploads(forms, async { Ok((write.await?, ReplacedFiles::new())) }).await
}

/// What an update's text columns held before it wrote a new value: the
/// field's name, the value replaced.
pub(crate) type ReplacedFiles = Vec<(String, String)>;

/// `write_with_uploads` for an update: `write` also hands back what the row
/// held in the columns it changes, so a file field declared with `.replace()`
/// knows which stored file its upload takes the place of. A request builds
/// its form empty and fills it with the upload: the row alone knows.
pub(crate) async fn write_replacing_uploads(
    forms: &mut Forms,
    write: impl Future<Output = Result<(DatabaseTransaction, ReplacedFiles), WriteError>>,
) -> Result<(), WriteError> {
    let result = async {
        let (txn, replaced) = write.await?;
        for (name, stored) in &replaced {
            if let Some(field) = forms.fields.get_mut(name) {
                field.replaced_file(stored);
            }
        }
        forms.publish_uploads().await.map_err(WriteError::Failed)?;
        Ok(txn.commit().await?)
    }
    .await;
    match result {
        Ok(()) => {
            forms.complete_uploads().await;
            Ok(())
        }
        Err(error) => {
            forms.rollback_uploads().await;
            Err(error)
        }
    }
}
