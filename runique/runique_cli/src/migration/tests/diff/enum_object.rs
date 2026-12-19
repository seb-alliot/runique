use crate::migration::tests::*;

fn genre(values: &[&str]) -> ParsedEnum {
    ParsedEnum {
        name: "genre".into(),
        values: values.iter().map(|value| value.to_string()).collect(),
        places: vec![EnumPlace {
            table: "books".into(),
            column: "genre".into(),
        }],
        changes: Vec::new(),
    }
}

/// An enum whose values declare `changed_from`: `(from, to)` for each.
fn genre_changed(values: &[&str], changes: &[(&str, &str)]) -> ParsedEnum {
    ParsedEnum {
        changes: changes
            .iter()
            .map(|(from, to)| NameChange {
                from: from.to_string(),
                to: to.to_string(),
            })
            .collect(),
        ..genre(values)
    }
}

/// What the three variants find in the enums, `rename` first.
fn found(
    previous: &[ParsedEnum],
    current: &[ParsedEnum],
) -> (RenameFound, CreateFound, DeleteFound) {
    let renamed = RenameFound::collect_enums(previous, current);
    let created = CreateFound::collect_enums(previous, current, &renamed);
    let deleted = DeleteFound::collect_enums(previous, current, &renamed, &[]);
    (renamed, created, deleted)
}

/// The same for one enum against its snapshot, `None` when it has none.
fn found_in(
    previous: Option<&ParsedEnum>,
    current: &ParsedEnum,
) -> (RenameFound, CreateFound, DeleteFound) {
    let previous: &[ParsedEnum] = match previous {
        Some(snapshot) => std::slice::from_ref(snapshot),
        None => &[],
    };
    found(previous, std::slice::from_ref(current))
}

fn type_created(of: &ParsedEnum) -> Create {
    Create::EnumType(CreateEnumType {
        name: of.name.clone(),
        values: of.values.clone(),
    })
}

fn type_deleted(of: &ParsedEnum) -> Delete {
    Delete::EnumType(DeleteEnumType {
        name: of.name.clone(),
        values: of.values.clone(),
    })
}

fn type_renamed(from: &str, to: &str) -> Rename {
    Rename::EnumType(RenameEnumType {
        from: from.into(),
        to: to.into(),
    })
}

/// A value of `of` renamed, with the places of the enum.
fn value_renamed(of: &ParsedEnum, from: &str, to: &str) -> Rename {
    Rename::EnumValue(RenameEnumValue {
        enum_name: of.name.clone(),
        from: from.into(),
        to: to.into(),
        places: of.places.clone(),
    })
}

/// A value added to an enum that was `before`.
fn value_added(before: &ParsedEnum, enum_name: &str, value: &str) -> Create {
    Create::EnumValue(CreateEnumValue {
        enum_name: enum_name.into(),
        value: value.into(),
        former_values: before.values.clone(),
        places: before.places.clone(),
    })
}

fn value_removed(enum_name: &str, value: &str) -> Delete {
    Delete::EnumValue(DeleteEnumValue {
        enum_name: enum_name.into(),
        value: value.into(),
        change_to: None,
        places: genre(&[]).places,
    })
}

fn value_merged(enum_name: &str, value: &str, into: &str) -> Delete {
    Delete::EnumValue(DeleteEnumValue {
        enum_name: enum_name.into(),
        value: value.into(),
        change_to: Some(into.into()),
        places: genre(&[]).places,
    })
}

// ── An enum against its snapshot ─────────────────────────────────────────────

#[test]
fn an_enum_without_a_snapshot_is_created_with_its_values() {
    let declared = genre(&["Roman", "Policier"]);
    let (renamed, created, deleted) = found_in(None, &declared);

    assert_eq!(created.0, [type_created(&declared)]);
    assert!(renamed.0.is_empty() && deleted.0.is_empty());
}

#[test]
fn an_enum_as_its_snapshot_has_it_has_nothing_to_migrate() {
    let declared = genre(&["Roman", "Policier"]);
    let (renamed, created, deleted) = found_in(Some(&declared), &declared);

    assert!(renamed.0.is_empty(), "{renamed:?}");
    assert!(created.0.is_empty(), "{created:?}");
    assert!(deleted.0.is_empty(), "{deleted:?}");
}

// The places are not compared: a snapshot holds none.
#[test]
fn the_places_alone_are_not_a_change() {
    let snapshot = ParsedEnum {
        places: Vec::new(),
        ..genre(&["Roman"])
    };
    let (renamed, created, deleted) = found_in(Some(&snapshot), &genre(&["Roman"]));
    assert!(renamed.0.is_empty() && created.0.is_empty() && deleted.0.is_empty());
}

