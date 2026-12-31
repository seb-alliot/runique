//! What `makemigrations` refuses, `--force` or not: nothing is written.
use runique::tokio;

use super::{
    case::report,
    database::{ENGINE, Engine},
    project::{Model, NOTHING, Project, READY, Step, UP_DONE, alone},
};

const BOOK: Model = table!(
    "book",
    r#"Book, table: "books", pk: id => i32, { title: text [nullable] }"#
);
const GHOST: Model = table!(
    "ghost",
    r#"Ghost, table: "ghosts", pk: id => i32, { a: text [nullable] }"#
);
const PAIR: Model = table!(
    "pair",
    r#"Pair, table: "pairs", pk: (a, b), { a: int [required], b: int [required], v: text [nullable] }"#
);
const SITE: Model = table!(
    "site",
    r#"Site, table: "sites", pk: id => i32, enums: { Tag: [Red, Blue, Green] }, { country: text [required, max_length: 10], num: int [required], tag: choice [enum(Tag), nullable] }, meta: { unique_together: [(country, num)] }"#
);
const VISIT: Model = table!(
    "visit",
    r#"Visit, table: "visits", pk: id => i32, { country: text [required, max_length: 10], num: int [required] }, relations: { belongs_to: site via (country, num) to (country, num) [cascade] }"#
);

struct Refused {
    why: &'static str,
    /// Take the place of the applied model of the same file.
    models: &'static [Model],
    /// The files of the applied models taken away.
    without: &'static [&'static str],
    says: &'static [&'static str],
}

const EVERYWHERE: &[Refused] = &[
    Refused {
        why: "two models for a table",
        models: &[table!(
            "twin",
            r#"Twin, table: "books", pk: id => i32, { a: text [nullable] }"#
        )],
        without: &[],
        says: &["books"],
    },
    Refused {
        why: "two tables that differ by their case",
        models: &[table!(
            "cased",
            r#"Cased, table: "Books", pk: id => i32, { a: text [nullable] }"#
        )],
        without: &[],
        says: &["majuscules"],
    },
    Refused {
        why: "an enum declared twice",
        models: &[
            table!(
                "one",
                r#"One, table: "ones", pk: id => i32, enums: { Same: [A, B] }, { a: choice [enum(Same), nullable] }"#
            ),
            table!(
                "two",
                r#"Two, table: "twos", pk: id => i32, enums: { Same: [A, B] }, { a: choice [enum(Same), nullable] }"#
            ),
        ],
        without: &[],
        says: &["déclarés par plusieurs modèles"],
    },
    Refused {
        why: "another type of primary key",
        models: &[table!(
            "ghost",
            r#"Ghost, table: "ghosts", pk: id => i64, { a: text [nullable] }"#
        )],
        without: &[],
        says: &["clé primaire"],
    },
    Refused {
        why: "another name of primary key",
        models: &[table!(
            "ghost",
            r#"Ghost, table: "ghosts", pk: ref_id => i32, { a: text [nullable] }"#
        )],
        without: &[],
        says: &["clé primaire"],
    },
    Refused {
        why: "other fields in the primary key",
        models: &[table!(
            "pair",
            r#"Pair, table: "pairs", pk: (a, b, v), { a: int [required], b: int [required], v: text [required] }"#
        )],
        without: &[],
        says: &["clé primaire"],
    },
    Refused {
        why: "two columns from the same one",
        models: &[table!(
            "ghost",
            r#"Ghost, table: "ghosts", pk: id => i32, { x: text [nullable, changed_from: "a"], y: text [nullable, changed_from: "a"] }"#
        )],
        without: &[],
        says: &["se disent renommés depuis"],
    },
    Refused {
        why: "two tables from the same one",
        models: &[
            table!(
                "ghost_a",
                r#"GhostA, table: "ghost_as", changed_from: "ghosts", pk: id => i32, { a: text [nullable] }"#
            ),
            table!(
                "ghost_b",
                r#"GhostB, table: "ghost_bs", changed_from: "ghosts", pk: id => i32, { a: text [nullable] }"#
            ),
        ],
        without: &["ghost"],
        says: &["Deux tables se disent renommées"],
    },
    Refused {
        why: "a value removed from an enum in use",
        models: &[table!(
            "site",
            r#"Site, table: "sites", pk: id => i32, enums: { Tag: [Red, Blue] }, { country: text [required, max_length: 10], num: int [required], tag: choice [enum(Tag), nullable] }, meta: { unique_together: [(country, num)] }"#
        )],
        without: &[],
        says: &["Green", "changed_from"],
    },
    Refused {
        why: "a key to a model that doesn't exist",
        models: &[table!(
            "far",
            r#"Far, table: "fars", pk: id => i32, { x_id: int [nullable] }, relations: { belongs_to: nowhere via x_id [cascade] }"#
        )],
        without: &[],
        says: &["aucun modèle"],
    },
    Refused {
        why: "a key of one column to a key of several",
        models: &[table!(
            "far",
            r#"Far, table: "fars", pk: id => i32, { x_id: int [nullable] }, relations: { belongs_to: pair via x_id [cascade] }"#
        )],
        without: &[],
        says: &["a plusieurs champs"],
    },
    Refused {
        why: "a key to columns that are not unique together",
        models: &[table!(
            "far",
            r#"Far, table: "fars", pk: id => i32, { x: text [nullable], y: int [nullable] }, relations: { belongs_to: site via (y, x) to (num, country) [cascade] }"#
        )],
        without: &[],
        says: &["unique_together"],
    },
    Refused {
        why: "a key to a column that doesn't exist",
        models: &[table!(
            "far",
            r#"Far, table: "fars", pk: id => i32, { x: text [nullable], y: int [nullable] }, relations: { belongs_to: site via (x, y) to (country, nothing) [cascade] }"#
        )],
        without: &[],
        says: &["n'a pas de colonne"],
    },
    Refused {
        why: "columns a key points to, no longer unique",
        models: &[table!(
            "site",
            r#"Site, table: "sites", pk: id => i32, enums: { Tag: [Red, Blue, Green] }, { country: text [required, max_length: 10], num: int [required], tag: choice [enum(Tag), nullable] }"#
        )],
        without: &[],
        says: &["unique"],
    },
    Refused {
        why: "an index with too long a name",
        models: &[table!(
            "long",
            r#"Long, table: "a_table_with_a_name_of_forty_characters_", pk: id => i32, { a_column_with_a_name_of_forty_characters: text [nullable] }, meta: { indexes: [(a_column_with_a_name_of_forty_characters)] }"#
        )],
        without: &[],
        says: &["trop longs"],
    },
    Refused {
        why: "two files of the same name",
        models: &[table!(
            "shop/ghost",
            r#"Ghost2, table: "ghost2s", pk: id => i32, { a: text [nullable] }"#
        )],
        without: &[],
        says: &["portent le même nom"],
    },
    Refused {
        why: "a type that doesn't exist",
        models: &[table!(
            "bad",
            r#"Bad, table: "bads", pk: id => i32, { a: txt [nullable] }"#
        )],
        without: &[],
        says: &["invalide dans", "bad.rs"],
    },
    Refused {
        why: "the former word for a renamed column",
        models: &[table!(
            "bad",
            r#"Bad, table: "bads", pk: id => i32, { a: text [renamed_from: "b"] }"#
        )],
        without: &[],
        says: &["changed_from"],
    },
    Refused {
        why: "two models in a file",
        models: &[(
            "both",
            r#"model! { Lefty, table: "lefts", pk: id => i32, { a: text [nullable] } }
model! { Righty, table: "rights", pk: id => i32, { a: text [nullable] } }"#,
        )],
        without: &[],
        says: &["un modèle par fichier"],
    },
    Refused {
        why: "an extended table that is not of the framework",
        models: &[extension!(
            "bad",
            r#"table: "books", fields: { a: text [nullable] }"#
        )],
        without: &[],
        says: &["invalide dans", "bad.rs"],
    },
];

