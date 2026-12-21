//! What `save` / `delete` and the gate's `save_as` share: the row read from
//! the URL, and where a refused write's reasons go.
use std::str::FromStr;

use sea_orm::{ColumnTrait, DbErr, Iterable, PrimaryKeyToColumn};

use crate::{
    auth::{
        gate::{PkOf, change::FieldErrors},
        meta::ModelMeta,
    },
    forms::form::Forms,
    translation::t,
};

/// What the handler asked: `save` (create or update, by the key) or `delete`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SaveAction {
    Save,
    Delete,
}

/// The path parameter naming the row of the form called `name`: `article_id`
/// for the form `article` of a model keyed by `id`.
pub(crate) fn row_param(name: &str, pk: &str) -> String {
    format!("{name}_{pk}")
}

/// The row a form's write points at: the URL's `{<name>_<pk>}`; none means a
/// create. A plain `{<pk>}` is not read: on `/articles/{id}/comment` it is the
/// article's, and taking it for the comment's would update (or miss) comment
/// `id` where the handler meant to add one. A key that doesn't read as the
/// entity's key type is an error, never a create.
pub(crate) fn url_key<E: ModelMeta>(form: &Forms) -> Result<Option<PkOf<E>>, ()> {
    let Some(pk) = E::PrimaryKey::iter().next() else {
        return Ok(None);
    };
    let pk = pk.into_column();
    let text = form
        .name
        .and_then(|name| form.path_params.get(&row_param(name, pk.json_key())));
    match text {
        None => Ok(None),
        Some(text) => PkOf::<E>::from_str(text).map(Some).map_err(|_| ()),
    }
}

/// Puts each refused column's reason on its field, for the form shown again;
/// on the form itself for a column the form has no field for.
pub(crate) fn on_fields(form: &mut Forms, errors: FieldErrors) -> DbErr {
    for (name, message) in errors {
        match form.fields.get_mut(&name) {
            Some(field) => field.set_error(message),
            None => form.errors.push(format!("{name}: {message}")),
        }
    }
    DbErr::Custom(
        crate::translation::t(runique_i18n::keys::framework::forms::error::FIELDS_REFUSED)
            .into_owned(),
    )
}

pub(crate) fn not_found() -> DbErr {
    DbErr::Custom(t(runique_i18n::keys::framework::app::error::NOT_FOUND).into_owned())
}
