//! The value of one of the framework's own columns, for the `ActiveModel`.
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};

use crate::extend_table::framework_columns::{FormWidget, PhantomColumn};

/// Generates the ActiveModel assignment for a phantom column.
/// Returns None for Skip / AutoDateTime (left to `..Default::default()`).
/// `partial = true` → use `NotSet` when the key is absent (for `admin_partial_update`).
pub(crate) fn phantom_active_model_field(
    col: &PhantomColumn,
    partial: bool,
) -> Option<TokenStream2> {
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
