//! A primary key of several columns.
use super::{
    super::*,
    statement_steps::{applied_models, both, write_and_run, written},
};

fn day_stats(key: &str, more: &str) -> String {
    format!(
        r#"model! {{ DayStat, table: "day_stats", columns: camelCase, pk: ({key}), {{ day: date [required], guild_id: int [required], total: int [required]{more} }}, relations: {{ belongs_to: owner via guild_id [cascade] }} }}"#
    )
}

const GUILDS: &str =
    r#"model! { Owner, table: "guilds", pk: id => i32, { name: text [required] } }"#;

// The key is the table's, in the order the model gives; its first column
// needs no index of its own for the foreign key. The snapshot keeps it: the
// next run has nothing to do.
fn a_key_of_several_columns_is_created_and_read_back(engine: &TestEngine) {
    let dir = TempDir::new();
    let stats = day_stats("guild_id, day", "");
    let models = [("owner", GUILDS), ("day_stat", stats.as_str())];
    let (entities, path) = applied_models(&dir, &models, engine);
    let create = migration(&path, "create_day_stats_table");
    assert!(
        create.contains(
            r#".primary_key(Index::create().col(Alias::new("guildId")).col(Alias::new("day")))"#
        ),
        "{create}"
    );
    assert!(!create.contains("auto_increment"), "{create}");
    assert!(!create.contains("idx_day_stats"), "{create}");

    let before = written(&path);
    write_and_run(&entities, &path, &models, false, engine);
    assert_eq!(written(&path), before);

    // A change beside the key is migrated alone.
    let wider = day_stats("guild_id, day", ", note: text [nullable]");
    write_and_run(&entities, &path, &[("day_stat", &wider)], false, engine);
    let (up, _) = both(&migration(&path, "alter_day_stats_table"));
    assert_eq!(up, ["add column note"]);
}
on_every_engine!(a_key_of_several_columns_is_created_and_read_back);

// A foreign key on another column of the key has its index: the key's own
// starts with the first.
fn a_foreign_key_further_in_the_key_has_its_index(engine: &TestEngine) {
    let dir = TempDir::new();
    let stats = day_stats("day, guild_id", "");
    let (_, path) = applied_models(
        &dir,
        &[("owner", GUILDS), ("day_stat", stats.as_str())],
        engine,
    );
    let create = migration(&path, "create_day_stats_table");
    assert!(create.contains("idx_day_stats_guildId"), "{create}");
}
on_every_engine!(a_foreign_key_further_in_the_key_has_its_index);

// Its columns, their order, or a column of its own instead: a primary key
// that changes is refused, forced or not, and nothing is written.
fn a_changed_key_of_several_columns_is_refused(engine: &TestEngine) {
    for (key, now) in [
        ("day, guild_id", "day (Date), guildId (Integer)"),
        (
            "guild_id, day, total",
            "guildId (Integer), day (Date), total (Integer)",
        ),
        ("", "id (Integer)"),
    ] {
        let dir = TempDir::new();
        let model = day_stats("guild_id, day", "");
        let (entities, path) =
            applied_models(&dir, &[("owner", GUILDS), ("day_stat", &model)], engine);
        let before = written(&path);
        let changed = match key {
            "" => model.replace("pk: (guild_id, day)", "pk: id => i32"),
            _ => day_stats(key, ""),
        };
        fs::write(format!("{entities}/day_stat.rs"), changed).unwrap();
        for force in [false, true] {
            let error = run_on(&entities, &path, force, engine).unwrap_err();
            assert_eq!(
                error.to_string(),
                tf(
                    runique_i18n::keys::cli::makemigrations::error::PRIMARY_KEY_CHANGED,
                    &[&format!(
                        "  day_stats: guildId (Integer), day (Date) -> {now}"
                    )]
                )
            );
            assert_eq!(written(&path), before);
        }
    }
}
on_every_engine!(a_changed_key_of_several_columns_is_refused);
