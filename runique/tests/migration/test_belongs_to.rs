//! `belongs_to` is the only FK declaration: the macro's relation and schema
//! reference the target entity's real table and primary key, with the
//! declared ON DELETE / ON UPDATE actions.
mod shelf {
    use runique::prelude::*;

    model! {
        Shelf,
        table: "library_shelves",
        pk: code => i32,
        {
            label: text [required],
        },
        relations: {
            has_one: shelf_note via shelf_code as note,
        }
    }
}

mod book {
    use runique::prelude::*;

    model! {
        Book,
        table: "library_books",
        pk: id => i32,
        {
            title: text [required],
            shelf_code: int [nullable],
        },
        relations: {
            belongs_to: shelf via shelf_code [set_null, cascade],
        }
    }
}

mod shelf_note {
    use runique::prelude::*;

    model! {
        ShelfNote,
        table: "library_shelf_notes",
        pk: shelf_code => i32,
        {
            note: text [required],
        },
        relations: {
            belongs_to: shelf via shelf_code [cascade, cascade] as "shelf_notes_shelfCode_fkey",
        }
    }
}

use runique::sea_orm::{Identity, RelationTrait, sea_query::ForeignKeyAction};

// The variant is named after the column, never after the target.
#[test]
fn relation_targets_the_primary_key_with_its_actions() {
    let rel = book::Relation::ShelfCode.def();
    let to: Vec<String> = rel.to_col.iter().map(|c| c.to_string()).collect();
    assert_eq!(to, ["code"]);
    assert!(matches!(rel.on_delete, Some(ForeignKeyAction::SetNull)));
    assert!(matches!(rel.on_update, Some(ForeignKeyAction::Cascade)));
}

#[test]
fn schema_fk_uses_the_target_table_and_primary_key() {
    let schema = book::schema();
    let fk = &schema.foreign_keys[0];
    assert_eq!(fk.from_column, "shelf_code");
    assert_eq!(fk.to_table, "library_shelves");
    assert_eq!(fk.to_column, "code");
    assert!(matches!(fk.on_delete, ForeignKeyAction::SetNull));
    assert!(matches!(fk.on_update, ForeignKeyAction::Cascade));
}

// The name `as` gives is the one of the constraint, in the relation and in
// the schema; without it the schema has none.
#[test]
fn a_foreign_key_carries_the_name_it_is_given() {
    let name = "shelf_notes_shelfCode_fkey";
    let rel = shelf_note::Relation::ShelfCode.def();
    assert_eq!(rel.fk_name.as_deref(), Some(name));
    let schema = shelf_note::schema();
    assert_eq!(schema.foreign_keys[0].name.as_deref(), Some(name));

    assert_eq!(book::Relation::ShelfCode.def().fk_name, None);
    assert_eq!(book::schema().foreign_keys[0].name, None);
}

// `Related` is what `find_related` / `find_also_related` go through.
#[test]
fn a_belongs_to_makes_the_target_related() {
    use runique::sea_orm::Related;
    let rel = <book::Entity as Related<shelf::Entity>>::to();
    let to: Vec<String> = rel.to_col.iter().map(|c| c.to_string()).collect();
    assert_eq!(to, ["code"]);
}

// The primary key is also the foreign key: both sides join on it.
#[test]
fn a_belongs_to_may_go_through_the_primary_key() {
    let columns = |rel: &Identity| -> Vec<String> { rel.iter().map(|c| c.to_string()).collect() };

    let rel = shelf_note::Relation::ShelfCode.def();
    assert_eq!(columns(&rel.from_col), ["shelf_code"]);
    assert_eq!(columns(&rel.to_col), ["code"]);
    assert!(matches!(rel.on_delete, Some(ForeignKeyAction::Cascade)));

    let back = shelf::Relation::Note.def();
    assert_eq!(columns(&back.from_col), ["code"]);
    assert_eq!(columns(&back.to_col), ["shelf_code"]);

    let schema = shelf_note::schema();
    assert_eq!(schema.foreign_keys[0].from_column, "shelf_code");
    assert_eq!(schema.foreign_keys[0].to_column, "code");

    // The key is the shelf's: the database counts none.
    assert!(!schema.primary_key.as_ref().unwrap().auto_increment);
    assert!(shelf::schema().primary_key.as_ref().unwrap().auto_increment);
}

// The key of a new row is read from the data, and never made up.
#[test]
fn a_key_that_is_a_foreign_key_is_read_from_the_form_data() {
    use runique::{forms::FormDataError, sea_orm::ActiveValue};

    let from = |pairs: &[(&str, &str)], id| {
        let data = pairs
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect();
        shelf_note::admin_from_form(&data, id)
    };
    let created = from(&[("shelf_code", "7"), ("note", "dusty")], None).unwrap();
    assert_eq!(created.shelf_code, ActiveValue::Set(7));
    let updated = from(&[("shelf_code", "7"), ("note", "dusty")], Some(3)).unwrap();
    assert_eq!(updated.shelf_code, ActiveValue::Unchanged(3));

    assert_eq!(
        from(&[("note", "dusty")], None).unwrap_err(),
        FormDataError::Required("shelf_code".into())
    );
    assert_eq!(
        from(&[("shelf_code", "abc"), ("note", "dusty")], None).unwrap_err(),
        FormDataError::Invalid("shelf_code".into())
    );
}
