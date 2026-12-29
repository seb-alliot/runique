use proc_macro2::{Ident, TokenStream as TokenStream2};
use quote::{format_ident, quote};
pub(crate) use runique_dsl::extend::ExtendDsl;
use runique_dsl::{ast::FieldDef, form_field_to_field_def};

use crate::{
    model::{
        ast::{EnumDef, FormFieldAttr, FormFieldDecl, FormFieldType},
        generator::{
            field_from_form, field_from_partial, generate_column, generate_enum_defs,
            generate_form_field_decl,
        },
        utils::{generate_model_debug, generate_model_field, ident_pascal, is_secret, skip_secret},
    },
    registry::{FormWidget, PhantomColumn, PkColumn, phantom_columns},
};

// ── Code generation ──────────────────────────────────────────────────────────

/// Resolves the `EnumDef` a choice/radio field refers to via its `[enum(Name)]` attr.
fn field_enum_def<'a>(ff: &FormFieldDecl, enums: &'a [EnumDef]) -> Option<&'a EnumDef> {
    if !matches!(
        ff.field_type,
        FormFieldType::Choice | FormFieldType::Radio | FormFieldType::Checkbox
    ) {
        return None;
    }
    ff.attrs.iter().find_map(|a| {
        if let FormFieldAttr::EnumRef(id) = a {
            enums.iter().find(|e| e.name == *id)
        } else {
            None
        }
    })
}

fn table_to_form_ident(table: &str) -> proc_macro2::Ident {
    let pascal: String = table
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect();
    format_ident!("{}ModelForm", pascal)
}

