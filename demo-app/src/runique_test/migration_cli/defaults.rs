//! Defaults given, changed, removed.
use runique::tokio;

use super::case::{Case, play};

const CASES: &[Case] = &[
    Case {
        name: "columns_added_with_one",
        before: &[table!(
            "ea",
            r#"Ea, table: "eas", pk: id => i32, { k: text [nullable] }"#
        )],
        after: &[table!(
            "ea",
            r#"Ea, table: "eas", pk: id => i32, { k: text [nullable], n: int [default: 5], z: bigint [default: -3], f: float [default: 1.5], t: text [default: "l'été"], a: textarea [default: "long"], o: bool [default: true], q: text [default: "a\"b"], dc: decimal [max_digits: 6, decimal_places: 2, default: 2.5] }"#
        )],
        rows: &["INSERT INTO eas (id, k) VALUES (1, 'x')"],
        changed: &[
            ("SELECT n FROM eas", &["5"]),
            ("SELECT z FROM eas", &["-3"]),
            ("SELECT count(*) FROM eas WHERE f = 1.5", &["1"]),
            ("SELECT t FROM eas", &["l'été"]),
            ("SELECT a FROM eas", &["long"]),
            (
                "SELECT CASE WHEN o THEN 'yes' ELSE 'no' END FROM eas",
                &["yes"],
            ),
            ("SELECT q FROM eas", &["a\"b"]),
            ("SELECT count(*) FROM eas WHERE dc = 2.5", &["1"]),
        ],
        undone: &[("SELECT k FROM eas", &["x"])],
        ..Case::EMPTY
    },
    Case {
        name: "given",
        before: &[table!(
            "eb",
            r#"Eb, table: "ebs", pk: id => i32, { k: text [nullable], n: int [required], a: textarea [required] }"#
        )],
        after: &[table!(
            "eb",
            r#"Eb, table: "ebs", pk: id => i32, { k: text [nullable], n: int [required, default: 5], a: textarea [required, default: "long"] }"#
        )],
        rows: &["INSERT INTO ebs (id, n, a) VALUES (1, 7, 'kept')"],
        changed: &[
            ("SELECT n FROM ebs", &["7"]),
            ("SELECT a FROM ebs", &["kept"]),
        ],
        accepted: &["INSERT INTO ebs (id) VALUES (2)"],
        undone: &[
            ("SELECT n FROM ebs", &["7"]),
            ("SELECT a FROM ebs", &["kept"]),
        ],
        refused_again: &["INSERT INTO ebs (id) VALUES (2)"],
        ..Case::EMPTY
    },
    // The row written in between keeps the default it was given.
    Case {
        name: "changed",
        before: &[table!(
            "ec",
            r#"Ec, table: "ecs", pk: id => i32, { k: text [nullable], n: int [default: 5], t: text [default: "a"] }"#
        )],
        after: &[table!(
            "ec",
            r#"Ec, table: "ecs", pk: id => i32, { k: text [nullable], n: int [default: 6], t: text [default: "b"] }"#
        )],
        rows: &["INSERT INTO ecs (id, k) VALUES (1, 'x')"],
        changed: &[("SELECT n FROM ecs", &["5"]), ("SELECT t FROM ecs", &["a"])],
        used: &["INSERT INTO ecs (id, k) VALUES (2, 'y')"],
        undone: &[
            ("SELECT n FROM ecs ORDER BY id", &["5", "6"]),
            ("SELECT t FROM ecs ORDER BY id", &["a", "b"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "removed",
        before: &[table!(
            "ed",
            r#"Ed, table: "eds", pk: id => i32, { k: text [nullable], n: int [default: 5], a: textarea [default: "long"] }"#
        )],
        after: &[table!(
            "ed",
            r#"Ed, table: "eds", pk: id => i32, { k: text [nullable], n: int [required], a: textarea [required] }"#
        )],
        rows: &["INSERT INTO eds (id, k) VALUES (1, 'x')"],
        changed: &[
            ("SELECT n FROM eds", &["5"]),
            ("SELECT a FROM eds", &["long"]),
        ],
        refused: &["INSERT INTO eds (id) VALUES (2)"],
        undone: &[("SELECT n FROM eds", &["5"])],
        ..Case::EMPTY
    },
    // A default doesn't make a nullable column required.
    Case {
        name: "given_to_a_nullable_column",
        before: &[table!(
            "ee",
            r#"Ee, table: "ees", pk: id => i32, { n: int [nullable] }"#
        )],
        after: &[table!(
            "ee",
            r#"Ee, table: "ees", pk: id => i32, { n: int [nullable, default: 5] }"#
        )],
        rows: &["INSERT INTO ees (id) VALUES (1)"],
        changed: &[("SELECT n FROM ees", &["-"])],
        used: &["INSERT INTO ees (id) VALUES (2)"],
        undone: &[("SELECT n FROM ees ORDER BY id", &["-", "5"])],
        ..Case::EMPTY
    },
    Case {
        name: "date_of_the_day_given_then_removed",
        before: &[table!(
            "ef",
            r#"Ef, table: "efs", pk: id => i32, { k: text [nullable], made: datetime [auto_now], seen: datetime [nullable] }"#
        )],
        after: &[table!(
            "ef",
            r#"Ef, table: "efs", pk: id => i32, { k: text [nullable], made: datetime [nullable], seen: datetime [auto_now] }"#
        )],
        destroys: &["efs"],
        rows: &["INSERT INTO efs (id, made) VALUES (1, '2026-01-02 03:04:05')"],
        changed: &[(
            "SELECT count(*) FROM efs WHERE made IS NOT NULL AND seen IS NOT NULL",
            &["1"],
        )],
        undone: &[("SELECT count(*) FROM efs WHERE made IS NOT NULL", &["1"])],
        ..Case::EMPTY
    },
];

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn every_change_of_a_default() {
    play("defaults", CASES).await;
}
