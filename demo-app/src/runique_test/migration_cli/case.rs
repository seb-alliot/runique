//! A change of the models, and how it is run: there, back, and there again.
use super::{
    answers::{Answers, Typed, YES},
    database::{ENGINE, Engine},
    project::{
        DOWN_DONE, Model, NOTHING, NOTHING_UNDONE, Project, READY, Rows, Step, UP_DONE, alone,
    },
};

/// A model file: its path in `src/entities`, and what its `model!` holds.
macro_rules! table {
    ($file:literal, $model:literal) => {
        (
            $file,
            concat!("use runique::prelude::*;\n\nmodel! { ", $model, " }\n"),
        )
    };
}

/// Same for an `extend!` on a table of the framework.
macro_rules! extension {
    ($file:literal, $block:literal) => {
        (
            $file,
            concat!("use runique::prelude::*;\n\nextend! { ", $block, " }\n"),
        )
    };
}

pub struct Case {
    pub name: &'static str,
    /// The engines that have what the models ask for.
    pub engines: &'static [Engine],
    pub before: &'static [Model],
    pub after: &'static [Model],
    /// Written in the tables before they change.
    pub rows: &'static [&'static str],
    /// The tables with a destructive change: the only ones the command may
    /// ask about, and the answer is yes. Empty: the change is not destructive.
    pub destroys: &'static [&'static str],
    /// The value given to the rows of a column that becomes required.
    pub filled: &'static [Typed],
    /// Once changed: what the tables hold, take and refuse.
    pub changed: &'static [Rows],
    pub accepted: &'static [&'static str],
    pub refused: &'static [&'static str],
    /// Written in the changed tables, before going back.
    pub used: &'static [&'static str],
    /// The value `migration down` asks for, for the rows left without one.
    pub typed: &'static [Typed],
    /// Once back: what the tables hold and refuse.
    pub undone: &'static [Rows],
    pub refused_again: &'static [&'static str],
}

impl Case {
    pub const EMPTY: Self = Self {
        name: "",
        engines: &[Engine::Postgres, Engine::Mysql, Engine::Sqlite],
        before: &[],
        after: &[],
        rows: &[],
        destroys: &[],
        filled: &[],
        changed: &[],
        accepted: &[],
        refused: &[],
        used: &[],
        typed: &[],
        undone: &[],
        refused_again: &[],
    };

    /// The questions `makemigrations` asks about this change.
    fn questions(&self) -> impl Iterator<Item = String> {
        let tables = self.destroys.iter().map(|table| table.to_string());
        tables.chain(self.filled.iter().map(Typed::question))
    }
}

/// Runs `cases` in one project, which compiles its migrations once per step
/// for all of them: each has tables and enums of its own. When a command stops,
/// each case is run again alone, to tell which one stops it.
pub async fn play(theme: &str, cases: &[Case]) {
    let _alone = alone().await;
    let (here, elsewhere): (Vec<&Case>, Vec<&Case>) = cases
        .iter()
        .partition(|case| case.engines.contains(&ENGINE));
    for case in elsewhere {
        println!("{theme}, {}: not run on {ENGINE:?}", case.name);
    }

    let (stopped, mut failures) = there_and_back(theme, &here).await;
    if stopped.is_err() && here.len() > 1 {
        let together = std::mem::take(&mut failures);
        for (number, case) in here.iter().enumerate() {
            let (_, alone) = there_and_back(&format!("{theme}_{number}"), &[*case]).await;
            failures.extend(
                alone
                    .into_iter()
                    .map(|failure| format!("[{}] {failure}", case.name)),
            );
        }
        // Every case passes alone: it is their mix that doesn't.
        if failures.is_empty() {
            failures = together;
        }
    }
    report(failures);
}

