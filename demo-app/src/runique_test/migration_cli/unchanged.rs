//! What says nothing of the database: no migration comes out of it.
use runique::tokio;

use super::{
    case::report,
    project::{Model, NOTHING, Project, READY, Step, UP_DONE, alone},
};

const APPLIED: &[Model] = &[
    table!(
        "book",
        r#"Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { title: text [required], pages: int [nullable], genre: choice [enum(Genre), nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [set_null] }, meta: { indexes: [(title), (pages)] }"#
    ),
    table!(
        "author",
        r#"Author, table: "authors", pk: id => i32, { name: text [nullable] }"#
    ),
];

const AUTHOR: Model = APPLIED[1];

/// The same tables, told in another way.
const SAME: &[(&str, &[Model])] = &[
    (
        "fields, values and indexes in another order",
        &[
            AUTHOR,
            table!(
                "book",
                r#"Book, table: "books", pk: id => i32, enums: { Genre: [Essai, Roman] }, { author_id: int [nullable], genre: choice [enum(Genre), nullable], pages: int [nullable], title: text [required] }, relations: { belongs_to: author via author_id [set_null] }, meta: { indexes: [(pages), (title)] }"#
            ),
        ],
    ),
    (
        "what only the forms and the admin read",
        &[
            AUTHOR,
            table!(
                "book",
                r#"Book, table: "books", pk: id => i32, enums: { Genre: [Roman: "Un roman", Essai] }, { title: text [required, label: "Titre", min_length: 2], pages: int [nullable, min: 1, max: 9000], genre: choice [enum(Genre), nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [set_null] }, meta: { ordering: [-title], verbose_name: "Livre", label: title, indexes: [(title), (pages)] }"#
            ),
        ],
    ),
    (
        "a relation without a column",
        &[
            APPLIED[0],
            table!(
                "author",
                r#"Author, table: "authors", pk: id => i32, { name: text [nullable] }, relations: { has_many: book via author_id as books }"#
            ),
        ],
    ),
    (
        "a changed_from that names nothing",
        &[
            APPLIED[0],
            table!(
                "author",
                r#"Author, table: "authors", pk: id => i32, { name: text [nullable, changed_from: "never_there"] }"#
            ),
        ],
    ),
    (
        "a read-only field, kept by something else",
        &[
            APPLIED[0],
            table!(
                "author",
                r#"Author, table: "authors", pk: id => i32, { name: text [nullable], seen: int [nullable, readonly] }"#
            ),
        ],
    ),
    (
        "a file moved to a folder",
        &[
            APPLIED[0],
            table!(
                "people/author",
                r#"Author, table: "authors", pk: id => i32, { name: text [nullable] }"#
            ),
        ],
    ),
    (
        "a new table set aside",
        &[
            APPLIED[0],
            AUTHOR,
            table!(
                "ghost",
                r#"Ghost, table: "ghosts", pk: id => i32, { a: text [nullable] }, meta: { managed: false }"#
            ),
        ],
    ),
    (
        "an applied table set aside, then changed",
        &[
            AUTHOR,
            table!(
                "book",
                r#"Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { title: text [nullable], more: int [required], genre: choice [enum(Genre), nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [set_null] }, meta: { managed: false }"#
            ),
        ],
    ),
];

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn models_told_in_another_way() {
    let _alone = alone().await;
    let mut project = Project::create("unchanged").await;
    let _ = tell_each(&mut project);
    report(project.close().await);
}

fn tell_each(project: &mut Project) -> Step {
    project.set_models(APPLIED);
    project.run("applied models", &["makemigrations"], &[READY])?;
    project.run("applied models", &["migration", "up"], &[UP_DONE])?;
    let files = project.migrations();
    for (why, models) in SAME {
        project.set_models(models);
        let _ = project.run(why, &["makemigrations"], &[NOTHING]);
        project.check_migrations(why, &files);
    }
    Ok(())
}
