//! A value taken out of an enum, at the guard itself.
use runique_i18n::keys::cli::makemigrations::error as key;

use super::super::*;
use crate::utils::{About, Refusal};

fn enum_table(table: &str, column: &str, of: &str, values: &[&str]) -> ParsedSchema {
    ParsedSchema {
        table_name: table.into(),
        columns: vec![ParsedColumn {
            name: column.into(),
            enum_name: Some(of.into()),
            enum_string_values: values.iter().map(|value| value.to_string()).collect(),
            ..ParsedColumn::default()
        }],
        ..ParsedSchema::default()
    }
}

fn value_out(enum_name: &str, value: &str, change_to: Option<&str>) -> Delete {
    Delete::EnumValue(DeleteEnumValue {
        enum_name: enum_name.into(),
        value: value.into(),
        change_to: change_to.map(str::to_string),
        places: Vec::new(),
    })
}

fn guard(
    models: Vec<ParsedSchema>,
    extensions: Vec<ParsedSchema>,
    removed: Vec<Delete>,
) -> anyhow::Result<()> {
    use crate::migration::{
        builder_data::read::ReadState,
        utils::treat::destructive::validate::enum_value_without_change,
    };
    let state = ReadState {
        models,
        extensions,
        ..ReadState::default()
    };
    enum_value_without_change(&state, &deleted_of(removed))
}

// A value that leaves, with no replacement, is refused when a column of a
// model or of an `extend!{}` block uses its enum, whatever the casing of the
// name the column gives it; every such column is named, models first.
#[test]
fn a_removed_value_is_refused_when_a_column_uses_its_enum() {
    let error = guard(
        vec![enum_table("books", "genre", "Genre", &["Roman"])],
        vec![enum_table("eihwaz_users", "style", "Genre", &["Roman"])],
        vec![value_out("genre", "Poesie", None)],
    )
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        tf(
            key::ENUM_VALUE_WITHOUT_CHANGE,
            &[
                "Poesie",
                "genre",
                "books.genre, eihwaz_users.style",
                "Poesie"
            ]
        )
    );
    assert_eq!(Refusal::about_of(&error), [About::Enum("genre".into())]);
}

// The other side: a value that goes with a replacement, a value of an enum no
// column uses, a column that is no enum column, and a couple that is not a
// value, pass. An unused value never hides a used one that comes after it.
#[test]
fn a_removed_value_passes_when_it_is_merged_or_no_column_uses_it() {
    let books = || vec![enum_table("books", "genre", "Genre", &["Roman"])];

    guard(
        books(),
        vec![],
        vec![value_out("genre", "Poesie", Some("Roman"))],
    )
    .unwrap();
    guard(books(), vec![], vec![value_out("mood", "Calm", None)]).unwrap();
    guard(vec![], vec![], vec![value_out("genre", "Poesie", None)]).unwrap();

    let no_enum = ParsedSchema {
        table_name: "books".into(),
        columns: vec![ParsedColumn {
            name: "genre".into(),
            ..ParsedColumn::default()
        }],
        ..ParsedSchema::default()
    };
    guard(
        vec![no_enum],
        vec![],
        vec![value_out("genre", "Poesie", None)],
    )
    .unwrap();

    let ignored = ParsedSchema {
        columns: vec![ParsedColumn {
            ignored: true,
            ..enum_table("books", "genre", "Genre", &["Roman"])
                .columns
                .remove(0)
        }],
        ..enum_table("books", "genre", "Genre", &["Roman"])
    };
    guard(
        vec![ignored],
        vec![],
        vec![value_out("genre", "Poesie", None)],
    )
    .unwrap();

    guard(
        books(),
        vec![],
        vec![Delete::Column(DeleteColumn {
            table: "books".into(),
            column: ParsedColumn::default(),
        })],
    )
    .unwrap();

    let error = guard(
        books(),
        vec![],
        vec![
            value_out("mood", "Calm", None),
            value_out("genre", "Poesie", None),
        ],
    )
    .unwrap_err();
    assert!(error.to_string().contains("Poesie"), "{error}");
    guard(
        books(),
        vec![],
        vec![
            value_out("genre", "Poesie", Some("Roman")),
            value_out("genre", "Essai", Some("Roman")),
        ],
    )
    .unwrap();
}
