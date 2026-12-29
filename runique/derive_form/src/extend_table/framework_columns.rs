use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

pub enum PhantomType {
    Pk,
    String,
    Bool,
    I32,
    NaiveDateTime,
}

impl PhantomType {
    pub fn to_tokens(&self) -> TokenStream2 {
        match self {
            PhantomType::Pk => quote! { ::runique::schema::Pk },
            PhantomType::String => quote! { String },
            PhantomType::Bool => quote! { bool },
            PhantomType::I32 => quote! { i32 },
            PhantomType::NaiveDateTime => quote! { ::runique::chrono::NaiveDateTime },
        }
    }
}

pub enum PkColumn {
    Auto,
    NotPk,
}

/// How the column should be rendered and saved in the admin form.
pub enum FormWidget {
    /// Plain text input, always required.
    Text,
    /// Email input, always required.
    Email,
    /// The account's password, never a form field: a new account gets a
    /// random hash nobody knows (its owner sets theirs from the email link),
    /// an edit leaves it untouched. Changing it is the reset flow's job.
    Password,
    /// Boolean checkbox: absent in form data = false.
    Bool,
    /// Auto-managed timestamp, skipped in form and in ActiveModel.
    AutoDateTime,
    /// PK and junction columns, skipped entirely.
    Skip,
}

pub struct PhantomColumn {
    pub name: &'static str,
    pub ty: PhantomType,
    pub nullable: bool,
    pub pk: PkColumn,
    pub widget: FormWidget,
}

macro_rules! col {
    ($name:literal, $ty:expr, pk) => {
        PhantomColumn {
            name: $name,
            ty: $ty,
            nullable: false,
            pk: PkColumn::Auto,
            widget: FormWidget::Skip,
        }
    };
    ($name:literal, $ty:expr, null, $widget:expr) => {
        PhantomColumn {
            name: $name,
            ty: $ty,
            nullable: true,
            pk: PkColumn::NotPk,
            widget: $widget,
        }
    };
    ($name:literal, $ty:expr, $widget:expr) => {
        PhantomColumn {
            name: $name,
            ty: $ty,
            nullable: false,
            pk: PkColumn::NotPk,
            widget: $widget,
        }
    };
}

static EIHWAZ_USERS: &[PhantomColumn] = &[
    col!("id", PhantomType::Pk, pk),
    col!("username", PhantomType::String, FormWidget::Text),
    col!("email", PhantomType::String, FormWidget::Email),
    col!("password", PhantomType::String, FormWidget::Password),
    // Skip, like the ranks below: activating, deactivating or banning an
    // account goes through the gate's account rules (not oneself, not a higher
    // rank, only an account its owner activated), never a profile form. New
    // accounts start inactive (DB default), waiting for the owner's link.
    col!("is_active", PhantomType::Bool, FormWidget::Skip),
    // FormWidget::Skip (not Bool) on the three rank flags: a rank is never
    // a form field, generated or handwritten. The account page changes it
    // through `set_rank`. `create-superuser` sets `is_superuser` by a direct
    // insert. `write::insert` refuses `Set(true)` on these columns;
    // `write::update` refuses any `Set`. DB columns default to false
    // (table_runique/eihwaz_users.rs), so NotSet on create is a member; NotSet on
    // update leaves the existing value untouched.
    col!("is_director", PhantomType::Bool, FormWidget::Skip),
    col!("is_admin", PhantomType::Bool, FormWidget::Skip),
    col!("is_superuser", PhantomType::Bool, FormWidget::Skip),
    col!(
        "created_at",
        PhantomType::NaiveDateTime,
        null,
        FormWidget::AutoDateTime
    ),
    col!(
        "updated_at",
        PhantomType::NaiveDateTime,
        null,
        FormWidget::AutoDateTime
    ),
    // Set only by the owner's activation (`activate_account`), never by a form:
    // the database refuses `is_active` without it.
    col!(
        "activated_at",
        PhantomType::NaiveDateTime,
        null,
        FormWidget::Skip
    ),
    // Increased by the reset to close the account's sessions, never by a form.
    col!("session_version", PhantomType::I32, FormWidget::Skip),
];

static EIHWAZ_GROUPS: &[PhantomColumn] = &[
    col!("id", PhantomType::Pk, pk),
    col!("name", PhantomType::String, FormWidget::Text),
    col!("is_staff", PhantomType::Bool, FormWidget::Bool),
];

pub fn phantom_columns(table: &str) -> &'static [PhantomColumn] {
    match table {
        "eihwaz_users" => EIHWAZ_USERS,
        "eihwaz_groups" => EIHWAZ_GROUPS,
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use runique_cli::table_runique::{
        migrations_table::{create_eihwaz_groups_table, create_eihwaz_users_table},
        table_name::{GROUPS, USERS},
    };

    use super::*;

    fn known(table: &str) -> Vec<&'static str> {
        phantom_columns(table).iter().map(|c| c.name).collect()
    }

    // The accounts' columns are all known, in the order the table creates them:
    // a column added to the table and forgotten here makes this test fail.
    #[test]
    fn the_accounts_columns_are_those_of_the_table() {
        let columns: Vec<String> = create_eihwaz_users_table()
            .get_columns()
            .iter()
            .map(|c| c.get_column_name())
            .collect();
        assert_eq!(columns, known(USERS));
    }

    // Only the groups' columns a form writes are known: each is one of the table.
    #[test]
    fn each_group_column_is_one_of_the_table() {
        let columns: Vec<String> = create_eihwaz_groups_table()
            .get_columns()
            .iter()
            .map(|c| c.get_column_name())
            .collect();
        for name in known(GROUPS) {
            assert!(columns.iter().any(|c| c == name), "{GROUPS}.{name}");
        }
    }
}
