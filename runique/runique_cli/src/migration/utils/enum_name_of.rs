use crate::migration::{data::enum_type::written_name, types::ParsedColumn};

/// The name of the enum `column` uses, as a migration writes it: the one
/// its model gives, or the name of the column.
pub(crate) fn enum_name_of(column: &ParsedColumn) -> String {
    written_name(column.enum_name.as_deref().unwrap_or(&column.name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_enum_is_named_by_the_model_or_by_the_column_in_lower_case() {
        let named = ParsedColumn {
            name: "Kind".into(),
            enum_name: Some("Genre".into()),
            ..Default::default()
        };
        assert_eq!(enum_name_of(&named), "genre");
        let exact = ParsedColumn {
            enum_name: Some("\"Genre\"".into()),
            ..named.clone()
        };
        assert_eq!(enum_name_of(&exact), "\"Genre\"");
        let unnamed = ParsedColumn {
            enum_name: None,
            ..named
        };
        assert_eq!(enum_name_of(&unnamed), "kind");
    }
}
