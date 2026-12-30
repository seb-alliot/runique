//! A migration read as the list of its statements.
use super::super::*;

/// What a body writes, statement by statement and in order, each as a verb
/// and the names it holds: `add column extra`, `rename table shop bakery`.
pub(super) fn steps(body: &str) -> Vec<String> {
    // (what the statement starts with, names to skip, names to keep, verb)
    const STATEMENTS: [(&str, usize, usize, &str); 25] = [
        ("Table::create()", 0, 1, "create table"),
        ("Table::drop()", 0, 1, "drop table"),
        ("Table::rename()", 0, 2, "rename table"),
        (".rename_column(", 0, 2, "rename column"),
        (".add_column(", 0, 1, "add column"),
        ("runtime::drop_column(", 1, 1, "drop column"),
        (".modify_column(", 0, 1, "modify column"),
        ("Query::update()", 0, 2, "fill"),
        ("runtime::fill_empty_rows(", 0, 2, "fill empty"),
        ("runtime::drop_unique(", 1, 1, "drop unique"),
        ("Index::create()", 0, 1, "add index"),
        ("runtime::drop_index(", 1, 1, "drop index"),
        ("runtime::rename_index(", 1, 2, "rename index"),
        ("runtime::add_foreign_key(", 1, 1, "add key"),
        ("runtime::remove_foreign_key(", 1, 1, "drop key"),
        ("runtime::rename_foreign_key(", 1, 2, "rename key"),
        (".create_foreign_key(", 0, 1, "add cycle key"),
        (".drop_foreign_key(", 1, 1, "drop cycle key"),
        ("runtime::create_enum_type(", 0, 1, "create enum"),
        ("runtime::rename_enum_type(", 0, 2, "rename enum"),
        ("runtime::rename_enum_value(", 0, 3, "rename value"),
        ("runtime::merge_enum_value(", 0, 3, "merge value"),
        ("runtime::add_enum_value(", 0, 2, "add value"),
        ("runtime::remove_enum_value(", 0, 2, "remove value"),
        ("runtime::drop_enum_type(", 0, 1, "drop enum"),
    ];
    let names = |from: usize, skip: usize, keep: usize| -> String {
        body[from..]
            .split('"')
            .skip(1)
            .step_by(2)
            .skip(skip)
            .take(keep)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut found: Vec<(usize, String)> = Vec::new();
    for (start, skip, keep, verb) in STATEMENTS {
        for (at, _) in body.match_indices(start) {
            // The primary key of several columns, inside its table: no
            // statement of its own.
            if body[..at].ends_with(".primary_key(") {
                continue;
            }
            // The index a rename is given says its new name.
            let given_to_a_rename = body[..at].rfind("runtime::").is_some_and(|call| {
                body[call..].starts_with("runtime::rename_index(")
                    && !body[call..at].contains(".await")
            });
            if start == "Index::create()" && given_to_a_rename {
                continue;
            }
            found.push((at, format!("{verb} {}", names(at, skip, keep))));
        }
    }
    for (at, _) in body.match_indices("// WARNING: value ") {
        found.push((at, format!("warn value {}", names(at, 0, 2))));
    }
    found.sort();
    found.into_iter().map(|(_, step)| step).collect()
}

pub(super) fn strings(steps: &[&str]) -> Vec<String> {
    steps.iter().map(ToString::to_string).collect()
}

/// The `up` and the `down` of a migration, as their statements.
pub(super) fn both(content: &str) -> (Vec<String>, Vec<String>) {
    let (up, down) = up_and_down(content);
    (steps(up), steps(down))
}

/// Writes `models` (file name, model) and runs the command.
pub(super) fn write_and_run(
    entities: &str,
    path: &str,
    models: &[(&str, &str)],
    force: bool,
    engine: &TestEngine,
) {
    for (file, model) in models {
        fs::write(format!("{entities}/{file}.rs"), model).unwrap();
    }
    run_on(entities, path, force, engine).unwrap();
}

/// A project whose `models` are migrated and applied.
pub(super) fn applied_models(
    dir: &TempDir,
    models: &[(&str, &str)],
    engine: &TestEngine,
) -> (String, String) {
    nothing_applied(engine);
    let (entities, path) = project(dir);
    write_and_run(&entities, &path, models, false, engine);
    applied(&entities, &path, engine);
    (entities, path)
}

/// The migrations a run wrote, in the order they run, without their date.
pub(super) fn written(path: &str) -> Vec<String> {
    migration_names(path)
}
