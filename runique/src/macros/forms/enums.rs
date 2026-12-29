//! Macro `define_enum_field!`: generates the `Field` enum with one variant per field type.

/// Generates the `Field` enum with one variant per registered field type,
/// plus a `From<$field_type> for GenericField` impl for each variant so any
/// field type can be wrapped into a `GenericField` with `.into()`, and
/// `as_field` / `as_field_mut`, the wrapped field whatever its type.
#[macro_export]
macro_rules! define_enum_field {
    (
        $(
            $(#[$attr:meta])*
            $variant:ident => $field_type:ty
        ),* $(,)?
    ) => {
        #[derive(Clone, Debug, Serialize)]
        pub enum GeneratedField {
            $(
                $(#[$attr])*
                $variant($field_type),
            )*
        }

        impl GeneratedField {
            /// The wrapped field.
            pub(crate) fn as_field(&self) -> &dyn $crate::forms::traits::form_field::FormField {
                match self {
                    $(Self::$variant(field) => field,)*
                }
            }

            /// The wrapped field, to change it.
            pub(crate) fn as_field_mut(
                &mut self,
            ) -> &mut dyn $crate::forms::traits::form_field::FormField {
                match self {
                    $(Self::$variant(field) => field,)*
                }
            }
        }

        $(
            impl From<$field_type> for GenericField {
                fn from(f: $field_type) -> Self {
                    GenericField { field: GeneratedField::$variant(f) }
                }
            }
        )*
    };
}
