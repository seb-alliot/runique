//! `migration down` on the files of a project: what `migration up` wrote for
//! the migrations taken back is as it was before them.
use super::*;
use crate::{
    migration::{
        down::{DownReport, files_rolled_back},
        utils::{
            generated_modules::markers::WAIT_MIGRATION, migration_status::MigrationStatus::*,
            migration_status::*,
        },
    },
    utils::Refusal,
};

const NOVELS: &str = r#"model! { Novel, table: "novels", pk: id => i32, enums: { Genre: [Roman, Policier] },
    { name: text [required], genre: choice [enum(Genre), required], } }"#;
const RENAMED: &str = r#"model! { Novel, table: "books", changed_from: "novels", pk: id => i32, enums: { Genre: [Tale [changed_from: "Roman"], Policier] },
    { title: text [required, changed_from: "name"], genre: choice [enum(Genre), required], pages: int [nullable], } }"#;

/// The files under `path`, with their content.
fn files_of_dir(dir: &TempDir, path: &str) -> Vec<(String, String)> {
    let under = Path::new(path).strip_prefix(dir.path()).unwrap();
    let mut files: Vec<_> = everything(dir)
        .into_iter()
        .filter(|(name, _)| Path::new(name).starts_with(under))
        .collect();
    files.sort();
    files
}

fn down(
    entities: &str,
    path: &str,
    count: usize,
    status: impl Fn(&str) -> MigrationStatus,
) -> Result<DownReport> {
    let modules = lib_modules(path).unwrap();
    let files: Vec<_> = modules
        .iter()
        .map(|name| (name.as_str(), status(name)))
        .collect();
    files_rolled_back(&paths(entities, path), migration_files(&files), count)
}

/// A project whose `first` is applied, then whose `second` is written: its
/// two folders, the migrations as `first` left them, and how many came since.
fn changed(
    dir: &TempDir,
    [first, second]: [&str; 2],
    engine: &TestEngine,
) -> (String, String, Vec<(String, String)>, usize) {
    let (entities, path) = project(dir);
    fs::write(format!("{entities}/novel.rs"), first).unwrap();
    run_on(&entities, &path, false, engine).unwrap();
    applied(&entities, &path, engine);
    let before = files_of_dir(dir, &path);
    let known = lib_modules(&path).unwrap().len();
    fs::write(format!("{entities}/novel.rs"), second).unwrap();
    run_on(&entities, &path, true, engine).unwrap();
    let count = lib_modules(&path).unwrap().len() - known;
    assert!(count > 0);
    (entities, path, before, count)
}

fn the_project_is_as_it_was_before_the_migrations(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path, before, count) = changed(&dir, [NOVELS, RENAMED], engine);
    applied(&entities, &path, engine);
    let cleared = fs::read_to_string(format!("{entities}/novel.rs")).unwrap();
    assert!(!cleared.contains("changed_from"), "{cleared}");

    // What the run before was refused for goes with the batch.
    let errors = Path::new(&path).join("errors").join("down");
    fs::create_dir_all(&errors).unwrap();
    fs::write(errors.join("novels.rs"), "// runique: before\n").unwrap();

    let report = down(&entities, &path, count, |_| Finished).unwrap();
    assert_eq!(report.undone.len(), count);
    assert!(report.kept.is_empty() && report.left_out.is_empty());
    assert_eq!(files_of_dir(&dir, &path), before);
    let model = fs::read_to_string(format!("{entities}/novel.rs")).unwrap();
    for name in ["novels", "name", "Roman"] {
        assert!(
            model.contains(&format!("changed_from: {name:?}")),
            "{model}"
        );
    }
}
on_every_engine!(the_project_is_as_it_was_before_the_migrations);

// Written and not applied, or applied and not finished: the snapshots know
// nothing of them, and the models still have their `changed_from`.
fn migrations_the_snapshots_do_not_have_only_lose_their_files(engine: &TestEngine) {
    for status in [NeverApplied, NotFinished] {
        let dir = TempDir::new();
        nothing_applied(engine);
        let (entities, path, before, count) = changed(&dir, [NOVELS, RENAMED], engine);
        let report = down(&entities, &path, count, |_| status).unwrap();
        assert_eq!(report.undone.len(), count);
        assert_eq!(files_of_dir(&dir, &path), before, "{status:?}");
        let model = fs::read_to_string(format!("{entities}/novel.rs")).unwrap();
        assert_eq!(model, RENAMED);
    }
}
on_every_engine!(migrations_the_snapshots_do_not_have_only_lose_their_files);

