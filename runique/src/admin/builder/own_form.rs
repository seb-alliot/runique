//! The forms Runique's own admin buttons send, for a row or a list of `E`: with
//! their CSRF token and their name, but not the fields of the model's form.
use std::marker::PhantomData;

use crate::{
    auth::model_meta::ModelMeta,
    forms::{
        FormEntity,
        fields::HiddenField,
        form::Forms,
        traits::runique_form::{FormAccess, RuniqueForm},
    },
};

/// The selected rows' keys, comma-separated.
pub(crate) const BULK_IDS: &str = "ids";
/// `delete`, or `a<n>`: the list's `n`-th declared action.
pub(crate) const BULK_ACTION: &str = "bulk_action";

/// The form a grouped action sends, from the list's bar.
pub(crate) type BulkForm<E> = OwnForm<E, Bulk>;

/// The form a confirmation sends (delete a row, reset a password). The model's
/// form can't serve: its required fields would fail a bare confirm button.
pub(crate) type ConfirmForm<E> = OwnForm<E, Confirm>;

/// The fields of an [`OwnForm`].
pub(crate) trait OwnFields {
    fn register(form: &mut Forms);
}

/// The selected rows' keys and the action.
pub(crate) struct Bulk;

impl OwnFields for Bulk {
    fn register(form: &mut Forms) {
        form.field(&HiddenField::new(BULK_IDS));
        form.field(&HiddenField::new(BULK_ACTION));
    }
}

/// No field.
pub(crate) struct Confirm;

impl OwnFields for Confirm {
    fn register(_form: &mut Forms) {}
}

pub(crate) struct OwnForm<E, F> {
    form: Forms,
    kind: PhantomData<fn() -> (E, F)>,
}

impl<E: ModelMeta, F: OwnFields> FormAccess for OwnForm<E, F> {
    fn register_fields(form: &mut Forms) {
        F::register(form);
    }
    fn from_form(form: Forms) -> Self {
        Self {
            form,
            kind: PhantomData,
        }
    }
    fn forms(&self) -> &Forms {
        &self.form
    }
    fn forms_mut(&mut self) -> &mut Forms {
        &mut self.form
    }
}

impl<E: ModelMeta, F: OwnFields> RuniqueForm for OwnForm<E, F> {}

impl<E: ModelMeta, F: OwnFields> FormEntity for OwnForm<E, F> {
    type Entity = E;
}
