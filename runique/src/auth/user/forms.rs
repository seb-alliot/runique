//! `LoginAdmin`: admin login form with username/password fields.
use crate::{
    forms::{
        FormEntity, Forms,
        fields::text::TextField,
        traits::{
            model_form::ModelForm,
            runique_form::{FormAccess, RuniqueForm},
        },
    },
    impl_form_access,
    schema::ModelSchema,
    translation::t,
};

/// Admin login form provided by Runique.
///
/// Used automatically by `admin_login_post` in the admin router.
/// Developers don't need to touch this.
#[derive(serde::Serialize, Debug, Clone)]
#[serde(transparent)]
pub struct LoginAdmin {
    pub form: Forms,
}

impl FormAccess for LoginAdmin {
    fn register_fields(form: &mut Forms) {
        form.field(
            &TextField::text("username")
                .label(t(runique_i18n::keys::admin::common::label::USERNAME).as_ref())
                .required(),
        );

        form.field(
            &TextField::password("password")
                .label(t(runique_i18n::keys::admin::common::label::PASSWORD).as_ref())
                .required(),
        );
    }
    impl_form_access!();
}

impl RuniqueForm for LoginAdmin {}

/// An account as the staff edits it, from the `eihwaz_users` schema: its name
/// and email only. The password is its owner's, set from the email link;
/// ranks go through the gate.
#[derive(serde::Serialize, Debug, Clone)]
#[serde(transparent)]
pub struct UserModelForm {
    pub form: Forms,
}

impl ModelForm for UserModelForm {
    fn schema() -> &'static ModelSchema {
        crate::auth::user::schema()
    }
    fn fields() -> Option<&'static [&'static str]> {
        Some(&["username", "email"])
    }
}

impl FormAccess for UserModelForm {
    impl_form_access!(model);
}

impl RuniqueForm for UserModelForm {}

impl FormEntity for UserModelForm {
    type Entity = crate::auth::user::Entity;
}

/// A group as the staff edits it: its name, whether it opens the staff
/// summary, whether it is active. Its manager is never a field: the gate
/// sets it to whoever creates the group, and changes it only by a transfer.
#[derive(serde::Serialize, Debug, Clone)]
#[serde(transparent)]
pub struct GroupModelForm {
    pub form: Forms,
}

impl ModelForm for GroupModelForm {
    fn schema() -> &'static ModelSchema {
        crate::auth::permissions::group::schema()
    }
    fn fields() -> Option<&'static [&'static str]> {
        Some(&["name", "is_staff", "is_active"])
    }
}

impl FormAccess for GroupModelForm {
    impl_form_access!(model);
}

impl RuniqueForm for GroupModelForm {}

impl FormEntity for GroupModelForm {
    type Entity = crate::auth::permissions::group::Entity;
}

#[cfg(test)]
#[path = "tests/forms.rs"]
mod tests;
