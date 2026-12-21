use crate::migration::data::{
    enum_type::written_name,
    enum_value::{create::CreateEnumValue, place_list},
    runtime_call, text, texts,
};

/// The value taken out of its enum, through Runique. The migration says its
/// name, which the value the rows take is given under, and the values they
/// can take.
pub(crate) fn write(added: &CreateEnumValue) -> String {
    runtime_call(
        "remove_enum_value",
        &[
            "self.name()".to_string(),
            text(&written_name(&added.enum_name)),
            text(&added.value),
            texts(&added.former_values),
            place_list(&added.places),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::types::EnumPlace;

    #[test]
    fn the_call_names_the_migration_the_values_that_stay_and_the_places() {
        assert_eq!(
            write(&CreateEnumValue {
                enum_name: "Genre".into(),
                value: "Conte".into(),
                former_values: vec!["Roman".into(), "Essai".into()],
                places: vec![EnumPlace {
                    table: "books".into(),
                    column: "genre".into(),
                }],
            }),
            "        runique_cli::migration::runtime::remove_enum_value(manager, self.name(), \"genre\", \"Conte\", &[\"Roman\", \"Essai\"], &[(\"books\", \"genre\")]).await?;\n\n"
        );
    }
}
