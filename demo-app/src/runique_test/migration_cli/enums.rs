//! Enums and their values. PostgreSQL has a type for each; elsewhere the
//! column is a text, and only its rows change.
use runique::tokio;

use super::{
    answers::Typed,
    case::{Case, play},
    database::Engine,
};

const VALUES: &[Case] = &[
    // The rows on the value that leaves take another one, asked by `down`.
    Case {
        name: "added",
        before: &[table!(
            "fa",
            r#"Fa, table: "fas", pk: id => i32, enums: { Fgenre: [Roman, Essai] }, { g: choice [enum(Fgenre), nullable] }"#
        )],
        after: &[table!(
            "fa",
            r#"Fa, table: "fas", pk: id => i32, enums: { Fgenre: [Roman, Essai, Conte] }, { g: choice [enum(Fgenre), nullable] }"#
        )],
        rows: &["INSERT INTO fas (id, g) VALUES (1, 'Roman'), (2, 'Essai')"],
        used: &["INSERT INTO fas (id, g) VALUES (3, 'Conte')"],
        typed: &[Typed::EnumRows("fgenre", "Conte", "Essai")],
        changed: &[(
            "SELECT concat(g, '') FROM fas ORDER BY id",
            &["Roman", "Essai"],
        )],
        undone: &[(
            "SELECT concat(g, '') FROM fas ORDER BY id",
            &["Roman", "Essai", "Essai"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "added_and_used_as_the_default",
        before: &[table!(
            "fb",
            r#"Fb, table: "fbs", pk: id => i32, enums: { Fmood: [Sad, Calm] }, { m: choice [enum(Fmood), nullable] }"#
        )],
        after: &[table!(
            "fb",
            r#"Fb, table: "fbs", pk: id => i32, enums: { Fmood: [Sad, Calm, Glad] }, { m: choice [enum(Fmood), default: "Glad"] }"#
        )],
        destroys: &["fbs"],
        rows: &["INSERT INTO fbs (id, m) VALUES (1, 'Sad')"],
        changed: &[("SELECT concat(m, '') FROM fbs", &["Sad"])],
        accepted: &["INSERT INTO fbs (id) VALUES (2)"],
        undone: &[("SELECT concat(m, '') FROM fbs", &["Sad"])],
        ..Case::EMPTY
    },
    Case {
        name: "renamed_with_the_default_that_uses_it",
        before: &[table!(
            "fc",
            r#"Fc, table: "fcs", pk: id => i32, enums: { Fkind: [Roman, Essai] }, { g: choice [enum(Fkind), default: "Roman"] }"#
        )],
        after: &[table!(
            "fc",
            r#"Fc, table: "fcs", pk: id => i32, enums: { Fkind: [Novel [changed_from: "Roman"], Essai] }, { g: choice [enum(Fkind), default: "Novel"] }"#
        )],
        rows: &["INSERT INTO fcs (id, g) VALUES (1, 'Roman'), (2, 'Essai')"],
        changed: &[(
            "SELECT concat(g, '') FROM fcs ORDER BY id",
            &["Novel", "Essai"],
        )],
        undone: &[(
            "SELECT concat(g, '') FROM fcs ORDER BY id",
            &["Roman", "Essai"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "renamed_then_used_by_a_new_column",
        before: &[table!(
            "fd",
            r#"Fd, table: "fds", pk: id => i32, enums: { Fsize: [Big, Small] }, { a: choice [enum(Fsize), nullable] }"#
        )],
        after: &[table!(
            "fd",
            r#"Fd, table: "fds", pk: id => i32, enums: { Fsize: [Large [changed_from: "Big"], Small] }, { a: choice [enum(Fsize), nullable], b: choice [enum(Fsize), default: "Large"] }"#
        )],
        rows: &["INSERT INTO fds (id, a) VALUES (1, 'Big')"],
        changed: &[
            ("SELECT concat(a, '') FROM fds", &["Large"]),
            ("SELECT concat(b, '') FROM fds", &["Large"]),
        ],
        undone: &[("SELECT concat(a, '') FROM fds", &["Big"])],
        ..Case::EMPTY
    },
    // The value comes back in the enum, not in the rows.
    Case {
        name: "merged_into_another",
        before: &[table!(
            "fe",
            r#"Fe, table: "fes", pk: id => i32, enums: { Fstate: [Open, Closed, Late] }, { s: choice [enum(Fstate), nullable] }"#
        )],
        after: &[table!(
            "fe",
            r#"Fe, table: "fes", pk: id => i32, enums: { Fstate: [Open, Closed [changed_from: "Late"]] }, { s: choice [enum(Fstate), nullable] }"#
        )],
        destroys: &["fes"],
        rows: &["INSERT INTO fes (id, s) VALUES (1, 'Open'), (2, 'Closed'), (3, 'Late')"],
        changed: &[(
            "SELECT concat(s, '') FROM fes ORDER BY id",
            &["Open", "Closed", "Closed"],
        )],
        undone: &[(
            "SELECT concat(s, '') FROM fes ORDER BY id",
            &["Open", "Closed", "Closed"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "refused_outside_the_enum",
        engines: &[Engine::Postgres],
        before: &[table!(
            "ff",
            r#"Ff, table: "ffs", pk: id => i32, { s: text [nullable] }"#
        )],
        after: &[table!(
            "ff",
            r#"Ff, table: "ffs", pk: id => i32, enums: { Fstep: [First, Last] }, { s: choice [enum(Fstep), nullable] }"#
        )],
        destroys: &["ffs"],
        rows: &["INSERT INTO ffs (id, s) VALUES (1, 'First')"],
        changed: &[("SELECT concat(s, '') FROM ffs", &["First"])],
        accepted: &["INSERT INTO ffs (id, s) VALUES (2, 'Last')"],
        refused: &["INSERT INTO ffs (id, s) VALUES (2, 'Middle')"],
        undone: &[("SELECT s FROM ffs", &["First"])],
        ..Case::EMPTY
    },
];

const TYPES: &[Case] = &[
    Case {
        name: "created_with_a_new_column",
        before: &[table!(
            "ga",
            r#"Ga, table: "gas", pk: id => i32, { a: text [nullable] }"#
        )],
        after: &[table!(
            "ga",
            r#"Ga, table: "gas", pk: id => i32, enums: { Gtone: [Low, High] }, { a: text [nullable], t: choice [enum(Gtone), default: "Low"] }"#
        )],
        rows: &["INSERT INTO gas (id, a) VALUES (1, 'x')"],
        changed: &[("SELECT concat(t, '') FROM gas", &["Low"])],
        undone: &[("SELECT a FROM gas", &["x"])],
        ..Case::EMPTY
    },
    Case {
        name: "renamed",
        before: &[table!(
            "gb",
            r#"Gb, table: "gbs", pk: id => i32, enums: { Gone: [Roman, Essai] }, { g: choice [enum(Gone), default: "Roman"] }"#
        )],
        after: &[table!(
            "gb",
            r#"Gb, table: "gbs", pk: id => i32, enums: { Gtwo: [Roman, Essai] }, { g: choice [enum(Gtwo), default: "Roman"] }"#
        )],
        rows: &["INSERT INTO gbs (id, g) VALUES (1, 'Essai')"],
        changed: &[("SELECT concat(g, '') FROM gbs", &["Essai"])],
        undone: &[("SELECT concat(g, '') FROM gbs", &["Essai"])],
        ..Case::EMPTY
    },
    Case {
        name: "with_a_name_of_its_own",
        before: &[table!(
            "gc",
            r#"Gc, table: "gcs", pk: id => i32, enums: { Gkind as "BookKind": [Roman, Essai] }, { g: choice [enum(Gkind), nullable] }"#
        )],
        after: &[table!(
            "gc",
            r#"Gc, table: "gcs", pk: id => i32, enums: { Gkind as "BookKind": [Roman, Essai, Conte] }, { g: choice [enum(Gkind), nullable], n: int [nullable] }"#
        )],
        rows: &["INSERT INTO gcs (id, g) VALUES (1, 'Essai')"],
        changed: &[("SELECT concat(g, '') FROM gcs", &["Essai"])],
        accepted: &["INSERT INTO gcs (id, g) VALUES (2, 'Conte')"],
        undone: &[("SELECT concat(g, '') FROM gcs", &["Essai"])],
        ..Case::EMPTY
    },
    Case {
        name: "of_whole_numbers",
        before: &[table!(
            "gd",
            r#"Gd, table: "gds", pk: id => i32, { a: text [nullable] }"#
        )],
        after: &[table!(
            "gd",
            r#"Gd, table: "gds", pk: id => i32, enums: { Glevel: i16 [Low = 1, High = 2] }, { a: text [nullable], l: choice [enum(Glevel), nullable] }"#
        )],
        rows: &["INSERT INTO gds (id, a) VALUES (1, 'x')"],
        changed: &[("SELECT concat(l, '') FROM gds WHERE l IS NOT NULL", &[])],
        accepted: &["INSERT INTO gds (id, l) VALUES (2, 2)"],
        undone: &[("SELECT a FROM gds", &["x"])],
        ..Case::EMPTY
    },
    Case {
        name: "entered_by_a_column",
        before: &[table!(
            "ge",
            r#"Ge, table: "ges", pk: id => i32, { g: text [nullable] }"#
        )],
        after: &[table!(
            "ge",
            r#"Ge, table: "ges", pk: id => i32, enums: { Genter: [Roman, Essai] }, { g: choice [enum(Genter), nullable] }"#
        )],
        destroys: &["ges"],
        rows: &["INSERT INTO ges (id, g) VALUES (1, 'Roman'), (2, NULL)"],
        changed: &[(
            "SELECT count(*) FROM ges WHERE concat(g, '') = 'Roman'",
            &["1"],
        )],
        undone: &[("SELECT g FROM ges ORDER BY id", &["Roman", "-"])],
        ..Case::EMPTY
    },
    Case {
        name: "left_by_its_column",
        before: &[table!(
            "gf",
            r#"Gf, table: "gfs", pk: id => i32, enums: { Gleft: [Roman, Essai] }, { g: choice [enum(Gleft), nullable] }"#
        )],
        after: &[table!(
            "gf",
            r#"Gf, table: "gfs", pk: id => i32, { g: text [nullable] }"#
        )],
        destroys: &["gfs"],
        rows: &["INSERT INTO gfs (id, g) VALUES (1, 'Roman')"],
        changed: &[("SELECT g FROM gfs", &["Roman"])],
        accepted: &["INSERT INTO gfs (id, g) VALUES (2, 'anything')"],
        undone: &[("SELECT concat(g, '') FROM gfs", &["Roman"])],
        ..Case::EMPTY
    },
    Case {
        name: "left_for_another_one",
        before: &[table!(
            "gg",
            r#"Gg, table: "ggs", pk: id => i32, enums: { Gfrom: [Roman, Essai], Ginto: [Essai, Roman, Conte] }, { a: choice [enum(Gfrom), nullable], b: choice [enum(Gfrom), nullable], c: choice [enum(Ginto), nullable] }"#
        )],
        after: &[table!(
            "gg",
            r#"Gg, table: "ggs", pk: id => i32, enums: { Gfrom: [Roman, Essai], Ginto: [Essai, Roman, Conte] }, { a: choice [enum(Ginto), nullable], b: choice [enum(Gfrom), nullable], c: choice [enum(Ginto), nullable] }"#
        )],
        destroys: &["ggs"],
        rows: &["INSERT INTO ggs (id, a) VALUES (1, 'Essai')"],
        changed: &[("SELECT concat(a, '') FROM ggs", &["Essai"])],
        accepted: &["INSERT INTO ggs (id, a) VALUES (2, 'Conte')"],
        undone: &[("SELECT concat(a, '') FROM ggs", &["Essai"])],
        ..Case::EMPTY
    },
    Case {
        name: "dropped_with_its_column",
        before: &[table!(
            "gh",
            r#"Gh, table: "ghs", pk: id => i32, enums: { Gcolumn: [Roman, Essai] }, { a: text [nullable], g: choice [enum(Gcolumn), nullable] }"#
        )],
        after: &[table!(
            "gh",
            r#"Gh, table: "ghs", pk: id => i32, { a: text [nullable] }"#
        )],
        destroys: &["ghs"],
        rows: &["INSERT INTO ghs (id, a, g) VALUES (1, 'kept', 'Roman')"],
        changed: &[("SELECT a FROM ghs", &["kept"])],
        undone: &[("SELECT a FROM ghs", &["kept"])],
        ..Case::EMPTY
    },
    Case {
        name: "dropped_with_its_table",
        before: &[table!(
            "gi",
            r#"Gi, table: "gis", pk: id => i32, enums: { Gtable: [Roman, Essai] }, { g: choice [enum(Gtable), nullable] }"#
        )],
        destroys: &["gis"],
        rows: &["INSERT INTO gis (id, g) VALUES (1, 'Roman')"],
        undone: &[("SELECT count(*) FROM gis", &["0"])],
        ..Case::EMPTY
    },
    Case {
        name: "arrays",
        engines: &[Engine::Postgres],
        before: &[table!(
            "gj",
            r#"Gj, table: "gjs", pk: id => i32, { a: text [nullable], old_words: array(text) [nullable] }"#
        )],
        after: &[table!(
            "gj",
            r#"Gj, table: "gjs", pk: id => i32, enums: { Gtag: [Red, Blue] }, { a: text [nullable], tags: array(Gtag) [nullable], words: array(text) [default: ["a"]], numbers: array(i32) [nullable], dates: array(timestamp) [nullable] }"#
        )],
        destroys: &["gjs"],
        rows: &["INSERT INTO gjs (id, a, old_words) VALUES (1, 'kept', '{x,y}')"],
        changed: &[
            ("SELECT a FROM gjs", &["kept"]),
            ("SELECT words[1] FROM gjs", &["a"]),
        ],
        accepted: &["INSERT INTO gjs (id, tags, numbers) VALUES (2, '{Red,Blue}', '{1,2}')"],
        refused: &["INSERT INTO gjs (id, tags) VALUES (2, '{Green}')"],
        undone: &[("SELECT a FROM gjs", &["kept"])],
        ..Case::EMPTY
    },
];

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn values_of_an_enum() {
    play("enum_values", VALUES).await;
}

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn enums_and_their_columns() {
    play("enum_types", TYPES).await;
}
