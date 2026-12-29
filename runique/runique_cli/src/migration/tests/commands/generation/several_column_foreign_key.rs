//! A foreign key of several columns.
use super::{
    super::*,
    statement_steps::{applied_models, both, strings, write_and_run, written},
};

/// A member, known by its guild and its user together: `user` is the field of
/// the second, `meta` what makes the group unique.
fn members(user: &str, meta: &str) -> String {
    format!(
        r#"model! {{ Member, table: "members", columns: camelCase, pk: id => i32, {{ guild_id: text [required], {user}: text [required] }}, meta: {{ {meta} }} }}"#
    )
}

const TOGETHER: &str = r#"unique_together: [(guild_id, user_id) as "members_key"]"#;

fn battles(relation: &str) -> String {
    format!(
        r#"model! {{ Battle, table: "battles", columns: camelCase, pk: id => i32, {{ guild_id: text [required], player_id: text [required] }}, relations: {{ {relation} }} }}"#
    )
}

const BATTLE_KEY: &str =
    "belongs_to: member via (guild_id, player_id) to (guild_id, user_id) [cascade, cascade]";

const TWO_COLUMNS: &str = r#".from(Alias::new("battles"), Alias::new("guildId"))
                            .from_col(Alias::new("playerId"))
                            .to(Alias::new("members"), Alias::new("guildId"))
                            .to_col(Alias::new("userId"))
                            .on_delete(ForeignKeyAction::Cascade)"#;

