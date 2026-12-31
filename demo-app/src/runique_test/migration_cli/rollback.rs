//! `migration up`, `down` and `status` beyond one change: several migrations,
//! a `down` stopped, an `up` the rows refuse, a migration written by hand.
use std::time::Duration;

use runique::tokio;

use super::{
    answers::{Answers, GIVE_NONE, Typed, YES},
    case::report,
    database::{ENGINE, Engine},
    project::{
        DOWN_DONE, Model, NOTHING, NOTHING_UNDONE, Project, READY, Rows, Step, UP_DONE, alone,
    },
};

const FIRST: Model = table!(
    "word",
    r#"Word, table: "words", pk: id => i32, { v: text [nullable], w: text [nullable] }"#
);
const SECOND: Model = table!(
    "word",
    r#"Word, table: "words", pk: id => i32, { v: text [nullable], x: text [nullable, changed_from: "w"] }"#
);
const THIRD: Model = table!(
    "word",
    r#"Word, table: "words", pk: id => i32, { v: text [nullable], x: text [nullable], n: int [default: 1] }"#
);

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn several_migrations_back_one_by_one_then_together() {
    let _alone = alone().await;
    let mut project = Project::create("batches").await;
    let _ = go_back_through(&mut project).await;
    report(project.close().await);
}

async fn go_back_through(project: &mut Project) -> Step {
    let mut states = Vec::new();
    let runs: [(&str, &[Model]); 4] = [
        ("seed", &[]),
        ("first", &[FIRST]),
        ("second", &[SECOND]),
        ("third", &[THIRD]),
    ];
    for (why, models) in runs {
        project.set_models(models);
        project.run(why, &["makemigrations"], &[READY])?;
        project.run(why, &["migration", "status"], &["Pending"])?;
        project.run(why, &["migration", "up"], &[UP_DONE])?;
        project.check_applied(why).await;
        states.push((
            why,
            project.migrations(),
            project.database.structure().await,
        ));
        // The name of a migration holds its second.
        tokio::time::sleep(Duration::from_millis(1100)).await;
    }
    let everything = states.last().map(|(_, _, last)| last.clone());

    project.run("none to undo", &["migration", "down", "-n", "0"], &[])?;
    if let Some((_, files, structure)) = states.last() {
        project.check_migrations("none to undo", files);
        project.check_structure("none to undo", structure).await;
    }

    // One by default.
    project.run("third undone", &["migration", "down"], &[DOWN_DONE])?;
    let (_, files, structure) = &states[2];
    project.check_migrations("third undone", files);
    project.check_structure("third undone", structure).await;
    project.check_applied("third undone").await;

    let two = ["migration", "down", "-n", "2"];
    project.run("second and first undone", &two, &[DOWN_DONE])?;
    let (_, files, structure) = &states[0];
    project.check_migrations("second and first undone", files);
    project
        .check_structure("second and first undone", structure)
        .await;
    project.check_applied("second and first undone").await;

    // More than there are: all of them, the framework's tables stay.
    project.run("everything undone", &["migration", "down", "-n", "99"], &[])?;
    let left = project.migration_names();
    project.check(left.is_empty(), || {
        format!("everything undone: {left:?} left")
    });
    project.check_applied("everything undone").await;

    // The last models at once give the same database.
    project.set_models(&[THIRD]);
    project.run("all again", &["makemigrations"], &[READY])?;
    project.run("all again", &["migration", "up"], &[UP_DONE])?;
    if let Some(everything) = everything {
        project.check_structure("all again", &everything).await;
    }
    project.run("nothing left to apply", &["migration", "up"], &[])?;
    project.run("all again", &["makemigrations"], &[NOTHING])
}

