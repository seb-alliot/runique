//! `indexes`, `unique_together` and `extensions` of a model.
use runique::tokio;

use super::{
    case::{Case, play},
    database::Engine,
};

const PARTIAL: &[Engine] = &[Engine::Postgres, Engine::Sqlite];

const CASES: &[Case] = &[
    Case {
        name: "added",
        before: &[table!(
            "ia",
            r#"Ia, table: "ias", pk: id => i32, { a: text [nullable], b: int [nullable] }"#
        )],
        after: &[table!(
            "ia",
            r#"Ia, table: "ias", pk: id => i32, { a: text [nullable], b: int [nullable] }, meta: { indexes: [(a), (a, b), (b) as "ias_by_b"] }"#
        )],
        rows: &["INSERT INTO ias (id, a) VALUES (1, 'kept')"],
        changed: &[("SELECT a FROM ias", &["kept"])],
        undone: &[("SELECT a FROM ias", &["kept"])],
        ..Case::EMPTY
    },
    Case {
        name: "dropped",
        before: &[table!(
            "ib",
            r#"Ib, table: "ibs", pk: id => i32, { a: text [nullable], b: int [nullable] }, meta: { indexes: [(a), (a, b), (b) as "ibs_by_b"] }"#
        )],
        after: &[table!(
            "ib",
            r#"Ib, table: "ibs", pk: id => i32, { a: text [nullable], b: int [nullable] }"#
        )],
        rows: &["INSERT INTO ibs (id, a) VALUES (1, 'kept')"],
        changed: &[("SELECT a FROM ibs", &["kept"])],
        undone: &[("SELECT a FROM ibs", &["kept"])],
        ..Case::EMPTY
    },
    Case {
        name: "unique_together_added",
        before: &[table!(
            "ic",
            r#"Ic, table: "ics", pk: id => i32, { a: text [nullable], b: int [nullable] }"#
        )],
        after: &[table!(
            "ic",
            r#"Ic, table: "ics", pk: id => i32, { a: text [nullable], b: int [nullable] }, meta: { unique_together: [(a, b)] }"#
        )],
        rows: &["INSERT INTO ics (id, a, b) VALUES (1, 'x', 1)"],
        accepted: &["INSERT INTO ics (id, a, b) VALUES (2, 'x', 2)"],
        refused: &["INSERT INTO ics (id, a, b) VALUES (2, 'x', 1)"],
        undone: &[("SELECT a FROM ics", &["x"])],
        ..Case::EMPTY
    },
    Case {
        name: "unique_together_dropped",
        before: &[table!(
            "id_",
            r#"Idd, table: "ids", pk: id => i32, { a: text [nullable], b: int [nullable] }, meta: { unique_together: [(a, b)] }"#
        )],
        after: &[table!(
            "id_",
            r#"Idd, table: "ids", pk: id => i32, { a: text [nullable], b: int [nullable] }"#
        )],
        rows: &["INSERT INTO ids (id, a, b) VALUES (1, 'x', 1)"],
        accepted: &["INSERT INTO ids (id, a, b) VALUES (2, 'x', 1)"],
        refused_again: &["INSERT INTO ids (id, a, b) VALUES (2, 'x', 1)"],
        ..Case::EMPTY
    },
    Case {
        name: "renamed",
        before: &[table!(
            "ie",
            r#"Ie, table: "ies", pk: id => i32, { a: text [nullable], b: int [nullable] }, meta: { indexes: [(a) as "ies_old"], unique_together: [(a, b)] }"#
        )],
        after: &[table!(
            "ie",
            r#"Ie, table: "ies", pk: id => i32, { a: text [nullable], b: int [nullable] }, meta: { indexes: [(a) as "ies_new"], unique_together: [(a, b) as "ies_key"] }"#
        )],
        rows: &["INSERT INTO ies (id, a, b) VALUES (1, 'x', 1)"],
        refused: &["INSERT INTO ies (id, a, b) VALUES (2, 'x', 1)"],
        refused_again: &["INSERT INTO ies (id, a, b) VALUES (2, 'x', 1)"],
        ..Case::EMPTY
    },
    Case {
        name: "redefined_under_its_name",
        before: &[table!(
            "ig",
            r#"Ig, table: "igs", pk: id => i32, { a: text [nullable], b: int [nullable] }, meta: { unique_together: [(a, b) as "igs_key"], indexes: [(a, b) as "igs_order"] }"#
        )],
        after: &[table!(
            "ig",
            r#"Ig, table: "igs", pk: id => i32, { a: text [nullable], b: int [nullable] }, meta: { indexes: [(b) as "igs_key", (b, a) as "igs_order"] }"#
        )],
        rows: &["INSERT INTO igs (id, a, b) VALUES (1, 'x', 1)"],
        accepted: &["INSERT INTO igs (id, a, b) VALUES (2, 'x', 1)"],
        refused_again: &["INSERT INTO igs (id, a, b) VALUES (2, 'x', 1)"],
        ..Case::EMPTY
    },
    // MySQL needs an index for a key: the one it relies on is replaced.
    Case {
        name: "that_a_key_relies_on",
        before: &[
            table!(
                "ih",
                r#"Ih, table: "ihs", pk: id => i32, { a: text [nullable] }"#
            ),
            table!(
                "ii",
                r#"Ii, table: "iis", pk: id => i32, { b: int [nullable], ih_id: int [nullable], other_id: int [nullable] }, relations: { belongs_to: ih via ih_id [cascade], belongs_to: ih via other_id [cascade] }, meta: { unique_together: [(ih_id, b)] }"#
            ),
        ],
        after: &[
            table!(
                "ih",
                r#"Ih, table: "ihs", pk: id => i32, { a: text [nullable] }"#
            ),
            table!(
                "ii",
                r#"Ii, table: "iis", pk: id => i32, { b: int [nullable], ih_id: int [nullable], other_id: int [nullable] }, relations: { belongs_to: ih via ih_id [cascade], belongs_to: ih via other_id [cascade] }, meta: { indexes: [(other_id, b)] }"#
            ),
        ],
        rows: &[
            "INSERT INTO ihs (id) VALUES (1)",
            "INSERT INTO iis (id, ih_id, b) VALUES (1, 1, 1)",
        ],
        accepted: &["INSERT INTO iis (id, ih_id, b) VALUES (2, 1, 1)"],
        refused: &["INSERT INTO iis (id, ih_id) VALUES (2, 99)"],
        refused_again: &["INSERT INTO iis (id, ih_id, b) VALUES (2, 1, 1)"],
        ..Case::EMPTY
    },
    Case {
        name: "partial_added",
        engines: PARTIAL,
        before: &[table!(
            "ij",
            r#"Ij, table: "ijs", pk: id => i32, { guild: text [nullable], word: text [required] }"#
        )],
        after: &[table!(
            "ij",
            r#"Ij, table: "ijs", pk: id => i32, { guild: text [nullable], word: text [required] }, meta: { unique_together: [(word) where (guild isnull) as "ijs_global"] }"#
        )],
        rows: &["INSERT INTO ijs (id, guild, word) VALUES (1, 'g', 'a'), (2, NULL, 'b')"],
        accepted: &["INSERT INTO ijs (id, guild, word) VALUES (3, 'h', 'b')"],
        refused: &["INSERT INTO ijs (id, word) VALUES (3, 'b')"],
        undone: &[("SELECT word FROM ijs ORDER BY id", &["a", "b"])],
        ..Case::EMPTY
    },
    Case {
        name: "partial_redefined",
        engines: PARTIAL,
        before: &[table!(
            "ik",
            r#"Ik, table: "iks", pk: id => i32, enums: { Ikind: [Roman, Essai] }, { guild: text [nullable], k: choice [enum(Ikind), required], word: text [required] }, meta: { indexes: [(word) where (guild ne "g") as "iks_kept", (word) where (k eq "Roman") as "iks_kind", (word) where (guild isnull) as "iks_gone"] }"#
        )],
        after: &[table!(
            "ik",
            r#"Ik, table: "iks", pk: id => i32, enums: { Ikind: [Novel [changed_from: "Roman"], Essai, Conte] }, { server: text [nullable, changed_from: "guild"], k: choice [enum(Ikind), required], word: text [required] }, meta: { indexes: [(word) where (server ne "h", server not_null) as "iks_kept", (word) where (k eq "Novel") as "iks_kind"] }"#
        )],
        rows: &["INSERT INTO iks (id, guild, k, word) VALUES (1, 'g', 'Roman', 'a')"],
        changed: &[("SELECT concat(k, server) FROM iks", &["Novelg"])],
        undone: &[("SELECT concat(k, guild) FROM iks", &["Romang"])],
        ..Case::EMPTY
    },
    // The extension stays after `down`: something else may use it by then.
    Case {
        name: "of_a_search",
        engines: &[Engine::Postgres],
        before: &[table!(
            "il",
            r#"Il, table: "ils", pk: id => i32, { guild: text [nullable], word: text [required] }, meta: { indexes: [(word) using contains as "ils_gone"] }"#
        )],
        after: &[table!(
            "il",
            r#"Il, table: "ils", pk: id => i32, { guild: text [nullable], word: text [required] }, meta: { extensions: ["unaccent"], indexes: [(word) using icontains where (guild not_null) as "ils_icontains", (guild, word) using full_text("simple") as "ils_text"] }"#
        )],
        rows: &["INSERT INTO ils (id, word) VALUES (1, 'été')"],
        changed: &[("SELECT unaccent(word) FROM ils", &["ete"])],
        undone: &[("SELECT word FROM ils", &["été"])],
        ..Case::EMPTY
    },
];

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn every_change_of_an_index() {
    play("indexes", CASES).await;
}
