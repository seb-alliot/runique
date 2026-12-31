//! Columns that change their type, their length or their precision.
use runique::tokio;

use super::{
    case::{Case, play},
    database::Engine,
};

const CASES: &[Case] = &[
    Case {
        name: "types_one_way",
        before: &[table!(
            "da",
            r#"Da, table: "das", pk: id => i32, { n: int [nullable], b: bigint [nullable], f: float [nullable], t: text [nullable, max_length: 40], a: textarea [nullable], d: date [nullable], dt: datetime [nullable], dc: decimal [max_digits: 8, decimal_places: 2, nullable], s: i16 [nullable] }"#
        )],
        after: &[table!(
            "da",
            r#"Da, table: "das", pk: id => i32, { n: bigint [nullable], b: text [nullable], f: decimal [max_digits: 10, decimal_places: 3, nullable], t: int [nullable], a: text [nullable, max_length: 60], d: datetime [nullable], dt: date [nullable], dc: float [nullable], s: int [nullable] }"#
        )],
        destroys: &["das"],
        rows: &[
            "INSERT INTO das (id, n, b, f, t, a, d, dt, dc, s) VALUES (1, 7, 70, 1.5, '42', 'long', '2026-01-02', '2026-01-02 03:04:05', 3.25, 3)",
        ],
        changed: &[
            ("SELECT n FROM das", &["7"]),
            ("SELECT b FROM das", &["70"]),
            ("SELECT count(*) FROM das WHERE f = 1.5", &["1"]),
            ("SELECT t FROM das", &["42"]),
            ("SELECT a FROM das", &["long"]),
            ("SELECT count(*) FROM das WHERE dc = 3.25", &["1"]),
            ("SELECT s FROM das", &["3"]),
        ],
        undone: &[
            ("SELECT n FROM das", &["7"]),
            ("SELECT b FROM das", &["70"]),
            ("SELECT count(*) FROM das WHERE f = 1.5", &["1"]),
            ("SELECT t FROM das", &["42"]),
            ("SELECT a FROM das", &["long"]),
            ("SELECT count(*) FROM das WHERE dc = 3.25", &["1"]),
            ("SELECT concat(s, '') FROM das", &["3"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "types_the_other_way",
        before: &[table!(
            "db",
            r#"Db, table: "dbs", pk: id => i32, { n: bigint [nullable], b: text [nullable], f: decimal [max_digits: 10, decimal_places: 3, nullable], t: int [nullable], a: text [nullable, max_length: 60], dc: float [nullable], s: int [nullable] }"#
        )],
        after: &[table!(
            "db",
            r#"Db, table: "dbs", pk: id => i32, { n: int [nullable], b: bigint [nullable], f: float [nullable], t: text [nullable, max_length: 40], a: textarea [nullable], dc: decimal [max_digits: 8, decimal_places: 2, nullable], s: i16 [nullable] }"#
        )],
        destroys: &["dbs"],
        rows: &[
            "INSERT INTO dbs (id, n, b, f, t, a, dc, s) VALUES (1, 7, '70', 1.5, 42, 'short', 3.25, 3)",
        ],
        changed: &[
            ("SELECT n FROM dbs", &["7"]),
            ("SELECT b FROM dbs", &["70"]),
            ("SELECT count(*) FROM dbs WHERE f = 1.5", &["1"]),
            ("SELECT t FROM dbs", &["42"]),
            ("SELECT a FROM dbs", &["short"]),
            ("SELECT count(*) FROM dbs WHERE dc = 3.25", &["1"]),
            ("SELECT concat(s, '') FROM dbs", &["3"]),
        ],
        undone: &[
            ("SELECT n FROM dbs", &["7"]),
            ("SELECT b FROM dbs", &["70"]),
            ("SELECT t FROM dbs", &["42"]),
            ("SELECT a FROM dbs", &["short"]),
        ],
        ..Case::EMPTY
    },
    // MySQL keeps a uuid in bytes: the text of one doesn't fit there.
    Case {
        name: "text_made_a_uuid",
        engines: &[Engine::Postgres, Engine::Sqlite],
        before: &[table!(
            "dc",
            r#"Dc, table: "dcs", pk: id => i32, { u: text [nullable] }"#
        )],
        after: &[table!(
            "dc",
            r#"Dc, table: "dcs", pk: id => i32, { u: uuid [nullable] }"#
        )],
        destroys: &["dcs"],
        rows: &["INSERT INTO dcs (id, u) VALUES (1, '67e55044-10b1-426f-9247-bb680e5fe0c8')"],
        changed: &[("SELECT count(*) FROM dcs WHERE u IS NOT NULL", &["1"])],
        undone: &[(
            "SELECT u FROM dcs",
            &["67e55044-10b1-426f-9247-bb680e5fe0c8"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "longer",
        before: &[table!(
            "dd",
            r#"Dd, table: "dds", pk: id => i32, { t: text [nullable, max_length: 10], p: decimal [max_digits: 6, decimal_places: 2, nullable] }"#
        )],
        after: &[table!(
            "dd",
            r#"Dd, table: "dds", pk: id => i32, { t: text [nullable, max_length: 20], p: decimal [max_digits: 9, decimal_places: 3, nullable] }"#
        )],
        rows: &["INSERT INTO dds (id, t, p) VALUES (1, 'ten chars.', 1234.5)"],
        changed: &[
            ("SELECT t FROM dds", &["ten chars."]),
            ("SELECT count(*) FROM dds WHERE p = 1234.5", &["1"]),
        ],
        accepted: &["INSERT INTO dds (id, t) VALUES (2, 'twenty characters...')"],
        undone: &[("SELECT t FROM dds", &["ten chars."])],
        ..Case::EMPTY
    },
    Case {
        name: "shorter",
        before: &[table!(
            "de",
            r#"De, table: "des", pk: id => i32, { t: text [nullable, max_length: 20], p: decimal [max_digits: 9, decimal_places: 3, nullable] }"#
        )],
        after: &[table!(
            "de",
            r#"De, table: "des", pk: id => i32, { t: text [nullable, max_length: 10], p: decimal [max_digits: 6, decimal_places: 2, nullable] }"#
        )],
        destroys: &["des"],
        rows: &["INSERT INTO des (id, t, p) VALUES (1, 'short', 12.5)"],
        changed: &[
            ("SELECT t FROM des", &["short"]),
            ("SELECT count(*) FROM des WHERE p = 12.5", &["1"]),
        ],
        undone: &[("SELECT t FROM des", &["short"])],
        ..Case::EMPTY
    },
    // SQLite keeps a length without checking it.
    Case {
        name: "shorter_and_checked",
        engines: &[Engine::Postgres, Engine::Mysql],
        before: &[table!(
            "df",
            r#"Df, table: "dfs", pk: id => i32, { t: text [nullable, max_length: 20] }"#
        )],
        after: &[table!(
            "df",
            r#"Df, table: "dfs", pk: id => i32, { t: text [nullable, max_length: 10] }"#
        )],
        destroys: &["dfs"],
        refused: &["INSERT INTO dfs (id, t) VALUES (1, 'twenty characters...')"],
        ..Case::EMPTY
    },
    Case {
        name: "length_given",
        before: &[table!(
            "dg",
            r#"Dg, table: "dgs", pk: id => i32, { t: text [nullable] }"#
        )],
        after: &[table!(
            "dg",
            r#"Dg, table: "dgs", pk: id => i32, { t: text [nullable, max_length: 30] }"#
        )],
        destroys: &["dgs"],
        rows: &["INSERT INTO dgs (id, t) VALUES (1, 'short')"],
        changed: &[("SELECT t FROM dgs", &["short"])],
        undone: &[("SELECT t FROM dgs", &["short"])],
        ..Case::EMPTY
    },
    Case {
        name: "length_removed",
        before: &[table!(
            "dh",
            r#"Dh, table: "dhs", pk: id => i32, { t: text [nullable, max_length: 30] }"#
        )],
        after: &[table!(
            "dh",
            r#"Dh, table: "dhs", pk: id => i32, { t: text [nullable] }"#
        )],
        rows: &["INSERT INTO dhs (id, t) VALUES (1, 'short')"],
        changed: &[("SELECT t FROM dhs", &["short"])],
        accepted: &["INSERT INTO dhs (id, t) VALUES (2, 'more than the thirty characters it had')"],
        undone: &[("SELECT t FROM dhs", &["short"])],
        ..Case::EMPTY
    },
    // MySQL gives 255 characters to a text without a length.
    Case {
        name: "great_length_removed",
        before: &[table!(
            "di",
            r#"Di, table: "dis", pk: id => i32, { t: text [nullable, max_length: 300] }"#
        )],
        after: &[table!(
            "di",
            r#"Di, table: "dis", pk: id => i32, { t: text [nullable] }"#
        )],
        destroys: &["dis"],
        rows: &["INSERT INTO dis (id, t) VALUES (1, 'short')"],
        changed: &[("SELECT t FROM dis", &["short"])],
        undone: &[("SELECT t FROM dis", &["short"])],
        ..Case::EMPTY
    },
];

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn every_change_of_type_or_length() {
    play("conversions", CASES).await;
}