const REQUIRED: Model = table!(
    "item",
    r#"Item, table: "items", pk: id => i32, { n: int [required], code: text [required, unique] }"#
);
const NULLABLE: Model = table!(
    "item",
    r#"Item, table: "items", pk: id => i32, { n: int [nullable], code: text [required, unique] }"#
);
const WITHOUT_CODE: Model = table!(
    "item",
    r#"Item, table: "items", pk: id => i32, { n: int [nullable] }"#
);

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn a_down_that_needs_values() {
    let _alone = alone().await;
    let mut project = Project::create("down_values").await;
    let _ = stop_then_answer(&mut project).await;
    report(project.close().await);
}

async fn stop_then_answer(project: &mut Project) -> Step {
    project.set_models(&[REQUIRED]);
    project.run("required", &["makemigrations"], &[READY])?;
    project.run("required", &["migration", "up"], &[UP_DONE])?;
    project
        .write(&["INSERT INTO items (id, n, code) VALUES (1, 7, 'a')"])
        .await?;
    tokio::time::sleep(Duration::from_millis(1100)).await;
    project.set_models(&[NULLABLE]);
    project.run("nullable", &["makemigrations"], &[READY])?;
    project.run("nullable", &["migration", "up"], &[UP_DONE])?;
    project
        .write(&["INSERT INTO items (id, code) VALUES (2, 'b')"])
        .await?;
    let (files, structure) = (project.migrations(), project.database.structure().await);

    let down = ["migration", "down"];
    project.refused("nobody to answer", &down, &[NOTHING_UNDONE]);
    project.check_migrations("nobody to answer", &files);
    project
        .check_structure("nobody to answer", &structure)
        .await;

    let ran = project.typed(&down, |_, _| Some(GIVE_NONE.to_string()));
    let _ = project.judge("stopped", &down, ran, false, &[NOTHING_UNDONE]);
    project.check_migrations("stopped", &files);
    project.check_structure("stopped", &structure).await;

    let mut answers = Answers::new(YES, &[Typed::Column("items", "n", "4")]);
    project.answered("answered", &down, &[DOWN_DONE], &mut answers)?;
    let filled: [Rows; 1] = [("SELECT n FROM items ORDER BY id", &["7", "4"])];
    project.holds("answered", &filled, &[], &[]).await;

    // Two rows can't take the same value back in a unique column.
    project.set_models(&[WITHOUT_CODE]);
    project.run("dropped", &["makemigrations", "--force"], &[READY])?;
    project.run("dropped", &["migration", "up"], &[UP_DONE])?;
    let (files, structure) = (project.migrations(), project.database.structure().await);
    project.refused("no value for two rows", &down, &[NOTHING_UNDONE]);
    project.check_migrations("no value for two rows", &files);
    project
        .check_structure("no value for two rows", &structure)
        .await;

    // One row left: it takes the value typed.
    project.write(&["DELETE FROM items WHERE id = 2"]).await?;
    let mut answers = Answers::new(YES, &[Typed::Column("items", "code", "z")]);
    project.answered("one row", &down, &[DOWN_DONE], &mut answers)?;
    let filled: [Rows; 1] = [("SELECT code FROM items", &["z"])];
    project.holds("one row", &filled, &[], &[]).await;
    Ok(())
}

const FREE: Model = table!(
    "slot",
    r#"Slot, table: "slots", pk: id => i32, { a: text [nullable] }"#
);
const UNIQUE: Model = table!(
    "slot",
    r#"Slot, table: "slots", pk: id => i32, { a: text [nullable], b: text [nullable] }, meta: { unique_together: [(a)] }"#
);

/// Two rows hold what becomes unique: nothing of the migration stays.
#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn an_up_the_rows_refuse() {
    let _alone = alone().await;
    let mut project = Project::create("refused_rows").await;
    let _ = refuse_then_correct(&mut project).await;
    report(project.close().await);
}

