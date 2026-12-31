//! `checkbox` and `multichoice` fields, whose values have a table of their own.
use runique::tokio;

use super::case::{Case, play};

const CASES: &[Case] = &[
    Case {
        name: "added",
        before: &[table!(
            "la",
            r#"La, table: "las", pk: id => i32, { title: text [nullable] }"#
        )],
        after: &[table!(
            "la",
            r#"La, table: "las", pk: id => i32, enums: { Ltag: [Red, Blue] }, { title: text [nullable], tags: checkbox [enum(Ltag)] }"#
        )],
        rows: &["INSERT INTO las (id, title) VALUES (1, 'kept')"],
        changed: &[("SELECT title FROM las", &["kept"])],
        accepted: &["INSERT INTO las_tags (id, owner_id, value) VALUES (1, 1, 'Red')"],
        refused: &[
            "INSERT INTO las_tags (id, owner_id, value) VALUES (1, 99, 'Red')",
            "INSERT INTO las_tags (id, owner_id, value) VALUES (1, 1, 'Red'), (2, 1, 'Red')",
        ],
        undone: &[("SELECT title FROM las", &["kept"])],
        ..Case::EMPTY
    },
    Case {
        name: "dropped",
        before: &[table!(
            "lb",
            r#"Lb, table: "lbs", pk: id => i32, enums: { Lsize: [Big, Small] }, { title: text [nullable], sizes: multichoice [enum(Lsize)] }"#
        )],
        after: &[table!(
            "lb",
            r#"Lb, table: "lbs", pk: id => i32, { title: text [nullable] }"#
        )],
        destroys: &["lbs_sizes"],
        rows: &[
            "INSERT INTO lbs (id, title) VALUES (1, 'kept')",
            "INSERT INTO lbs_sizes (id, owner_id, value) VALUES (1, 1, 'Big')",
        ],
        changed: &[("SELECT title FROM lbs", &["kept"])],
        undone: &[
            ("SELECT title FROM lbs", &["kept"]),
            ("SELECT count(*) FROM lbs_sizes", &["0"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "renamed_with_a_value",
        before: &[table!(
            "lc",
            r#"Lc, table: "lcs", pk: id => i32, enums: { Lgenre: [Roman, Essai] }, { title: text [nullable], genres: checkbox [enum(Lgenre)] }"#
        )],
        after: &[table!(
            "lc",
            r#"Lc, table: "lcs", pk: id => i32, enums: { Lgenre: [Novel [changed_from: "Roman"], Essai] }, { title: text [nullable], styles: checkbox [enum(Lgenre), changed_from: "genres"] }"#
        )],
        rows: &[
            "INSERT INTO lcs (id, title) VALUES (1, 'kept')",
            "INSERT INTO lcs_genres (id, owner_id, value) VALUES (1, 1, 'Roman')",
        ],
        changed: &[("SELECT concat(value, '') FROM lcs_styles", &["Novel"])],
        undone: &[("SELECT concat(value, '') FROM lcs_genres", &["Roman"])],
        ..Case::EMPTY
    },
    Case {
        name: "of_a_renamed_table",
        before: &[table!(
            "ld",
            r#"Ld, table: "lds", pk: id => i32, enums: { Lkind: [One, Two] }, { title: text [nullable], kinds: checkbox [enum(Lkind)] }"#
        )],
        after: &[table!(
            "ld",
            r#"Ld, table: "ldz", changed_from: "lds", pk: id => i32, enums: { Lkind: [One, Two] }, { title: text [nullable], kinds: checkbox [enum(Lkind)] }"#
        )],
        rows: &[
            "INSERT INTO lds (id, title) VALUES (1, 'kept')",
            "INSERT INTO lds_kinds (id, owner_id, value) VALUES (1, 1, 'Two')",
        ],
        changed: &[("SELECT concat(value, '') FROM ldz_kinds", &["Two"])],
        refused: &["INSERT INTO ldz_kinds (id, owner_id, value) VALUES (2, 99, 'One')"],
        undone: &[("SELECT concat(value, '') FROM lds_kinds", &["Two"])],
        ..Case::EMPTY
    },
];

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn every_change_of_a_list_field() {
    play("list_fields", CASES).await;
}