// Declared `changed_from`, the former one gone and the new one fresh: one
// rename, and neither an addition nor a removal.
#[test]
fn a_value_changed_from_another_is_renamed() {
    let declared = genre_changed(&["Novel", "Policier"], &[("Roman", "Novel")]);
    let (renamed, created, deleted) = found_in(Some(&genre(&["Roman", "Policier"])), &declared);

    assert_eq!(renamed.0, [value_renamed(&declared, "Roman", "Novel")]);
    assert!(created.0.is_empty() && deleted.0.is_empty());
}

// Same place, another value, but nothing declared: nothing says the rows
// follow, so one is dropped and one added.
#[test]
fn a_value_changed_in_place_without_a_declaration_is_not_renamed() {
    let (renamed, created, deleted) = found_in(
        Some(&genre(&["Roman", "Policier"])),
        &genre(&["Novel", "Policier"]),
    );
    assert!(renamed.0.is_empty(), "{renamed:?}");
    assert_eq!(
        created.0,
        [value_added(
            &genre(&["Roman", "Policier"]),
            "genre",
            "Novel"
        )]
    );
    assert_eq!(deleted.0, [value_removed("genre", "Roman")]);
}

// A declaration that doesn't hold renames nothing: the former value was never
// there, the new one is not new, or the former one is still declared.
#[test]
fn a_declaration_that_does_not_hold_renames_nothing() {
    let before = genre(&["Roman", "Policier"]);
    for (declared, changes) in [
        (&["Novel", "Policier"][..], &[("Never", "Novel")][..]),
        (
            &["Roman", "Policier", "Novel"][..],
            &[("Roman", "Novel")][..],
        ),
        (&["Roman", "Policier"][..], &[("Roman", "Policier")][..]),
        (&["Novel", "Policier"][..], &[("Roman", "Absent")][..]),
    ] {
        let declared = genre_changed(declared, changes);
        let (renamed, _, _) = found_in(Some(&before), &declared);
        assert!(renamed.0.is_empty(), "{changes:?}: {renamed:?}");
    }
}

// Merged into a value the enum had: it leaves, and says where its rows go.
#[test]
fn a_value_merged_into_an_existing_one_says_where_its_rows_go() {
    let declared = genre_changed(&["Roman", "Policier"], &[("Poesie", "Roman")]);
    let (renamed, created, deleted) =
        found_in(Some(&genre(&["Roman", "Policier", "Poesie"])), &declared);
    assert!(renamed.0.is_empty() && created.0.is_empty(), "{renamed:?}");
    assert_eq!(deleted.0, [value_merged("genre", "Poesie", "Roman")]);
}

#[test]
fn several_values_are_renamed_each_at_its_place() {
    let declared = genre_changed(&["x", "b", "z"], &[("a", "x"), ("c", "z")]);
    let (renamed, created, deleted) = found_in(Some(&genre(&["a", "b", "c"])), &declared);
    assert_eq!(
        renamed.0,
        [
            value_renamed(&declared, "a", "x"),
            value_renamed(&declared, "c", "z")
        ]
    );
    assert!(created.0.is_empty() && deleted.0.is_empty());
}

// Added values come out in the order the model declares them.
#[test]
fn values_added_are_given_in_the_order_of_the_model() {
    let before = genre(&["Roman"]);
    let (renamed, created, deleted) =
        found_in(Some(&before), &genre(&["Roman", "Zeta", "Alpha", "Mid"]));

    assert_eq!(
        created.0,
        [
            value_added(&before, "genre", "Zeta"),
            value_added(&before, "genre", "Alpha"),
            value_added(&before, "genre", "Mid")
        ]
    );
    assert!(renamed.0.is_empty() && deleted.0.is_empty());
}

#[test]
fn values_taken_out_are_given_in_the_order_of_the_snapshot() {
    let (renamed, created, deleted) = found_in(Some(&genre(&["c", "a", "b", "d"])), &genre(&["a"]));

    // `c` is at the place `a` now holds, but `a` is not new: no rename.
    assert_eq!(
        deleted.0,
        [
            value_removed("genre", "c"),
            value_removed("genre", "b"),
            value_removed("genre", "d")
        ]
    );
    assert!(renamed.0.is_empty() && created.0.is_empty());
}

// Two values that swap places are still the same two values.
#[test]
fn values_put_in_another_order_are_no_change() {
    let (renamed, created, deleted) = found_in(Some(&genre(&["a", "b"])), &genre(&["b", "a"]));
    assert!(renamed.0.is_empty(), "{renamed:?}");
    assert!(created.0.is_empty(), "{created:?}");
    assert!(deleted.0.is_empty(), "{deleted:?}");
}

