//! What `save` / `delete` and the gate's `save_as` share: the row read from
//! the URL, and where a refused write's reasons go.
use sea_orm::DbErr;

use super::read_key::key_of_values;
use crate::{
    auth::{
        gate::{GateError, Refusal, write::change::FieldErrors},
        model_meta::ModelMeta,
    },
    forms::form::Forms,
    translation::t,
    utils::{PkOf, key_fields},
};

/// What the handler asked: `save` (create or update, by the key) or `delete`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SaveAction {
    Save,
    Delete,
}

/// Why a form's write stopped, and so what the form says.
#[derive(Debug)]
pub(crate) enum WriteError {
    /// The gate's refusal, or a delete that linked rows block.
    Refused(Refusal),
    /// Columns refused: the reasons are already on their fields.
    Fields,
    /// The URL points at no row.
    NotFound,
    /// It failed before the database (a file, a password's hash), with the
    /// sentence to show.
    Failed(String),
    Db(DbErr),
}

impl From<Refusal> for WriteError {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl From<GateError> for WriteError {
    fn from(error: GateError) -> Self {
        match error {
            GateError::Refused(refusal) => Self::Refused(refusal),
            GateError::Db(error) => Self::Db(error),
        }
    }
}

impl From<DbErr> for WriteError {
    fn from(error: DbErr) -> Self {
        Self::Db(error)
    }
}

/// The sentence shown, or the database's own error, for the logs alone.
impl std::fmt::Display for WriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use runique_i18n::keys::framework;
        match self {
            Self::Refused(refusal) => f.write_str(&refusal.message()),
            Self::Fields => f.write_str(&t(framework::forms::error::FIELDS_REFUSED)),
            Self::NotFound => f.write_str(&t(framework::app::error::NOT_FOUND)),
            Self::Failed(sentence) => f.write_str(sentence),
            Self::Db(error) => error.fmt(f),
        }
    }
}

/// The path parameter naming the row of the form called `name`: `article_id`
/// for the form `article` of a model keyed by `id`.
pub(crate) fn row_param(name: &str, pk: &str) -> String {
    format!("{name}_{pk}")
}

/// The row a form's write points at: the URL's `{<name>_<pk>}`; none means a
/// create. A plain `{<pk>}` is not read: on `/articles/{id}/comment` it is the
/// article's, and taking it for the comment's would update (or miss) comment
/// `id` where the handler meant to add one. A key of several columns is read
/// from one parameter each. A key that doesn't read as the entity's key type,
/// or of which only a part is given, is an error, never a create.
pub(crate) fn url_key<E: ModelMeta>(form: &Forms) -> Result<Option<PkOf<E>>, ()> {
    let Some(name) = form.name else {
        return Ok(None);
    };
    let given: Vec<String> = key_fields::<E>()
        .filter_map(|field| form.path_params.get(&row_param(name, field)).cloned())
        .collect();
    if given.is_empty() {
        return Ok(None);
    }
    key_of_values::<E>(&given).map(Some).ok_or(())
}

/// Puts each refused column's reason on its field, for the form shown again;
/// on the form itself for a column the form has no field for.
pub(crate) fn on_fields(form: &mut Forms, errors: FieldErrors) -> WriteError {
    for (name, message) in errors {
        match form.field_mut(&name) {
            Some(field) => field.set_error(message),
            None => form.errors.push(format!("{name}: {message}")),
        }
    }
    WriteError::Fields
}
