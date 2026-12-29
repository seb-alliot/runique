//! The framework's own columns, added to the form of the extended table.
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};

use crate::extend_table::framework_columns::{FormWidget, PhantomColumn};

pub(crate) fn table_to_form_ident(table: &str) -> proc_macro2::Ident {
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
pub(crate) fn phantom_form_registration(col: &PhantomColumn) -> Option<TokenStream2> {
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