// The key is in the table, each column beside the one it refers to, after the
// table it points to; the snapshot keeps it, so the next run has nothing to do.
fn a_key_of_several_columns_goes_with_its_table(engine: &TestEngine) {
    let dir = TempDir::new();
    let (member, battle) = (members("user_id", TOGETHER), battles(BATTLE_KEY));
    let models = [("battle", battle.as_str()), ("member", member.as_str())];
    let (entities, path) = applied_models(&dir, &models, engine);
    assert_eq!(
        written(&path),
        ["create_members_table", "create_battles_table"]
    );
    let create = migration(&path, "create_battles_table");
    assert!(create.contains(TWO_COLUMNS), "{create}");
    assert!(
        create.contains(r#".name("battles_guildId_playerId_members_fkey")"#),
        "{create}"
    );
    assert!(create.contains("idx_battles_guildId_playerId"), "{create}");

    let before = written(&path);
    write_and_run(&entities, &path, &models, false, engine);
    assert_eq!(written(&path), before);
}
on_every_engine!(a_key_of_several_columns_goes_with_its_table);

// Added to a table that stays, then taken away, with its way back each time.
fn a_key_of_several_columns_is_added_and_removed(engine: &TestEngine) {
    let dir = TempDir::new();
    let (without, with) = (battles(""), battles(BATTLE_KEY));
    let member = members("user_id", TOGETHER);
    let (entities, path) =
        applied_models(&dir, &[("member", &member), ("battle", &without)], engine);
    write_and_run(&entities, &path, &[("battle", &with)], true, engine);
    let added = migration(&path, "alter_battles_table");
    let (up, down) = both(&added);
    assert_eq!(
        up,
        [
            "add index idx_battles_guildId_playerId",
            "add key battles_guildId_playerId_members_fkey"
        ]
    );
    assert_eq!(
        down,
        [
            "drop key battles_guildId_playerId_members_fkey",
            "drop index idx_battles_guildId_playerId"
        ]
    );
    assert_eq!(
        added
            .matches(r#".from_col(Alias::new("playerId"))"#)
            .count(),
        2
    );
    assert_eq!(added.matches(r#".to_col(Alias::new("userId"))"#).count(), 2);

    let dir = TempDir::new();
    let (entities, path) = applied_models(&dir, &[("member", &member), ("battle", &with)], engine);
    write_and_run(&entities, &path, &[("battle", &without)], true, engine);
    let (back_up, back_down) = both(&migration(&path, "alter_battles_table"));
    assert_eq!((back_up, back_down), (down, up));
}
on_every_engine!(a_key_of_several_columns_is_added_and_removed);

// The primary key of several fields is what a key of several refers to.
fn a_key_may_refer_to_a_primary_key_of_several_columns(engine: &TestEngine) {
    let dir = TempDir::new();
    let member = members("user_id", "").replace("pk: id => i32", "pk: (guild_id, user_id)");
    let (_, path) = applied_models(
        &dir,
        &[("member", &member), ("battle", &battles(BATTLE_KEY))],
        engine,
    );
    let create = migration(&path, "create_battles_table");
    assert!(create.contains(TWO_COLUMNS), "{create}");
}
on_every_engine!(a_key_may_refer_to_a_primary_key_of_several_columns);

// A table that points to a group of its own takes its key once the index of
// the group is there, except on SQLite, which takes it with the table. With
// a primary key, the group is there with the table.
fn a_key_to_a_group_of_its_own_table_comes_after_its_index(engine: &TestEngine) {
    let node = |pk: &str, meta: &str| {
        format!(
            r#"model! {{ Node, table: "nodes", pk: {pk}, {{ tree: int [required], number: int [required], parent: int [nullable] }}, relations: {{ belongs_to: node via (tree, parent) to (tree, number) [cascade] }}, meta: {{ {meta} }} }}"#
        )
    };
    for (pk, meta, up_steps, down_steps) in [
        (
            "id => i32",
            r#"unique_together: [(tree, number) as "nodes_key"]"#,
            vec![
                "create table nodes",
                "add index nodes_key",
                "add index idx_nodes_tree_parent",
                "add cycle key nodes_tree_parent_nodes_fkey",
            ],
            vec![
                "drop cycle key nodes_tree_parent_nodes_fkey",
                "drop table nodes",
            ],
        ),
        (
            "(tree, number)",
            "",
            vec!["create table nodes", "add index idx_nodes_tree_parent"],
            vec!["drop table nodes"],
        ),
    ] {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        write_and_run(
            &entities,
            &path,
            &[("node", &node(pk, meta))],
            false,
            engine,
        );
        let (up, down) = both(&migration(&path, "create_nodes_table"));
        assert_eq!((up, down), (strings(&up_steps), strings(&down_steps)));
    }
}
on_every_engine!(a_key_to_a_group_of_its_own_table_comes_after_its_index);

// The database follows a renamed column in the keys that point to it: the
// key is neither removed nor added.
fn a_key_follows_the_renamed_columns_of_its_target(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = applied_models(
        &dir,
        &[
            ("member", &members("user_id", TOGETHER)),
            ("battle", &battles(BATTLE_KEY)),
        ],
        engine,
    );
    let renamed = members("person_id", &TOGETHER.replace("user_id", "person_id")).replace(
        "person_id: text [",
        r#"person_id: text [changed_from: "userId", "#,
    );
    let key = BATTLE_KEY.replace("(guild_id, user_id)", "(guild_id, person_id)");
    write_and_run(
        &entities,
        &path,
        &[("member", &renamed), ("battle", &battles(&key))],
        false,
        engine,
    );
    let (up, _) = both(&migration(&path, "alter_members_table"));
    assert_eq!(up, ["rename column userId personId"]);
    assert!(!written(&path).contains(&"alter_battles_table".to_string()));
}
on_every_engine!(a_key_follows_the_renamed_columns_of_its_target);

// A model that names what its target doesn't have, or doesn't keep unique
// together, in that order, is refused before anything is written.
fn a_key_to_columns_that_name_no_row_is_refused(engine: &TestEngine) {
    use runique_i18n::keys::cli::makemigrations::error;
    let key = BATTLE_KEY;
    let not_unique = |to: &str| {
        tf(
            error::BELONGS_TO_COLUMNS_NOT_UNIQUE,
            &["battles", "member", "(guildId, playerId)", to, "member"],
        )
    };
    for (relation, meta, expected) in [
        (
            key.replace("user_id)", "nobody)"),
            TOGETHER,
            tf(
                error::BELONGS_TO_COLUMN_UNKNOWN,
                &[
                    "battles",
                    "member",
                    "(guildId, playerId)",
                    "member",
                    "nobody",
                ],
            ),
        ),
        (key.to_string(), "", not_unique("(guild_id, user_id)")),
        (
            key.to_string(),
            "indexes: [(guild_id, user_id)]",
            not_unique("(guild_id, user_id)"),
        ),
        (
            key.replace("(guild_id, user_id)", "(user_id, guild_id)"),
            TOGETHER,
            not_unique("(user_id, guild_id)"),
        ),
    ] {
        let dir = TempDir::new();
        let (entities, path) = project(&dir);
        let models = [
            ("member", members("user_id", meta)),
            ("battle", battles(&relation)),
        ];
        for (file, model) in &models {
            fs::write(format!("{entities}/{file}.rs"), model).unwrap();
        }
        let before = written(&path);
        let error = run_on(&entities, &path, true, engine).unwrap_err();
        assert_eq!(error.to_string(), expected);
        assert_eq!(written(&path), before);
    }
}
on_every_engine!(a_key_to_columns_that_name_no_row_is_refused);

// The files of two tables that change run by their names: a group made
// unique, or no more, in the same run as a key that needs it would stop the
// migration halfway. It is refused, forced or not; one after the other, the
// two go through.
fn a_group_and_the_key_that_needs_it_change_one_after_the_other(engine: &TestEngine) {
    use runique_i18n::keys::cli::makemigrations::error;
    let (group, no_group) = (members("user_id", TOGETHER), members("user_id", ""));
    let (key, no_key) = (battles(BATTLE_KEY), battles(""));
    let both_at_once = |before: [&String; 2], after: [&String; 2], step: [(&str, &String); 2]| {
        let dir = TempDir::new();
        let (entities, path) = applied_models(
            &dir,
            &[("member", before[0]), ("battle", before[1])],
            engine,
        );
        let files = written(&path);
        for (file, model) in [("member", after[0]), ("battle", after[1])] {
            fs::write(format!("{entities}/{file}.rs"), model).unwrap();
        }
        let error = run_on(&entities, &path, true, engine).unwrap_err();
        assert_eq!(written(&path), files);

        // The other table as it was, then as it is.
        let unchanged = if step[0].0 == "member" {
            before[1]
        } else {
            before[0]
        };
        fs::write(format!("{entities}/{}.rs", step[1].0), unchanged).unwrap();
        for (file, model) in step {
            write_and_run(&entities, &path, &[(file, model)], true, engine);
            applied(&entities, &path, engine);
        }
        assert_eq!(written(&path).len(), files.len() + 2);
        error.to_string()
    };
    assert_eq!(
        both_at_once(
            [&no_group, &no_key],
            [&group, &key],
            [("member", &group), ("battle", &key)]
        ),
        tf(
            error::KEY_COLUMNS_NOT_UNIQUE_YET,
            &["battles", "(guildId, userId)", "members", "members"]
        )
    );
    assert_eq!(
        both_at_once(
            [&group, &key],
            [&no_group, &no_key],
            [("battle", &no_key), ("member", &no_group)]
        ),
        tf(
            error::KEY_COLUMNS_STILL_USED,
            &["battles", "(guildId, userId)", "members"]
        )
    );
}
on_every_engine!(a_group_and_the_key_that_needs_it_change_one_after_the_other);