const NOT_POSTGRES: &[Refused] = &[
    Refused {
        why: "an array",
        models: &[table!(
            "arr",
            r#"Arr, table: "arrs", pk: id => i32, { a: array(text) [nullable] }"#
        )],
        without: &[],
        says: &["PostgreSQL"],
    },
    Refused {
        why: "an index made to search",
        models: &[table!(
            "sea",
            r#"Sea, table: "seas", pk: id => i32, { a: text [nullable] }, meta: { indexes: [(a) using icontains as "seas_a"] }"#
        )],
        without: &[],
        says: &["PostgreSQL"],
    },
    Refused {
        why: "an extension",
        models: &[table!(
            "ext",
            r#"Ext, table: "exts", pk: id => i32, { a: text [nullable] }, meta: { extensions: ["unaccent"] }"#
        )],
        without: &[],
        says: &["PostgreSQL"],
    },
];

const MYSQL: &[Refused] = &[
    Refused {
        why: "a unique long text",
        models: &[table!(
            "lng",
            r#"Lng, table: "lngs", pk: id => i32, { a: textarea [unique] }"#
        )],
        without: &[],
        says: &["index"],
    },
    Refused {
        why: "a partial index",
        models: &[table!(
            "prt",
            r#"Prt, table: "prts", pk: id => i32, { a: text [nullable] }, meta: { indexes: [(a) where (a isnull) as "prts_a"] }"#
        )],
        without: &[],
        says: &["where"],
    },
];

const POSTGRES: &[Refused] = &[Refused {
    why: "a unique json",
    models: &[table!(
        "jsn",
        r#"Jsn, table: "jsns", pk: id => i32, { a: json [unique, nullable] }"#
    )],
    without: &[],
    says: &["index"],
}];

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn models_no_migration_can_follow() {
    let _alone = alone().await;
    let mut project = Project::create("refusals").await;
    let _ = refuse_each(&mut project);
    report(project.close().await);
}

fn refuse_each(project: &mut Project) -> Step {
    let applied = [BOOK, GHOST, PAIR, SITE, VISIT];
    project.set_models(&applied);
    project.run("applied models", &["makemigrations"], &[READY])?;
    project.run("applied models", &["migration", "up"], &[UP_DONE])?;
    let files = project.migrations();

    let of_the_engine: &[&[Refused]] = match ENGINE {
        Engine::Postgres => &[EVERYWHERE, POSTGRES],
        Engine::Mysql => &[EVERYWHERE, NOT_POSTGRES, MYSQL],
        Engine::Sqlite => &[EVERYWHERE, NOT_POSTGRES],
    };
    for refused in of_the_engine.iter().copied().flatten() {
        let mut models: Vec<Model> = applied
            .into_iter()
            .filter(|(file, _)| {
                !refused.without.contains(file)
                    && !refused.models.iter().any(|(other, _)| other == file)
            })
            .collect();
        models.extend(refused.models);
        project.set_models(&models);
        project.refused(refused.why, &["makemigrations", "--force"], refused.says);
        project.check_migrations(refused.why, &files);
    }

    project.set_models(&applied);
    project.refused(
        "a folder that doesn't exist",
        &["makemigrations", "--entities", "src/nowhere"],
        &["Impossible de lire le dossier"],
    );
    project.refused(
        "a crate that doesn't exist",
        &["migration", "up", "--migrations", "nowhere/src"],
        &["Crate de migrations introuvable"],
    );
    project.run("after the refusals", &["makemigrations"], &[NOTHING])
}
