//! The questions of `makemigrations`: refused, answered wrong, left; and what
//! `--force` does without asking.
use runique::tokio;

use super::{
    answers::{Answers, BACKSPACE, ENTER, GIVE_A_VALUE, GIVE_NONE, NO, Typed, YES},
    case::report,
    project::{Model, NOTHING, Project, READY, Step, UP_DONE, alone},
};

const NOTE: Model = table!(
    "note",
    r#"Note, table: "notes", pk: id => i32, { title: text [nullable], body: text [nullable] }"#
);
const CALM: Model = table!(
    "calm",
    r#"Calm, table: "calms", pk: id => i32, { a: text [nullable] }"#
);
/// A column is lost.
const NOTE_REDUCED: Model = table!(
    "note",
    r#"Note, table: "notes", pk: id => i32, { title: text [nullable] }"#
);
/// Nothing is lost.
const CALM_EXTENDED: Model = table!(
    "calm",
    r#"Calm, table: "calms", pk: id => i32, { a: text [nullable], b: text [nullable] }"#
);
const NOTE_WITH_PAGES: Model = table!(
    "note",
    r#"Note, table: "notes", pk: id => i32, { title: text [nullable], pages: int [required] }"#
);
/// No value suits two rows of a unique column.
const NOTE_WITH_CODE: Model = table!(
    "note",
    r#"Note, table: "notes", pk: id => i32, { title: text [nullable], pages: int [required], code: text [required, unique] }"#
);

const SET_ASIDE: &str = "Mises en pause pour ce lancement";

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn every_answer_to_a_question() {
    let _alone = alone().await;
    let mut project = Project::create("questions").await;
    let _ = answer_each(&mut project).await;
    report(project.close().await);
}

async fn answer_each(project: &mut Project) -> Step {
    project.set_models(&[NOTE, CALM]);
    project.run("applied models", &["makemigrations"], &[READY])?;
    project.run("applied models", &["migration", "up"], &[UP_DONE])?;
    project
        .write(&["INSERT INTO notes (id, title, body) VALUES (1, 'a', 'b'), (2, 'c', 'd')"])
        .await?;
    let applied = project.migrations();

    // No: the table waits, the others go on.
    project.set_models(&[NOTE_REDUCED, CALM_EXTENDED]);
    let mut answers = Answers::new(NO, &[]);
    project.answered(
        "no to a table",
        &["makemigrations"],
        &[SET_ASIDE, "notes", "1 fichier(s)"],
        &mut answers,
    )?;
    project.check(answers.asked == ["notes"], || {
        format!("no to a table: asked about {:?}", answers.asked)
    });
    let written = new_migrations(project, &applied);
    project.check(written.len() == 1 && written[0].contains("calms"), || {
        format!("no to a table: {written:?} was written")
    });

    // Yes, this time: the migration that waited is written again with it.
    let mut answers = Answers::new(YES, &[]);
    project.answered(
        "yes to the table",
        &["makemigrations"],
        &["2 fichier(s)"],
        &mut answers,
    )?;

    // The models back as they were take the waiting migrations away.
    project.set_models(&[NOTE, CALM]);
    project.run("models put back", &["makemigrations"], &["retirée(s)"])?;
    project.check_migrations("models put back", &applied);

    // Without a question, and without a terminal.
    project.set_models(&[NOTE_REDUCED, CALM]);
    project.run("--force", &["makemigrations", "--force"], &[READY])?;
    let pending = project.migrations();
    project.run(
        "--force twice",
        &["makemigrations", "--force"],
        &["inchangée(s)"],
    )?;
    project.check_migrations("--force twice", &pending);
    project.run("--force", &["migration", "up"], &[UP_DONE])?;
    let reduced = project.migrations();

    // A value the column doesn't take is asked for again.
    project.set_models(&[NOTE_WITH_PAGES, CALM]);
    let mut wrong_first = WrongFirst::default();
    let args = ["makemigrations"];
    let ran = project.typed(&args, |question, shown| wrong_first.reply(question, shown));
    project.judge(
        "a value of another type",
        &args,
        ran,
        true,
        &["ne convient pas", READY],
    )?;
    project.set_models(&[NOTE_REDUCED, CALM]);
    project.run(
        "models put back again",
        &["makemigrations"],
        &["retirée(s)"],
    )?;

    // No value given: the table waits.
    project.set_models(&[NOTE_WITH_PAGES, CALM]);
    let ran = project.typed(&args, |_, _| Some(GIVE_NONE.to_string()));
    project.judge("no value given", &args, ran, true, &[SET_ASIDE, "notes"])?;
    project.check_migrations("no value given", &reduced);

    let mut answers = Answers::new(YES, &[Typed::Column("notes", "pages", "9")]);
    project.answered("a value given", &args, &[READY], &mut answers)?;
    project.run("a value given", &["migration", "up"], &[UP_DONE])?;
    project
        .holds(
            "a value given",
            &[("SELECT pages FROM notes", &["9", "9"])],
            &[],
            &["INSERT INTO notes (id) VALUES (3)"],
        )
        .await;
    let filled = project.migrations();

    // Nothing to ask: the table waits by itself.
    project.set_models(&[NOTE_WITH_CODE, CALM]);
    let mut answers = Answers::new(YES, &[]);
    project.answered(
        "no value for every row",
        &args,
        &["aucune valeur ne peut convenir", SET_ASIDE],
        &mut answers,
    )?;
    project.check(answers.asked.is_empty(), || {
        format!("no value for every row: asked about {:?}", answers.asked)
    });
    project.check_migrations("no value for every row", &filled);

    project.set_models(&[NOTE_WITH_PAGES, CALM]);
    project.run("at the end", &["makemigrations"], &[NOTHING])
}

