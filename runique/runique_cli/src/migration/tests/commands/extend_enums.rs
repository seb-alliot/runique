//! The enum of an `extend!{}` block.
use std::fs;

use super::{
    enum_migrations::{migration, migration_names, renaming_values},
    renamed_enums::enums_recorded,
    test_engines::{TestEngine, run_on},
    waiting_replaced::{applied, project},
};
use crate::{atomic::tests::TempDir, migration::builder_data::read::collect_data::snapshots::*};

pub(super) const USERS_STATUT: &str = r#"extend! { table: "eihwaz_users", enums: { Statut: [Actif, Inactif] },
    fields: { statut: choice [enum(Statut), nullable] } }"#;

/// The values the snapshot of the extension of `eihwaz_users` holds for
/// `statut`.
fn statut_in_extension(path: &str) -> Vec<String> {
    parse_create_file(&extend_snapshot_file_path(path, "eihwaz_users"))
        .unwrap()
        .columns
        .into_iter()
        .find(|found| found.name == "statut")
        .unwrap()
        .enum_string_values
}

// It is an enum like one of a model: created by its own migration before the
// extension that uses it, recorded once applied, and its values migrated
// once, with the framework's table as its place.
fn the_enum_of_an_extension_has_its_own_migrations(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    fs::write(format!("{entities}/users_ext.rs"), USERS_STATUT).unwrap();

    run_on(&entities, &path, false, engine).unwrap();

    let written = migration_names(&path);
    let position = |name: &str| {
        written
            .iter()
            .position(|found| found == name)
            .unwrap_or_else(|| panic!("{name} in {written:?}"))
    };
    assert!(position("create_statut_enum") < position("extend_eihwaz_users_table"));
    assert!(
        !migration(&path, "extend_eihwaz_users_table").contains("create_enum_type"),
        "the extension finds its enum there"
    );
    applied(&entities, &path, engine);
    assert_eq!(enums_recorded(&path), ["statut"]);

    fs::write(
        format!("{entities}/users_ext.rs"),
        USERS_STATUT.replace(
            "[Actif, Inactif]",
            r#"[Active [changed_from: "Actif"], Inactif]"#,
        ),
    )
    .unwrap();
    run_on(&entities, &path, false, engine).unwrap();

    assert_eq!(
        *migration_names(&path).last().unwrap(),
        renaming_values(engine, "statut")
    );
    let of_enum = migration(&path, &renaming_values(engine, "statut"));
    assert!(
        of_enum.contains(
            r#"runtime::rename_enum_value(manager, "statut", "Actif", "Active", &[("eihwaz_users", "statut")]).await?;"#
        ),
        "{of_enum}"
    );

    // Applied: the snapshot of the extension follows its enum, though the
    // extension has no migration of its own.
    let before = migration_names(&path).len();
    applied(&entities, &path, engine);
    assert_eq!(statut_in_extension(&path), ["Active", "Inactif"]);
    run_on(&entities, &path, false, engine).unwrap();
    assert_eq!(
        migration_names(&path).len(),
        before,
        "{:?}",
        migration_names(&path)
    );
}
on_every_engine!(the_enum_of_an_extension_has_its_own_migrations);