/// Fails the test with everything that went wrong.
pub fn report(failures: Vec<String>) {
    assert!(
        failures.is_empty(),
        "{} failure(s):\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}

async fn there_and_back(name: &str, cases: &[&Case]) -> (Step, Vec<String>) {
    let mut project = Project::create(name).await;
    let stopped = steps(&mut project, name, cases).await;
    (stopped, project.close().await)
}

async fn steps(project: &mut Project, name: &str, cases: &[&Case]) -> Step {
    // The former models, and their rows.
    project.set_models(&models(cases, |case| case.before));
    project.run("former models", &["makemigrations"], &[READY])?;
    project.run("former models", &["migration", "up"], &[UP_DONE])?;
    project.check_applied("former models").await;
    for case in cases {
        project.write(case.rows).await?;
    }
    let former = project.database.structure().await;
    let files = project.migrations();
    let count = project.migration_names().len();

    // The change is written once its questions are answered.
    project.set_models(&models(cases, |case| case.after));
    let edited = project.models();
    let mut questions: Vec<String> = cases.iter().flat_map(|case| case.questions()).collect();
    questions.sort();
    if !questions.is_empty() {
        project.refused(
            "change, nobody to answer",
            &["makemigrations"],
            &["Changements destructifs détectés", "--force"],
        );
        project.check_migrations("change, nobody to answer", &files);
    }
    let filled: Vec<Typed> = cases.iter().flat_map(|case| case.filled).copied().collect();
    let write = |project: &mut Project, why: &str| {
        let mut answers = Answers::new(YES, &filled);
        let written = project.answered(why, &["makemigrations"], &[READY], &mut answers);
        same_questions(project, why, answers, &questions);
        written
    };
    write(project, "change")?;
    let written = (project.migration_names().len() - count).to_string();
    project.run("change", &["migration", "up"], &[UP_DONE])?;
    project.check_applied("change").await;
    let changed = project.database.structure().await;
    for case in cases {
        let why = format!("{}, changed", case.name);
        project
            .holds(&why, case.changed, case.accepted, case.refused)
            .await;
    }
    let current = project.models();
    for (path, text) in &current {
        project.check(!text.contains("changed_from"), || {
            format!("{path} still has its changed_from once applied")
        });
    }
    project.run("change applied", &["makemigrations"], &[NOTHING])?;

    // Back: the rows without a value to go back to are asked about.
    for case in cases {
        project.write(case.used).await?;
    }
    let typed: Vec<Typed> = cases.iter().flat_map(|case| case.typed).copied().collect();
    let mut questions_back: Vec<String> = typed.iter().map(Typed::question).collect();
    questions_back.sort();
    let down = ["migration", "down", "-n", written.as_str()];
    if !typed.is_empty() {
        project.refused("back, nobody to answer", &down, &[NOTHING_UNDONE]);
        project
            .check_structure("back, nobody to answer", &changed)
            .await;
    }
    let mut answers = Answers::new(YES, &typed);
    let undone = project.answered("back", &down, &[DOWN_DONE], &mut answers);
    same_questions(project, "back", answers, &questions_back);
    undone?;
    project.check_structure("back", &former).await;
    project.check_migrations("back", &files);
    project.check_models("back", &edited);
    project.check_applied("back").await;
    for case in cases {
        let why = format!("{}, back", case.name);
        project
            .holds(&why, case.undone, &[], case.refused_again)
            .await;
    }

    // There again.
    write(project, "change again")?;
    project.run("change again", &["migration", "up"], &[UP_DONE])?;
    project.check_structure("change again", &changed).await;
    project.check_applied("change again").await;

    // A database created from the models as they are now is the same.
    let mut fresh = Project::create(&format!("{name}_new")).await;
    fresh.set_model_files(&current);
    let created = fresh
        .run("new database", &["makemigrations"], &[READY])
        .and_then(|()| fresh.run("new database", &["migration", "up"], &[UP_DONE]));
    if created.is_ok() {
        fresh.check_structure("new database", &changed).await;
    }
    project.failures.extend(fresh.close().await);
    created
}

fn models(cases: &[&Case], of: impl Fn(&Case) -> &'static [Model]) -> Vec<Model> {
    cases.iter().flat_map(|case| of(case)).copied().collect()
}

/// Every destructive change was asked about, and nothing else was.
fn same_questions(project: &mut Project, why: &str, answers: Answers, wanted: &[String]) {
    let mut asked = answers.asked;
    asked.sort();
    project.check(asked == wanted, || {
        format!("{why}: the command asked about {asked:?}, not {wanted:?}")
    });
}