// The former value is still there, further on: the new one is an addition.
#[test]
fn a_value_inserted_before_another_is_added_not_renamed() {
    let (renamed, created, deleted) =
        found_in(Some(&genre(&["a", "b"])), &genre(&["new", "a", "b"]));

    assert_eq!(
        created.0,
        [value_added(&genre(&["a", "b"]), "genre", "new")]
    );
    assert!(renamed.0.is_empty() && deleted.0.is_empty());
}

// A rename, an addition and a removal in one go: each is found as what it is.
#[test]
fn a_rename_an_addition_and_a_removal_are_not_confused() {
    let declared = genre_changed(
        &["Novel", "Policier", "Conte", "Drama"],
        &[("Roman", "Novel")],
    );
    let before = genre(&["Roman", "Policier", "Essai", "Conte"]);
    let (renamed, created, deleted) = found_in(Some(&before), &declared);

    // `Roman` is declared to have become `Novel`. `Essai` is gone, with no
    // declaration: taken out.
    assert_eq!(renamed.0, [value_renamed(&declared, "Roman", "Novel")]);
    assert_eq!(created.0, [value_added(&before, "genre", "Drama")]);
    assert_eq!(deleted.0, [value_removed("genre", "Essai")]);
}

// ── The enums of a project against its snapshots ─────────────────────────────

fn named(name: &str, values: &[&str]) -> ParsedEnum {
    ParsedEnum {
        name: name.into(),
        ..genre(values)
    }
}

// Only what has something to migrate comes out, in the order of the models.
#[test]
fn only_the_enums_with_something_to_migrate_come_out() {
    let snapshots = [named("genre", &["Roman"]), named("status", &["Open"])];
    let declared = [
        named("genre", &["Roman"]),
        named("mood", &["Calm"]),
        named("status", &["Open", "Closed"]),
    ];

    let (renamed, created, deleted) = found(&snapshots, &declared);

    assert_eq!(
        created.0,
        [
            type_created(&declared[1]),
            value_added(&snapshots[1], "status", "Closed")
        ]
    );
    assert!(renamed.0.is_empty() && deleted.0.is_empty());
}

// An enum is matched to its snapshot by its whole name: a snapshot whose
// name only starts like it, and whose column it doesn't use, is another.
#[test]
fn an_enum_is_matched_to_the_snapshot_of_its_own_name() {
    let elsewhere = ParsedEnum {
        places: vec![EnumPlace {
            table: "shops".into(),
            column: "genres".into(),
        }],
        ..named("genres", &["Roman"])
    };
    let declared = named("genre", &["Roman"]);
    let (renamed, created, deleted) = found(
        std::slice::from_ref(&elsewhere),
        std::slice::from_ref(&declared),
    );
    assert_eq!(created.0, [type_created(&declared)]);
    assert!(renamed.0.is_empty());
    assert_eq!(deleted.0, [type_deleted(&elsewhere)]);
}

// An enum no model declares any more goes, with the values it has.
#[test]
fn an_enum_the_models_no_longer_declare_is_dropped() {
    let snapshots = [named("genre", &["Roman"])];
    let (renamed, created, deleted) = found(&snapshots, &[]);
    assert_eq!(deleted.0, [type_deleted(&snapshots[0])]);
    assert!(renamed.0.is_empty() && created.0.is_empty());

    let (renamed, created, deleted) = found(&[], &[]);
    assert!(renamed.0.is_empty() && created.0.is_empty() && deleted.0.is_empty());
}

// ── An enum renamed ──────────────────────────────────────────────────────────

/// An enum under `name`, used by `books.<column>` for each of `columns`.
fn used_by(name: &str, values: &[&str], columns: &[&str]) -> ParsedEnum {
    ParsedEnum {
        name: name.into(),
        values: values.iter().map(|value| value.to_string()).collect(),
        places: columns
            .iter()
            .map(|column| EnumPlace {
                table: "books".into(),
                column: column.to_string(),
            })
            .collect(),
        changes: Vec::new(),
    }
}

// The enum the database has is no longer declared, and its column now uses
// one the database doesn't have: the same enum under another name.
#[test]
fn an_enum_whose_column_now_uses_a_new_one_is_renamed() {
    let before = [used_by("genre", &["Roman", "Policier"], &["genre"])];
    let declared = [used_by("category", &["Roman", "Policier"], &["genre"])];

    let (renamed, created, deleted) = found(&before, &declared);

    // Renamed, and nothing else: its values are the ones it had.
    assert_eq!(renamed.0, [type_renamed("genre", "category")]);
    assert!(created.0.is_empty() && deleted.0.is_empty());
}

