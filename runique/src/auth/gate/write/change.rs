//! The columns a gated write sets, read from a validated form: Runique's
//! floor first, then the account's rights, then each field's own value.
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, Iterable, PrimaryKeyToColumn};

use crate::{
    auth::{model_meta::ModelMeta, permissions::rights::ColumnRights},
    forms::{
        data::column_value::{column_value, null_value, whole_second},
        fields::upload::transaction::ReplacedFiles,
        form::Forms,
    },
    translation::t,
};

/// Creating the row or updating it: the rights and the floor differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowWrite {
    Create,
    Update,
}

/// Whether the write sets the model's secret columns. The admin never does;
/// a form of the site writes every field it declares, a password field only
/// as the hash it made, its `to_value` never giving the text typed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Secrets {
    Skip,
    Write,
}

/// The fields the write refused, with the reason, to show on the form.
pub(crate) type FieldErrors = Vec<(String, String)>;

/// The `ActiveModel` of `E` that `form` may write as `kind`. A column stays
/// `NotSet` when it is secret and `secrets` skips them, the key of an updated
/// row, not allowed by `rights`, or neither a field of the form nor a value
/// the code gave it through `add_value`.
pub(crate) fn changes<E: ModelMeta>(
    form: &Forms,
    rights: &ColumnRights,
    kind: RowWrite,
    secrets: Secrets,
) -> Result<E::ActiveModel, FieldErrors> {
    let mut model = <E::ActiveModel as ActiveModelTrait>::default();
    let mut errors = FieldErrors::new();
    for column in E::Column::iter() {
        let name = column.json_key();
        if (secrets == Secrets::Skip && E::SECRET.iter().any(|c| c.json_key() == name))
            || (kind == RowWrite::Update && is_primary_key::<E>(name))
        {
            continue;
        }
        let allowed = match kind {
            RowWrite::Create => rights.can_create(name),
            RowWrite::Update => rights.can_update(name),
        };
        let def = column.def();
        let read = match form.fields().get(name) {
            _ if !allowed => continue,
            Some(field) if field.is_locked() => continue,
            Some(field) => match field.to_value() {
                Ok(None) if field.keeps_when_empty() => continue,
                read => read,
            },
            None => match form.code_values.get(name) {
                Some(raw) if raw.is_empty() => Ok(None),
                Some(raw) => column_value(def.get_column_type(), raw).map(Some),
                None => continue,
            },
        };
        let value = match read {
            Ok(Some(value)) => value,
            Ok(None) if def.is_null() => match null_value(def.get_column_type()) {
                Some(null) => null,
                None => {
                    errors.push((
                        name.to_string(),
                        t(runique_i18n::keys::framework::forms::error::VALUE_UNCONVERTIBLE)
                            .into_owned(),
                    ));
                    continue;
                }
            },
            // Not nullable: the database keeps its value, or applies its
            // default, or refuses the insert.
            Ok(None) => continue,

            Err(message) => {
                errors.push((name.to_string(), message));
                continue;
            }
        };
        if model.try_set(column, value).is_err() {
            errors.push((
                name.to_string(),
                t(runique_i18n::keys::framework::forms::error::VALUE_UNCONVERTIBLE).into_owned(),
            ));
        }
    }

    if errors.is_empty() {
        Ok(model)
    } else {
        Err(errors)
    }
}

/// What `old` held in the text columns `model` sets to another value: the
/// stored files an update takes the place of, for the form's file fields
/// (`write_replacing_uploads`). Only a column this write really changes: one
/// the account's rights or a locked field left `NotSet` is never listed, so
/// its file is never removed.
pub(crate) fn replaced_files<E: EntityTrait>(
    old: &E::Model,
    model: &E::ActiveModel,
) -> ReplacedFiles {
    use sea_orm::{ActiveValue, ModelTrait, Value};

    E::Column::iter()
        .filter_map(|column| {
            let Value::String(Some(stored)) = old.get(column) else {
                return None;
            };
            let ActiveValue::Set(new) = model.get(column) else {
                return None;
            };
            let unchanged = matches!(&new, Value::String(Some(text)) if *text == stored);
            (!unchanged && !stored.trim().is_empty())
                .then(|| (column.json_key().to_string(), stored))
        })
        .collect()
}

/// Leaves `NotSet` each time column of `sent` (`Forms::sent_to_the_second`)
/// that differs from `old` only by the fraction of a second: the input doesn't
/// show it, so the page sends back a time nobody changed without it.
pub(crate) fn keep_fractions<E: EntityTrait>(
    old: &E::Model,
    model: &mut E::ActiveModel,
    sent: &[String],
) {
    use sea_orm::{ActiveValue, ModelTrait};

    for column in E::Column::iter() {
        if !sent.iter().any(|name| name.as_str() == column.json_key()) {
            continue;
        }
        let ActiveValue::Set(new) = model.get(column) else {
            continue;
        };
        let stored = old.get(column);
        if stored != new && whole_second(&stored) == Some(new) {
            model.not_set(column);
        }
    }
}

/// Gives each field of `form` the type of its column in `E`: it then validates
/// and reads as that column does. Untyped, an integer reads as `i64`, which an
/// `i32` column refuses whatever the value.
#[cfg(any(feature = "admin", test))]
pub(crate) fn type_fields<E: EntityTrait>(form: &mut Forms) {
    for column in E::Column::iter() {
        if let Some(field) = form.field_mut(column.json_key()) {
            field.apply_column_type(column.def().get_column_type());
        }
    }
}

fn is_primary_key<E: EntityTrait>(name: &str) -> bool {
    E::PrimaryKey::iter().any(|key| key.into_column().json_key() == name)
}

#[cfg(test)]
#[path = "tests/change.rs"]
mod tests;