fn every_migration_taken_back_leaves_no_snapshot(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path, _, _) = changed(&dir, [NOVELS, RENAMED], engine);
    applied(&entities, &path, engine);
    down(&entities, &path, usize::MAX, |_| Finished).unwrap();
    assert!(lib_modules(&path).unwrap().is_empty());
    let left: Vec<String> = files_of_dir(&dir, &path)
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| !name.ends_with("lib.rs") && !name.ends_with("main.rs"))
        .collect();
    assert_eq!(left, Vec::<String>::new());
}
on_every_engine!(every_migration_taken_back_leaves_no_snapshot);

fn an_extension_goes_back_to_what_it_was(engine: &TestEngine) {
    let dir = TempDir::new();
    let two = r#"extend! { table: "eihwaz_users", fields: { about: text [changed_from: "bio"], city: text } }"#;
    let (entities, path, before, count) = changed(&dir, [PROFILE_BIO, two], engine);
    applied(&entities, &path, engine);
    down(&entities, &path, count, |_| Finished).unwrap();
    assert_eq!(files_of_dir(&dir, &path), before);
    let block = fs::read_to_string(format!("{entities}/novel.rs")).unwrap();
    assert_eq!(block, two);

    down(&entities, &path, usize::MAX, |_| Finished).unwrap();
    assert!(
        !Path::new(&extend_snapshot_dir(&path))
            .join("eihwaz_users.rs")
            .exists()
    );
}
on_every_engine!(an_extension_goes_back_to_what_it_was);

fn a_migration_written_by_hand_keeps_its_file(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path, _, _) = changed(&dir, [NOVELS, RENAMED], engine);
    applied(&entities, &path, engine);
    let by_hand = "m29990101_000000_fill_the_pages";
    let lib = fs::read_to_string(lib_path(&path)).unwrap();
    let mut state = parse_lib_state(&lib);
    state.mods.push(by_hand.to_string());
    state
        .entries
        .push(format!("Box::new({by_hand}::Migration)"));
    fs::write(lib_path(&path), render_lib(&state)).unwrap();
    fs::write(module_file_path(&path, by_hand), "// by hand\n").unwrap();
    let before = files_of_dir(&dir, &path);

    let report = down(&entities, &path, 1, |_| Finished).unwrap();
    assert_eq!(report.kept, [by_hand]);
    assert!(report.undone.is_empty());
    assert_eq!(files_of_dir(&dir, &path), before);
}
on_every_engine!(a_migration_written_by_hand_keeps_its_file);

// The snapshots could not be taken back: nothing is touched.
fn a_change_that_can_not_be_read_is_refused(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path, _, _) = changed(&dir, [NOVELS, RENAMED], engine);
    applied(&entities, &path, engine);
    let module = lib_modules(&path)
        .unwrap()
        .into_iter()
        .rfind(|name| name.ends_with("_books_table"))
        .unwrap();
    let file = module_file_path(&path, &module);
    let source = fs::read_to_string(&file).unwrap();
    assert!(!source.contains(WAIT_MIGRATION));
    let edited = source.replacen("Alias::new(\"title\")", "Alias::new(TITLE)", 1);
    assert_ne!(edited, source);
    fs::write(&file, edited).unwrap();
    let before = everything(&dir);

    let refused = down(&entities, &path, usize::MAX, |_| Finished).unwrap_err();
    let refusal = refused.downcast_ref::<Refusal>().unwrap();
    assert_eq!(
        refusal.key,
        runique_i18n::keys::cli::migrate::error::DOWN_CHANGE_UNKNOWN
    );
    assert_eq!(refusal.args, [file, "alter_table".to_string()]);
    assert_eq!(everything(&dir), before);
}
on_every_engine!(a_change_that_can_not_be_read_is_refused);