// Renamed, and a value renamed in the same run: the rename of the enum
// first, then its values compared with the ones it had.
#[test]
fn a_renamed_enum_has_its_values_compared_with_the_former_ones() {
    let before = [used_by("genre", &["Roman", "Policier"], &["genre"])];
    let declared = [ParsedEnum {
        changes: vec![NameChange {
            from: "Roman".into(),
            to: "Novel".into(),
        }],
        ..used_by("category", &["Novel", "Policier", "Essai"], &["genre"])
    }];

    let (renamed, created, deleted) = found(&before, &declared);

    assert_eq!(
        renamed.0,
        [
            type_renamed("genre", "category"),
            value_renamed(&declared[0], "Roman", "Novel"),
        ]
    );
    assert_eq!(created.0, [value_added(&before[0], "category", "Essai")]);
    assert!(deleted.0.is_empty());
}

// The former enum is still declared: the new one is a new one.
#[test]
fn an_enum_is_not_renamed_while_the_former_one_is_still_declared() {
    let before = [used_by("genre", &["Roman"], &["genre", "former"])];
    let declared = [
        used_by("genre", &["Roman"], &["former"]),
        used_by("category", &["Roman"], &["genre"]),
    ];

    let (renamed, created, deleted) = found(&before, &declared);
    assert_eq!(created.0, [type_created(&declared[1])]);
    assert!(renamed.0.is_empty() && deleted.0.is_empty());
}

// No column of the former enum uses the new one: nothing ties them, even
// with the same values.
#[test]
fn an_enum_is_not_renamed_without_a_column_in_common() {
    let before = [used_by("genre", &["Roman"], &["genre"])];
    let declared = [used_by("category", &["Roman"], &["category"])];

    let (renamed, created, deleted) = found(&before, &declared);
    assert_eq!(created.0, [type_created(&declared[0])]);
    assert!(renamed.0.is_empty());
    assert_eq!(deleted.0, [type_deleted(&before[0])]);
}

// The new enum already exists in the database: its values are compared,
// whatever the columns it took from another.
#[test]
fn an_enum_the_database_has_is_never_the_new_name_of_another() {
    let before = [
        used_by("genre", &["Roman"], &["genre"]),
        used_by("category", &["Roman"], &["category"]),
    ];
    let declared = [used_by(
        "category",
        &["Roman", "Essai"],
        &["category", "genre"],
    )];

    let (renamed, created, deleted) = found(&before, &declared);
    assert_eq!(created.0, [value_added(&before[1], "category", "Essai")]);
    assert!(renamed.0.is_empty());
    assert_eq!(deleted.0, [type_deleted(&before[0])]);
}

// A former enum is taken once: the first new enum that shares a column with
// it is the renamed one, the next is created.
#[test]
fn a_former_enum_is_taken_once() {
    let before = [used_by("genre", &["Roman"], &["genre", "former"])];
    let declared = [
        used_by("category", &["Roman"], &["genre"]),
        used_by("mood", &["Roman"], &["former"]),
    ];

    let (renamed, created, deleted) = found(&before, &declared);
    assert_eq!(renamed.0, [type_renamed("genre", "category")]);
    assert_eq!(created.0, [type_created(&declared[1])]);
    assert!(deleted.0.is_empty());
}

// Two former enums, two new ones: each new one takes the former enum whose
// column it has, not the first that is free.
#[test]
fn each_renamed_enum_follows_its_own_column() {
    let before = [
        used_by("genre", &["Roman"], &["genre"]),
        used_by("status", &["Open"], &["status"]),
    ];
    let declared = [
        used_by("category", &["Roman"], &["genre"]),
        used_by("state", &["Open"], &["status"]),
    ];

    let (renamed, created, deleted) = found(&before, &declared);
    assert_eq!(
        renamed.0,
        [
            type_renamed("genre", "category"),
            type_renamed("status", "state"),
        ]
    );
    assert!(created.0.is_empty() && deleted.0.is_empty());
    // The other way round in the names: `state` comes before the enum that
    // takes `genre`, and still takes `status`.
    let declared = [
        used_by("alpha", &["Open"], &["status"]),
        used_by("category", &["Roman"], &["genre"]),
    ];
    let (renamed, created, deleted) = found(&before, &declared);
    assert_eq!(
        renamed.0,
        [
            type_renamed("status", "alpha"),
            type_renamed("genre", "category"),
        ]
    );
    assert!(created.0.is_empty() && deleted.0.is_empty());
}

// More columns on the renamed enum than the former one had: still renamed.
#[test]
fn a_renamed_enum_may_be_used_by_more_columns() {
    let before = [used_by("genre", &["Roman"], &["genre"])];
    let declared = [used_by("category", &["Roman"], &["genre", "second"])];

    let (renamed, created, deleted) = found(&before, &declared);
    assert_eq!(renamed.0, [type_renamed("genre", "category")]);
    assert!(created.0.is_empty() && deleted.0.is_empty());
}
