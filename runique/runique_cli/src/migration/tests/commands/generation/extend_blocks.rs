//! Blocks that extend a table of the framework.
use super::{
    super::*,
    statement_steps::{both, steps, strings, written},
};

const PROFILE_BEFORE: &str =
    r#"extend! { table: "eihwaz_users", fields: { bio: text, website: url } }"#;
const PROFILE_AFTER: &str =
    r#"extend! { table: "eihwaz_users", fields: { bio: text [max_length: 80], nickname: text } }"#;

// A block is an alteration of the table it extends: the column it gains,
// the one it redefines and the one it loses, in the places of any other
// alteration, and undone backwards; it has its own file, named `extend_`.
fn an_extension_alters_the_table_of_the_framework_like_a_model(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = extended_project(&dir, &[("profile.rs", PROFILE_BEFORE)], engine);
    fs::write(format!("{entities}/profile.rs"), PROFILE_AFTER).unwrap();
    fs::write(format!("{entities}/team.rs"), TEAM).unwrap();
    run_on(&entities, &path, true, engine).unwrap();

    let file = migration(&path, "extend_eihwaz_users_table");
    let (up, down) = up_and_down(&file);
    assert_eq!(
        steps(up),
        [
            "modify column bio",
            "add column nickname",
            "drop column website"
        ]
    );
    assert_eq!(
        steps(down),
        [
            "add column website",
            "fill empty eihwaz_users website",
            "modify column website",
            "drop column nickname",
            "modify column bio"
        ]
    );
    assert!(
        up.contains(
            r#".modify_column(ColumnDef::new(Alias::new("bio")).string_len(80).not_null())"#
        ),
        "{up}"
    );
    assert!(
        down.contains(r#".modify_column(ColumnDef::new(Alias::new("bio")).string().not_null())"#),
        "{down}"
    );
    assert!(
        up.contains(r#".add_column(ColumnDef::new(Alias::new("nickname")).string().not_null())"#),
        "{up}"
    );
    assert!(
        down.contains(r#".add_column(ColumnDef::new(Alias::new("website")).string().null())"#),
        "{down}"
    );
    assert_eq!(
        file.lines().take(2).collect::<Vec<_>>(),
        [WAIT_MIGRATION, "// runique: from none"]
    );

    let team = migration(&path, "extend_eihwaz_groupes_table");
    assert_eq!(
        both(&team),
        (
            strings(&["add column motto"]),
            strings(&["drop column motto"])
        )
    );
    assert_eq!(written(&path).len(), 2, "{:?}", written(&path));
}
on_every_engine!(an_extension_alters_the_table_of_the_framework_like_a_model);
