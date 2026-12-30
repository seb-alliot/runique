pub(crate) use runique_dsl::extend::ExtendDsl;

use proc_macro2::{Ident, TokenStream as TokenStream2};
use quote::{format_ident, quote};
use runique_dsl::{ast::FieldDef, form_field_to_field_def, pk_alias};

use super::{
    active_model_field::phantom_active_model_field,
    form_registration::{phantom_form_registration, table_to_form_ident},
};
use crate::{
    extend_table::framework_columns::{FormWidget, PhantomColumn, PkColumn, phantom_columns},
    model::{
        entity::{
            active_model::{generate_active_model_behavior, generated_key},
            entity_struct::{generate_model_debug, generate_model_field, is_secret, skip_secret},
        },
        enum_types::{enum_columns, generate_enum_defs, generate_enum_label_resolver},
        form::{form_field::generate_form_field_decl, model_form::generate_form},
        form_values::field_value::{field_from_form, field_from_partial},
        list_tables::generate_admin_lists,
        pascal_ident::ident_pascal,
        schema::columns::generate_column,
    },
};

// ── Code generation ──────────────────────────────────────────────────────────

/// Generates a complete SeaORM entity (Model + Relation + ActiveModelBehavior)
/// plus a ModelForm, from the phantom base columns + user-declared extended columns.
pub(crate) fn generate_entity(dsl: &ExtendDsl) -> TokenStream2 {
    let base = phantom_columns(&dsl.table);
    // Extended columns go through the same generators as `model!{}` fields:
    // same Rust type, same conversion, same form field.
    let extended: Vec<FieldDef> = dsl.fields.iter().map(form_field_to_field_def).collect();

    let enum_defs = generate_enum_defs(&dsl.enums);
    let enum_labels = generate_enum_label_resolver(enum_columns(&extended));
    let model = generate_model(&dsl.table, base, &extended);
    let behavior = generate_active_model_behavior(&extended, &[], None, account_dates(&dsl.table));
    // extend!{} refuses list fields: the admin calls these, they do nothing.
    let admin_lists = generate_admin_lists(&[]);
    let form_values = generate_form_values(base, &extended);
    let model_meta = generate_model_meta(&dsl.table, &secret_columns(base, &extended));
    let form = generate_extended_form(dsl, base);

    quote! {
        #enum_defs
        #enum_labels
        #model
        #behavior
        #admin_lists
        #form_values
        #model_meta
        #form

        pub const UNIQUE_FIELDS: &[&str] = &[];
    }
}

/// The `Model` struct, its `Debug` and its empty `Relation`.
fn generate_model(table: &str, base: &[PhantomColumn], extended: &[FieldDef]) -> TokenStream2 {
    let phantom_fields = base.iter().map(phantom_model_field);
    let extended_fields = extended.iter().map(generate_model_field);
    let base_names: Vec<(Ident, bool)> = base
        .iter()
        .map(|col| (format_ident!("{}", col.name), is_password(col)))
        .collect();
    let model_debug = generate_model_debug(
        base_names
            .iter()
            .map(|(name, secret)| (name, *secret))
            .chain(extended.iter().map(|f| (&f.name, is_secret(f)))),
    );

    quote! {
        #[derive(
            Clone, PartialEq,
            ::runique::sea_orm::DeriveEntityModel,
            ::runique::serde::Serialize,
            ::runique::serde::Deserialize,
        )]
        #[serde(crate = "::runique::serde")]
        #[sea_orm(table_name = #table)]
        pub struct Model {
            #(#phantom_fields)*
            #(#extended_fields)*
        }

        #model_debug

        #[derive(Copy, Clone, Debug, ::runique::sea_orm::EnumIter, ::runique::sea_orm::DeriveRelation)]
        pub enum Relation {}
    }
}