async fn refuse_then_correct(project: &mut Project) -> Step {
    project.set_models(&[FREE]);
    project.run("free", &["makemigrations"], &[READY])?;
    project.run("free", &["migration", "up"], &[UP_DONE])?;
    project
        .write(&["INSERT INTO slots (id, a) VALUES (1, 'same'), (2, 'same')"])
        .await?;
    let structure = project.database.structure().await;

    project.set_models(&[UNIQUE]);
    project.run("unique", &["makemigrations"], &[READY])?;
    let (files, models) = (project.migrations(), project.models());
    // MySQL keeps each change as it is made: Runique takes them back.
    let says: &[&str] = match ENGINE {
        Engine::Mysql => &["a échoué sur", "Runique a défait ceux de cette migration"],
        _ => &["a échoué sur"],
    };
    project.refused("refused by the rows", &["migration", "up"], says);
    project
        .check_structure("refused by the rows", &structure)
        .await;
    project.check_migrations("refused by the rows", &files);
    project.check_models("refused by the rows", &models);

    project
        .write(&["UPDATE slots SET a = 'other' WHERE id = 2"])
        .await?;
    project.run("rows corrected", &["migration", "up"], &[UP_DONE])?;
    project.check_applied("rows corrected").await;
    project
        .holds(
            "rows corrected",
            &[("SELECT a FROM slots ORDER BY id", &["same", "other"])],
            &[],
            &["INSERT INTO slots (id, a) VALUES (3, 'same')"],
        )
        .await;
    Ok(())
}

const BY_HAND: &str = r#"use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Alias::new("by_hand"))
                    .col(ColumnDef::new(Alias::new("id")).integer().primary_key())
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Alias::new("by_hand")).to_owned())
            .await
    }
}
"#;
const BY_HAND_NAME: &str = "m29990101_000000_by_hand";

/// Its file is the developer's: `down` undoes it and leaves it there.
#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn a_migration_written_by_hand() {
    let _alone = alone().await;
    let mut project = Project::create("by_hand").await;
    let _ = run_by_hand(&mut project).await;
    report(project.close().await);
}

async fn run_by_hand(project: &mut Project) -> Step {
    project.set_models(&[FREE]);
    project.run("free", &["makemigrations"], &[READY])?;
    project.run("free", &["migration", "up"], &[UP_DONE])?;
    let library = project.migrations().remove("lib.rs").unwrap_or_default();

    let declared = library.replacen(
        "\npub struct Migrator;",
        &format!("mod {BY_HAND_NAME};\n\npub struct Migrator;"),
        1,
    );
    let Some(end) = declared.rfind("        ]") else {
        project.fail("lib.rs doesn't list its migrations as expected".to_string());
        return Ok(());
    };
    let (listed, rest) = declared.split_at(end);
    let listed = format!("{listed}            Box::new({BY_HAND_NAME}::Migration),\n{rest}");
    project.put_migration(&format!("{BY_HAND_NAME}.rs"), BY_HAND);
    project.put_migration("lib.rs", &listed);
    let files = project.migrations();

    let table: [Rows; 1] = [("SELECT count(*) FROM by_hand", &["0"])];
    project.run("by hand", &["migration", "up"], &[UP_DONE])?;
    project.check_applied("by hand").await;
    project.holds("by hand", &table, &[], &[]).await;
    project.run(
        "by hand, back",
        &["migration", "down"],
        &["écrite(s) à la main", BY_HAND_NAME],
    )?;
    project.check_migrations("by hand, back", &files);
    project
        .holds("by hand, back", &[], &[], &["SELECT id FROM by_hand"])
        .await;
    project.run("by hand, again", &["migration", "up"], &[UP_DONE])?;
    project.holds("by hand, again", &table, &[], &[]).await;

    project.run("by hand, taken away", &["migration", "down"], &[])?;
    project.remove_migration(&format!("{BY_HAND_NAME}.rs"));
    project.put_migration("lib.rs", &library);
    project.run("by hand, taken away", &["makemigrations"], &[NOTHING])?;
    project.check_applied("by hand, taken away").await;
    Ok(())
}