fn phantom_label(name: &str) -> String {
    let s = name.replace('_', " ");
    let mut chars = s.chars();
    match chars.next() {
        None => s,
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

/// Generates `form.field(...)` for a phantom column based on its FormWidget.
/// Returns None for Skip / AutoDateTime columns.
fn phantom_form_registration(col: &PhantomColumn) -> Option<TokenStream2> {
    let name = col.name;
    let label = phantom_label(name);
    match &col.widget {
        FormWidget::Text => Some(quote! {
            form.field(&::runique::forms::fields::TextField::text(#name).label(#label).required());
        }),
        FormWidget::Email => Some(quote! {
            form.field(&::runique::forms::fields::TextField::email(#name).label(#label).required());
        }),
        // Never typed in a form: see `FormWidget::Password`.
        FormWidget::Password => None,
        FormWidget::Bool => Some(quote! {
            form.field(&::runique::forms::fields::BooleanField::new(#name).label(#label));
        }),
        FormWidget::AutoDateTime | FormWidget::Skip => None,
    }
}

/// Generates the ActiveModel assignment for a phantom column.
/// Returns None for Skip / AutoDateTime (left to `..Default::default()`).
/// `partial = true` → use `NotSet` when the key is absent (for `admin_partial_update`).
fn phantom_active_model_field(col: &PhantomColumn, partial: bool) -> Option<TokenStream2> {
    let name = format_ident!("{}", col.name);
    let name_str = col.name;
    match &col.widget {
        FormWidget::Skip | FormWidget::AutoDateTime => None,
        // Whatever the request carries: a new account gets a password nobody
        // knows, an edit leaves the stored hash alone.
        FormWidget::Password if partial => Some(quote! {
            #name: ::runique::sea_orm::ActiveValue::NotSet,
        }),
        FormWidget::Password => Some(quote! {
            #name: ::runique::sea_orm::ActiveValue::Set(
                ::runique::forms::data::form_data::unknown_password(#name_str)?
            ),
        }),
        // Read like a `model!` boolean: a forged value (`banana`) is refused,
        // never taken for `false`.
        FormWidget::Bool => {
            if partial {
                Some(quote! {
                    #name: match ::runique::forms::data::form_data::read(
                        __data,
                        #name_str,
                        |v: &str| ::runique::forms::data::column_value::parse_bool(v),
                    )? {
                        Some(v) => ::runique::sea_orm::ActiveValue::Set(v),
                        None => ::runique::sea_orm::ActiveValue::NotSet,
                    },
                })
            } else {
                Some(quote! {
                    #name: ::runique::sea_orm::ActiveValue::Set(
                        ::runique::forms::data::form_data::read(
                            __data,
                            #name_str,
                            |v: &str| ::runique::forms::data::column_value::parse_bool(v),
                        )?
                        .unwrap_or(false)
                    ),
                })
            }
        }
        FormWidget::Text | FormWidget::Email => {
            if partial {
                Some(quote! {
                    #name: match __data.get(#name_str) {
                        Some(v) => ::runique::sea_orm::ActiveValue::Set(v.trim().to_string()),
                        None => ::runique::sea_orm::ActiveValue::NotSet,
                    },
                })
            } else {
                Some(quote! {
                    #name: ::runique::sea_orm::ActiveValue::Set(
                        __data.get(#name_str).map(|v| v.trim().to_string()).unwrap_or_default()
                    ),
                })
            }
        }
    }
}

/// Generates a complete SeaORM entity (Model + Relation + ActiveModelBehavior)
/// plus a ModelForm, from the phantom base columns + user-declared extended columns.
pub(crate) fn generate_entity(dsl: &ExtendDsl) -> TokenStream2 {
    let table = &dsl.table;
    let base_cols = phantom_columns(table);

    // Both extendable tables have an `id` of the `Pk` alias (i32/i64/Uuid/
    // String depending on `big-pk`/`pk-uuid`/`pk-string`). Under the last two
    // there is no DB auto-increment to fall back on: a fresh id is generated
    // here.
    let id_ty = quote! { ::runique::schema::Pk };
    let id_none_arm = if cfg!(feature = "pk-uuid") {
        quote! {
            ::std::option::Option::None => ::runique::sea_orm::ActiveValue::Set(::runique::uuid::Uuid::now_v7()),
        }
    } else if cfg!(feature = "pk-string") {
        quote! {
            ::std::option::Option::None => ::runique::sea_orm::ActiveValue::Set(::runique::uuid::Uuid::now_v7().to_string()),
        }
    } else {
        quote! {
            ::std::option::Option::None => ::runique::sea_orm::ActiveValue::NotSet,
        }
    };

    let phantom_fields: Vec<TokenStream2> = base_cols
        .iter()
        .map(|col| {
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
                    let auto_increment = !cfg!(any(feature = "pk-uuid", feature = "pk-string"));
                    quote! {
                        #[sea_orm(primary_key, auto_increment = #auto_increment)]
                        pub #name: #ty,
                    }
                }
                PkColumn::NotPk => {
                    let secret_attr = matches!(col.widget, FormWidget::Password)
                        .then(|| skip_secret(col.nullable));
                    quote! {
                        #secret_attr
                        pub #name: #ty,
                    }
                }
            }
        })
        .collect();

    // Extended columns go through the same generators as `model!{}` fields:
    // same Rust type, same conversion, same form field.
    let extended_defs: Vec<FieldDef> = dsl.fields.iter().map(form_field_to_field_def).collect();
    // Same dates as the accounts' own entity: its `before_save` doesn't run here.
    let account_dates = (table == "eihwaz_users").then(|| {
        quote! {
            let now = ::runique::chrono::Utc::now().naive_utc();
            if insert && !self.created_at.is_set() {
                self.created_at = ::runique::sea_orm::ActiveValue::Set(::std::option::Option::Some(now));
            }
            if !self.updated_at.is_set() {
                self.updated_at = ::runique::sea_orm::ActiveValue::Set(::std::option::Option::Some(now));
            }
        }
    });
    let behavior = crate::model::utils::generate_active_model_behavior(
        &extended_defs,
        &[],
        None,
        account_dates,
    );
    let extended_fields: Vec<TokenStream2> =
        extended_defs.iter().map(generate_model_field).collect();

    let base_names: Vec<(Ident, bool)> = base_cols
        .iter()
        .map(|col| {
            (
                format_ident!("{}", col.name),
                matches!(col.widget, FormWidget::Password),
            )
        })
        .collect();
    let model_debug = generate_model_debug(
        base_names
            .iter()
            .map(|(name, secret)| (name, *secret))
            .chain(extended_defs.iter().map(|f| (&f.name, is_secret(f)))),
    );
    // The base table's password and the extended ones: the admin never
    // touches them, as in `model!{}`.
    let secrets: Vec<Ident> = base_names
        .iter()
        .filter(|(_, secret)| *secret)
        .map(|(name, _)| ident_pascal(name))
        .chain(
            extended_defs
                .iter()
                .filter(|f| is_secret(f))
                .map(|f| ident_pascal(&f.name)),
        )
        .collect();

    let form_name = table_to_form_ident(table);

    // Form: phantom columns first, then extended
    let phantom_registrations: Vec<TokenStream2> = base_cols
        .iter()
        .filter_map(phantom_form_registration)
        .collect();
    let extended_registrations: Vec<TokenStream2> = dsl
        .fields
        .iter()
        .map(|ff| generate_form_field_decl(ff, &dsl.enums))
        .collect();

    // ActiveModel: phantom columns + extended columns
    // Two versions: full (admin_from_form) vs partial (admin_partial_update)
    let phantom_am_fields: Vec<TokenStream2> = base_cols
        .iter()
        .filter_map(|col| phantom_active_model_field(col, false))
        .collect();
    let phantom_am_fields_partial: Vec<TokenStream2> = base_cols
        .iter()
        .filter_map(|col| phantom_active_model_field(col, true))
        .collect();
    let full_assignments: Vec<TokenStream2> =
        extended_defs.iter().filter_map(field_from_form).collect();
    let partial_assignments: Vec<TokenStream2> = extended_defs
        .iter()
        .filter_map(field_from_partial)
        .collect();

    let enum_defs = generate_enum_defs(&dsl.enums);

    // Same enum-label resolver as `model!` (admin display layer). No-op if no enum.
    let enum_label_resolvers: Vec<TokenStream2> = dsl
        .fields
        .iter()
        .filter_map(|ff| {
            let def = field_enum_def(ff, &dsl.enums)?;
            let col = ff.name.to_string();
            let ename = &def.name;
            Some(quote! {
                {
                    let current = row
                        .get(#col)
                        .and_then(|v| v.as_str())
                        .map(::std::string::ToString::to_string);
                    if let Some(s) = current
                        && let Ok(e) = <#ename as ::std::str::FromStr>::from_str(&s)
                    {
                        row[#col] = ::runique::serde_json::Value::String(
                            ::std::string::ToString::to_string(&e),
                        );
                    }
                }
            })
        })
        .collect();

    // extend!{} refuses list fields: the admin calls these, they do nothing.
    let admin_lists = crate::model::generator::generate_admin_lists(&[]);
    let model_meta = generate_model_meta(table, &secrets);

    quote! {
        #enum_defs

        pub fn apply_enum_labels(row: &mut ::runique::serde_json::Value) {
            let _ = &row;
            #(#enum_label_resolvers)*
        }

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

        #behavior

        #admin_lists

        #[allow(clippy::needless_update)]
        pub fn admin_from_form(
            __data: &::std::collections::HashMap<::std::string::String, ::std::string::String>,
            __id: ::std::option::Option<#id_ty>,
        ) -> ::std::result::Result<ActiveModel, ::runique::forms::FormDataError> {
            ::std::result::Result::Ok(ActiveModel {
                id: match __id {
                    ::std::option::Option::Some(pk) => ::runique::sea_orm::ActiveValue::Unchanged(pk),
                    #id_none_arm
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

        #model_meta

        pub type Form = #form_name;

        #[derive(::runique::serde::Serialize, Debug, Clone)]
        #[serde(crate = "::runique::serde")]
        pub struct #form_name {
            pub form: ::runique::forms::Forms,
        }

        impl ::runique::forms::traits::runique_form::RuniqueForm for #form_name {}
        impl ::runique::forms::FormEntity for #form_name {
            type Entity = Entity;
        }


        impl ::runique::forms::traits::runique_form::FormAccess for #form_name {
            fn register_fields(form: &mut ::runique::forms::Forms) {
                #(#phantom_registrations)*
                #(#extended_registrations)*
            }
            fn from_form(form: ::runique::forms::Forms) -> Self {
                Self { form }
            }
            fn forms(&self) -> &::runique::forms::Forms {
                &self.form
            }
            fn forms_mut(&mut self) -> &mut ::runique::forms::Forms {
                &mut self.form
            }
        }

        pub const UNIQUE_FIELDS: &[&str] = &[];
    }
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

        "eihwaz_groupes" => quote! {
            const KEY: &'static str = "groupes";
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
            fn schema() -> ::runique::schema::ModelSchema {
                self::schema()
            }
        }
    }
}

/// Generates `pub fn schema() -> ModelSchema { ... }` from the parsed DSL.
pub(crate) fn generate_schema_fn(dsl: &ExtendDsl) -> TokenStream2 {
    let table = &dsl.table;
    let pk_name = crate::registry::phantom_columns(table)
        .iter()
        .find(|c| matches!(c.pk, crate::registry::PkColumn::Auto))
        .map_or("id", |c| c.name);

    let col_defs: Vec<TokenStream2> = dsl
        .fields
        .iter()
        .map(|ff| generate_column(&form_field_to_field_def(ff), &dsl.enums))
        .collect();

    quote! {
        /// The primary key's column: the database sets it, `#[form]` refuses it.
        pub const PRIMARY_KEY: &str = #pk_name;
        pub fn schema() -> ::runique::schema::ModelSchema {
            ::runique::schema::ModelSchema::new(#table)
                .table_name(#table)
                #(#col_defs)*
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
            crate::FRAMEWORK_TABLES,
            [table_name::USERS, table_name::GROUPES]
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
        let groupes = generate_model_meta(table_name::GROUPES, &[]).to_string();
        assert!(
            groupes.contains(&format!("\"{}\"", resource_key::GROUPES)),
            "{groupes}"
        );
    }
}