/// One of the framework's own columns, in the `Model` struct.
fn phantom_model_field(col: &PhantomColumn) -> TokenStream2 {
    let name = format_ident!("{}", col.name);
    let base_ty = col.ty.to_tokens();
    let ty = if col.nullable {
        quote! { Option<#base_ty> }
    } else {
        base_ty
    };
    match col.pk {
        // The id is the `Pk` alias, and SeaORM's derive macro infers
        // `auto_increment` from the literal type name — it can't see
        // through an alias, so it silently defaults to `false`.
        PkColumn::Auto => {
            let auto_increment = pk_alias().auto_increments();
            quote! {
                #[sea_orm(primary_key, auto_increment = #auto_increment)]
                pub #name: #ty,
            }
        }
        PkColumn::NotPk => {
            let secret_attr = is_password(col).then(|| skip_secret(col.nullable));
            quote! {
                #secret_attr
                pub #name: #ty,
            }
        }
    }
}

fn is_password(col: &PhantomColumn) -> bool {
    matches!(col.widget, FormWidget::Password)
}

/// The base table's password and the extended ones: the admin never touches
/// them, as in `model!{}`.
fn secret_columns(base: &[PhantomColumn], extended: &[FieldDef]) -> Vec<Ident> {
    base.iter()
        .filter(|col| is_password(col))
        .map(|col| ident_pascal(&format_ident!("{}", col.name)))
        .chain(
            extended
                .iter()
                .filter(|f| is_secret(f))
                .map(|f| ident_pascal(&f.name)),
        )
        .collect()
}

/// Same dates as the accounts' own entity: its `before_save` doesn't run here.
fn account_dates(table: &str) -> Option<TokenStream2> {
    (table == "eihwaz_users").then(|| {
        quote! {
            let now = ::runique::chrono::Utc::now().naive_utc();
            if insert && !self.created_at.is_set() {
                self.created_at = ::runique::sea_orm::ActiveValue::Set(::std::option::Option::Some(now));
            }
            if !self.updated_at.is_set() {
                self.updated_at = ::runique::sea_orm::ActiveValue::Set(::std::option::Option::Some(now));
            }
        }
    })
}

/// Form data to `ActiveModel`: `admin_from_form` writes every column,
/// `admin_partial_update` only those sent.
fn generate_form_values(base: &[PhantomColumn], extended: &[FieldDef]) -> TokenStream2 {
    // Both extendable tables have an `id` of the `Pk` alias. A UUID or a text
    // is never counted by the database: a fresh one is generated here.
    let id_ty = quote! { ::runique::schema::Pk };
    let new_id = generated_key(pk_alias()).map_or_else(
        || quote! { ::runique::sea_orm::ActiveValue::NotSet },
        |value| quote! { ::runique::sea_orm::ActiveValue::Set(#value) },
    );
    let phantom_am_fields = base
        .iter()
        .filter_map(|col| phantom_active_model_field(col, false));
    let phantom_am_fields_partial = base
        .iter()
        .filter_map(|col| phantom_active_model_field(col, true));
    let full_assignments = extended.iter().filter_map(field_from_form);
    let partial_assignments = extended.iter().filter_map(field_from_partial);

    quote! {
        #[allow(clippy::needless_update)]
        pub fn admin_from_form(
            __data: &::std::collections::HashMap<::std::string::String, ::std::string::String>,
            __id: ::std::option::Option<#id_ty>,
        ) -> ::std::result::Result<ActiveModel, ::runique::forms::FormDataError> {
            ::std::result::Result::Ok(ActiveModel {
                id: match __id {
                    ::std::option::Option::Some(pk) => ::runique::sea_orm::ActiveValue::Unchanged(pk),
                    ::std::option::Option::None => #new_id,
                },
                #(#phantom_am_fields)*
                #(#full_assignments)*
                ..::std::default::Default::default()
            })
        }

        #[allow(clippy::needless_update)]
        pub fn admin_partial_update(
            __data: &::std::collections::HashMap<::std::string::String, ::std::string::String>,
            __id: #id_ty,
        ) -> ::std::result::Result<ActiveModel, ::runique::forms::FormDataError> {
            ::std::result::Result::Ok(ActiveModel {
                id: ::runique::sea_orm::ActiveValue::Unchanged(__id),
                #(#phantom_am_fields_partial)*
                #(#partial_assignments)*
                ..::std::default::Default::default()
            })
        }
    }
}

/// The form: the framework's own columns first, then the extended ones.
fn generate_extended_form(dsl: &ExtendDsl, base: &[PhantomColumn]) -> TokenStream2 {
    let phantom_registrations = base.iter().filter_map(phantom_form_registration);
    let extended_registrations = dsl
        .fields
        .iter()
        .map(|ff| generate_form_field_decl(ff, &dsl.enums));
    generate_form(
        &table_to_form_ident(&dsl.table),
        &quote! {
            #(#phantom_registrations)*
            #(#extended_registrations)*
        },
    )
}

/// `ModelMeta` of an extended framework table: the base table's own rules,
/// copied, never weakened: extending the accounts adds columns, not powers.
/// The admin rejects at boot an accounts model that lacks them anyway.
fn generate_model_meta(table: &str, secrets: &[Ident]) -> TokenStream2 {
    let rules = match table {
        "eihwaz_users" => quote! {
            const KEY: &'static str = "users";
            const IS_ACCOUNT_TABLE: bool = true;
            const IS_FRAMEWORK_TABLE: bool = true;
            const LABEL: Option<Column> = Some(Column::Username);
        },

        "eihwaz_groups" => quote! {
            const KEY: &'static str = "groups";
            const IS_FRAMEWORK_TABLE: bool = true;
        },
        other => quote! {
            const KEY: &'static str = #other;
        },
    };
    quote! {
        impl ::runique::auth::model_meta::ModelMeta for Entity {
            #rules
            const SECRET: &'static [Column] = &[#(Column::#secrets),*];
            type Form = Form;
            fn schema() -> &'static ::runique::schema::ModelSchema {
                self::schema()
            }
        }
    }
}

/// Generates `pub fn schema() -> &'static ModelSchema { ... }` from the parsed DSL.
pub(crate) fn generate_schema_fn(dsl: &ExtendDsl) -> TokenStream2 {
    let table = &dsl.table;
    let pk_name = crate::extend_table::framework_columns::phantom_columns(table)
        .iter()
        .find(|c| matches!(c.pk, crate::extend_table::framework_columns::PkColumn::Auto))
        .map_or("id", |c| c.name);

    let col_defs: Vec<TokenStream2> = dsl
        .fields
        .iter()
        .map(|ff| generate_column(&form_field_to_field_def(ff), &dsl.enums))
        .collect();

    quote! {
        /// The primary key's column: the database sets it, `#[form]` refuses it.
        pub const PRIMARY_KEY: &str = #pk_name;
        pub fn schema() -> &'static ::runique::schema::ModelSchema {
            static SCHEMA: ::std::sync::LazyLock<::runique::schema::ModelSchema> =
                ::std::sync::LazyLock::new(|| {
                    ::runique::schema::ModelSchema::new(#table)
                        .table_name(#table)
                        #(#col_defs)*
                });
            &SCHEMA
        }
    }
}

#[cfg(test)]
mod tests {
    use runique_cli::table_runique::{resource_key, table_name};

    use super::generate_model_meta;

    // `extend!{}` accepts the tables by the names the command creates them with.
    #[test]
    fn the_extended_tables_are_those_of_the_command() {
        assert_eq!(
            crate::extend_table::extend_output::FRAMEWORK_TABLES,
            [table_name::USERS, table_name::GROUPS]
        );
    }

    // An extended table keeps the resource key of the framework's own, and the
    // accounts stay the accounts table.
    #[test]
    fn an_extended_table_keeps_its_key() {
        let users = generate_model_meta(table_name::USERS, &[]).to_string();
        assert!(
            users.contains(&format!("\"{}\"", resource_key::USERS)),
            "{users}"
        );
        assert!(users.contains("IS_ACCOUNT_TABLE"), "{users}");
        let groups = generate_model_meta(table_name::GROUPS, &[]).to_string();
        assert!(
            groups.contains(&format!("\"{}\"", resource_key::GROUPS)),
            "{groups}"
        );
    }
}
