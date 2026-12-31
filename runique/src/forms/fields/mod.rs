//! Form field types: text, number, boolean, choice, datetime, file, media, binary, hidden, special,
//! captcha.

// Defined before the modules below so they all see it.
/// What every field type repeats: access to its `base` config and, unless the
/// field is never shown, the `label` builder.
macro_rules! field_base {
    (@label) => {
        /// Overrides the auto-generated label.
        pub fn label(mut self, label: &str) -> Self {
            self.base.label = label.to_string();
            self
        }
    };
    (@required) => {
        /// Marks the field as required: left empty, it fails validation.
        pub fn required(mut self) -> Self {
            $crate::forms::traits::form_field::FormField::set_required(&mut self, true, None);
            self
        }
    };
    (@placeholder) => {
        /// Sets the HTML `placeholder` attribute.
        pub fn placeholder(mut self, placeholder: &str) -> Self {
            $crate::forms::traits::form_field::FormField::set_placeholder(&mut self, placeholder);
            self
        }
    };
    ($field:ty) => {
        impl $crate::forms::traits::form_field::FieldAccess for $field {
            fn get_field_config(&self) -> &$crate::forms::config::field_config::FieldConfig {
                &self.base
            }

            fn get_field_config_mut(&mut self) -> &mut $crate::forms::config::field_config::FieldConfig {
                &mut self.base
            }
        }
    };
    ($field:ty, $($builder:ident),+) => {
        field_base!($field);

        impl $field {
            $(field_base!(@$builder);)+
        }
    };
}

/// The two methods of a field whose value is stored as the text it holds.
macro_rules! stored_as_text {
    () => {
        fn accepts_column(&self, column: &sea_orm::sea_query::ColumnType) -> bool {
            $crate::forms::data::column_family::is_text(column)
        }

        fn to_value(&self) -> Result<Option<sea_orm::Value>, String> {
            $crate::forms::fields::read_text_field(&self.base)
        }
    };
}

pub mod binary;
pub mod boolean;
pub mod captcha;
pub mod choice;
pub mod datetime;
pub mod file;
pub mod hidden;
pub mod media;
pub mod number;
mod password;
mod read_text_field;
pub mod special;
pub mod text;
pub mod upload;

pub use binary::*;
pub use boolean::*;
pub use captcha::*;
pub use choice::*;
pub use datetime::*;
pub use file::*;
pub use hidden::*;
pub use media::*;
pub use number::*;
pub(crate) use read_text_field::read_text_field;
pub use special::*;
pub use text::*;
pub use upload::*;
