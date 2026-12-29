use super::*;

#[test]
fn the_target_names_the_engine_without_the_password() {
    let memory = DatabaseConfig::from_url("sqlite://test.db?mode=memory")
        .unwrap()
        .build();
    let shown = <ADb as TestTransaction>::describe(&memory);
    assert!(shown.contains("SQLite"), "{shown}");
    assert!(
        shown.contains(&*msg(
            runique_i18n::keys::framework::runique_test::label::IN_MEMORY
        )),
        "{shown}"
    );

    let remote = DatabaseConfig::from_url("postgres://u:secret@db.example/app")
        .unwrap()
        .build();
    let shown = <ADb as TestTransaction>::describe(&remote);
    assert!(
        shown.contains("db.example") && !shown.contains("secret"),
        "{shown}"
    );
    assert!(
        !shown.contains(&*msg(
            runique_i18n::keys::framework::runique_test::label::IN_MEMORY
        )),
        "{shown}"
    );
}