fn new_migrations(project: &Project, before: &super::project::Files) -> Vec<String> {
    let mut names = project.migration_names();
    names.retain(|name| !before.contains_key(&format!("{name}.rs")));
    names
}

/// Types a text for a number, then a number.
#[derive(Default)]
struct WrongFirst {
    typed_wrong: bool,
}

impl WrongFirst {
    fn reply(&mut self, question: &str, shown: &str) -> Option<String> {
        if !question.contains("Valeur de «") {
            return Some(GIVE_A_VALUE.to_string());
        }
        if !self.typed_wrong {
            self.typed_wrong = true;
            return Some(format!("abc{ENTER}"));
        }
        // The refused text stays on the line.
        shown
            .contains("ne convient pas")
            .then(|| format!("{}9{ENTER}", BACKSPACE.repeat(3)))
    }
}

/// A table set aside takes with it the one that needs it.
#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn no_to_a_table_another_one_depends_on() {
    let _alone = alone().await;
    let mut project = Project::create("dependents").await;
    let _ = refuse_the_target(&mut project).await;
    report(project.close().await);
}

async fn refuse_the_target(project: &mut Project) -> Step {
    let renamed_and_reduced = table!(
        "note",
        r#"Note, table: "memos", changed_from: "notes", pk: id => i32, { title: text [nullable] }"#
    );
    let pointing_to_it = table!(
        "line",
        r#"Line, table: "lines_", pk: id => i32, { note_id: int [nullable] }, relations: { belongs_to: note via note_id [cascade] }"#
    );
    project.set_models(&[NOTE]);
    project.run("applied models", &["makemigrations"], &[READY])?;
    project.run("applied models", &["migration", "up"], &[UP_DONE])?;
    let applied = project.migrations();

    project.set_models(&[renamed_and_reduced, pointing_to_it]);
    let mut answers = Answers::new(NO, &[]);
    project.answered(
        "no to the target",
        &["makemigrations"],
        &[SET_ASIDE, "lines_ : mise en pause aussi"],
        &mut answers,
    )?;
    project.check_migrations("no to the target", &applied);

    let mut answers = Answers::new(YES, &[]);
    project.answered(
        "yes to the target",
        &["makemigrations"],
        &[READY],
        &mut answers,
    )?;
    project.run("yes to the target", &["migration", "up"], &[UP_DONE])?;
    project.check_applied("yes to the target").await;
    project
        .holds(
            "yes to the target",
            &[("SELECT count(*) FROM memos", &["0"])],
            &[],
            &["INSERT INTO lines_ (id, note_id) VALUES (1, 99)"],
        )
        .await;
    Ok(())
}
