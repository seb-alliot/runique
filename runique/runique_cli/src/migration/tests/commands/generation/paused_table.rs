//! A table on pause.
use super::{
    super::*,
    statement_steps::{write_and_run, written},
};

// A model put on pause (`managed: false`) has no file of any kind: no table,
// and not the enum it declares either. Its neighbours are migrated as usual.
fn a_paused_model_has_no_file_not_even_for_its_enum(engine: &TestEngine) {
    let dir = TempDir::new();
    let (entities, path) = project(&dir);
    let paused = format!(
        "{}, meta: {{ managed: false }} }}",
        BOOKS.strip_suffix(" }").unwrap()
    );
    write_and_run(&entities, &path, &[("book", &paused)], false, engine);
    run_on(&entities, &path, true, engine).unwrap();

    assert!(written(&path).is_empty(), "{:?}", written(&path));
    let migrations: Vec<String> = fs::read_dir(&path)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
        .filter(|name| name.starts_with('m') && name.ends_with(".rs"))
        .collect();
    assert!(migrations.is_empty(), "{migrations:?}");

    write_and_run(&entities, &path, &[("post", POSTS)], false, engine);
    assert_eq!(written(&path), ["create_posts_table"]);
}
on_every_engine!(a_paused_model_has_no_file_not_even_for_its_enum);
