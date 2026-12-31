//! Foreign keys, and the columns that carry them.
use runique::tokio;

use super::{
    answers::Typed,
    case::{Case, play},
};

const KEYS: &[Case] = &[
    Case {
        name: "cascade_added",
        before: &[
            table!(
                "pa",
                r#"Pa, table: "pas", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "ha",
                r#"Ha, table: "has_", pk: id => i32, { pa_id: int [nullable] }"#
            ),
        ],
        after: &[
            table!(
                "pa",
                r#"Pa, table: "pas", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "ha",
                r#"Ha, table: "has_", pk: id => i32, { pa_id: int [nullable] }, relations: { belongs_to: pa via pa_id [cascade] }"#
            ),
        ],
        destroys: &["has_"],
        rows: &[
            "INSERT INTO pas (id, name) VALUES (1, 'a')",
            "INSERT INTO has_ (id, pa_id) VALUES (1, 1)",
        ],
        changed: &[("SELECT pa_id FROM has_", &["1"])],
        accepted: &["DELETE FROM pas WHERE id = 1"],
        refused: &["INSERT INTO has_ (id, pa_id) VALUES (2, 99)"],
        undone: &[("SELECT pa_id FROM has_", &["1"])],
        ..Case::EMPTY
    },
    // Only a cascade can delete rows: this one is not asked about.
    Case {
        name: "restrict_added",
        before: &[
            table!(
                "pb",
                r#"Pb, table: "pbs", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "hb",
                r#"Hb, table: "hbs", pk: id => i32, { pb_id: int [nullable] }"#
            ),
        ],
        after: &[
            table!(
                "pb",
                r#"Pb, table: "pbs", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "hb",
                r#"Hb, table: "hbs", pk: id => i32, { pb_id: int [nullable] }, relations: { belongs_to: pb via pb_id [restrict, cascade] as "hbs_to_pbs" }"#
            ),
        ],
        rows: &[
            "INSERT INTO pbs (id, name) VALUES (1, 'a')",
            "INSERT INTO hbs (id, pb_id) VALUES (1, 1)",
        ],
        refused: &["DELETE FROM pbs WHERE id = 1"],
        undone: &[("SELECT pb_id FROM hbs", &["1"])],
        ..Case::EMPTY
    },
    Case {
        name: "dropped",
        before: &[
            table!(
                "pc",
                r#"Pc, table: "pcs", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "hc",
                r#"Hc, table: "hcs", pk: id => i32, { pc_id: int [nullable] }, relations: { belongs_to: pc via pc_id [cascade] }"#
            ),
        ],
        after: &[
            table!(
                "pc",
                r#"Pc, table: "pcs", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "hc",
                r#"Hc, table: "hcs", pk: id => i32, { pc_id: int [nullable] }"#
            ),
        ],
        destroys: &["hcs"],
        rows: &[
            "INSERT INTO pcs (id, name) VALUES (1, 'a')",
            "INSERT INTO hcs (id, pc_id) VALUES (1, 1)",
        ],
        changed: &[("SELECT pc_id FROM hcs", &["1"])],
        accepted: &["INSERT INTO hcs (id, pc_id) VALUES (2, 99)"],
        undone: &[("SELECT pc_id FROM hcs", &["1"])],
        refused_again: &["INSERT INTO hcs (id, pc_id) VALUES (2, 99)"],
        ..Case::EMPTY
    },
    // A key with another action is dropped, then made again.
    Case {
        name: "action_changed",
        before: &[
            table!(
                "pd",
                r#"Pd, table: "pds", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "hd",
                r#"Hd, table: "hds", pk: id => i32, { a_id: int [nullable], b_id: int [nullable] }, relations: { belongs_to: pd via a_id [restrict], belongs_to: pd via b_id [cascade] }"#
            ),
        ],
        after: &[
            table!(
                "pd",
                r#"Pd, table: "pds", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "hd",
                r#"Hd, table: "hds", pk: id => i32, { a_id: int [nullable], b_id: int [nullable] }, relations: { belongs_to: pd via a_id [cascade], belongs_to: pd via b_id [set_null, cascade] }"#
            ),
        ],
        destroys: &["hds"],
        rows: &[
            "INSERT INTO pds (id, name) VALUES (1, 'a')",
            "INSERT INTO hds (id, a_id) VALUES (1, 1)",
        ],
        accepted: &["DELETE FROM pds WHERE id = 1"],
        undone: &[("SELECT a_id FROM hds", &["1"])],
        refused_again: &["DELETE FROM pds WHERE id = 1"],
        ..Case::EMPTY
    },
    Case {
        name: "target_changed",
        before: &[
            table!(
                "pe",
                r#"Pe, table: "pes", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "qe",
                r#"Qe, table: "qes", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "he",
                r#"He, table: "hes", pk: id => i32, { to_id: int [nullable] }, relations: { belongs_to: pe via to_id [set_null] }"#
            ),
        ],
        after: &[
            table!(
                "pe",
                r#"Pe, table: "pes", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "qe",
                r#"Qe, table: "qes", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "he",
                r#"He, table: "hes", pk: id => i32, { to_id: int [nullable] }, relations: { belongs_to: qe via to_id [set_null] }"#
            ),
        ],
        destroys: &["hes"],
        rows: &[
            "INSERT INTO pes (id) VALUES (1), (2)",
            "INSERT INTO qes (id) VALUES (1), (3)",
            "INSERT INTO hes (id, to_id) VALUES (1, 1)",
        ],
        accepted: &["INSERT INTO hes (id, to_id) VALUES (2, 3)"],
        refused: &["INSERT INTO hes (id, to_id) VALUES (2, 2)"],
        refused_again: &["INSERT INTO hes (id, to_id) VALUES (2, 3)"],
        ..Case::EMPTY
    },
    Case {
        name: "to_the_table_itself_added",
        before: &[table!(
            "hf",
            r#"Hf, table: "hfs", pk: id => i32, { parent_id: int [nullable] }"#
        )],
        after: &[table!(
            "hf",
            r#"Hf, table: "hfs", pk: id => i32, { parent_id: int [nullable] }, relations: { belongs_to: hf via parent_id [set_null] }"#
        )],
        rows: &["INSERT INTO hfs (id, parent_id) VALUES (1, NULL)"],
        refused: &["INSERT INTO hfs (id, parent_id) VALUES (2, 99)"],
        undone: &[("SELECT count(*) FROM hfs", &["1"])],
        ..Case::EMPTY
    },
    Case {
        name: "to_a_table_of_the_framework",
        before: &[table!(
            "hg",
            r#"Hg, table: "hgs", pk: id => i32, { a: text [nullable] }"#
        )],
        after: &[table!(
            "hg",
            r#"Hg, table: "hgs", pk: id => i32, { a: text [nullable], user_id: Pk [nullable] }, relations: { belongs_to: eihwaz_users via user_id [set_null] }"#
        )],
        rows: &["INSERT INTO hgs (id, a) VALUES (1, 'kept')"],
        changed: &[("SELECT a FROM hgs", &["kept"])],
        refused: &["INSERT INTO hgs (id, user_id) VALUES (2, 99)"],
        undone: &[("SELECT a FROM hgs", &["kept"])],
        ..Case::EMPTY
    },
    Case {
        name: "of_several_columns",
        before: &[
            table!(
                "pi",
                r#"Pi, table: "pis", pk: id => i32, { country: text [required, max_length: 10], num: int [required] }, meta: { unique_together: [(country, num)] }"#
            ),
            table!(
                "hi",
                r#"Hi, table: "his", pk: id => i32, { country: text [required, max_length: 10], num: int [required] }"#
            ),
        ],
        after: &[
            table!(
                "pi",
                r#"Pi, table: "pis", pk: id => i32, { country: text [required, max_length: 10], num: int [required] }, meta: { unique_together: [(country, num)] }"#
            ),
            table!(
                "hi",
                r#"Hi, table: "his", pk: id => i32, { country: text [required, max_length: 10], num: int [required] }, relations: { belongs_to: pi via (country, num) to (country, num) [cascade] }"#
            ),
        ],
        destroys: &["his"],
        rows: &[
            "INSERT INTO pis (id, country, num) VALUES (1, 'fr', 1)",
            "INSERT INTO his (id, country, num) VALUES (1, 'fr', 1)",
        ],
        refused: &["INSERT INTO his (id, country, num) VALUES (2, 'fr', 2)"],
        undone: &[("SELECT country FROM his", &["fr"])],
        ..Case::EMPTY
    },
];

const COLUMNS: &[Case] = &[
    Case {
        name: "added_with_its_key",
        before: &[
            table!(
                "ra",
                r#"Ra, table: "ras", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "sa",
                r#"Sa, table: "sas", pk: id => i32, { a: text [nullable] }"#
            ),
        ],
        after: &[
            table!(
                "ra",
                r#"Ra, table: "ras", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "sa",
                r#"Sa, table: "sas", pk: id => i32, { a: text [nullable], ra_id: int [nullable] }, relations: { belongs_to: ra via ra_id [cascade] }"#
            ),
        ],
        destroys: &["sas"],
        rows: &["INSERT INTO sas (id, a) VALUES (1, 'kept')"],
        changed: &[("SELECT a FROM sas", &["kept"])],
        refused: &["INSERT INTO sas (id, ra_id) VALUES (2, 99)"],
        undone: &[("SELECT a FROM sas", &["kept"])],
        ..Case::EMPTY
    },
    Case {
        name: "dropped_with_its_key",
        before: &[
            table!(
                "rb",
                r#"Rb, table: "rbs", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "sb",
                r#"Sb, table: "sbs", pk: id => i32, { a: text [nullable], rb_id: int [nullable] }, relations: { belongs_to: rb via rb_id [cascade] }"#
            ),
        ],
        after: &[
            table!(
                "rb",
                r#"Rb, table: "rbs", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "sb",
                r#"Sb, table: "sbs", pk: id => i32, { a: text [nullable] }"#
            ),
        ],
        destroys: &["sbs"],
        rows: &[
            "INSERT INTO rbs (id) VALUES (1)",
            "INSERT INTO sbs (id, a, rb_id) VALUES (1, 'kept', 1)",
        ],
        changed: &[("SELECT a FROM sbs", &["kept"])],
        undone: &[
            ("SELECT a FROM sbs", &["kept"]),
            ("SELECT rb_id FROM sbs", &["-"]),
        ],
        refused_again: &["INSERT INTO sbs (id, rb_id) VALUES (2, 99)"],
        ..Case::EMPTY
    },
    Case {
        name: "renamed_with_its_key",
        before: &[
            table!(
                "rc",
                r#"Rc, table: "rcs", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "sc",
                r#"Sc, table: "scs", pk: id => i32, { rc_id: int [nullable] }, relations: { belongs_to: rc via rc_id [cascade] }"#
            ),
        ],
        after: &[
            table!(
                "rc",
                r#"Rc, table: "rcs", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "sc",
                r#"Sc, table: "scs", pk: id => i32, { other_id: int [nullable, changed_from: "rc_id"] }, relations: { belongs_to: rc via other_id [cascade] }"#
            ),
        ],
        rows: &[
            "INSERT INTO rcs (id) VALUES (1)",
            "INSERT INTO scs (id, rc_id) VALUES (1, 1)",
        ],
        changed: &[("SELECT other_id FROM scs", &["1"])],
        refused: &["INSERT INTO scs (id, other_id) VALUES (2, 99)"],
        undone: &[("SELECT rc_id FROM scs", &["1"])],
        refused_again: &["INSERT INTO scs (id, rc_id) VALUES (2, 99)"],
        ..Case::EMPTY
    },
    Case {
        name: "names_swapped",
        before: &[
            table!(
                "rd",
                r#"Rd, table: "rds", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "sd",
                r#"Sd, table: "sds", pk: id => i32, { a_id: int [nullable], b_id: int [nullable] }, relations: { belongs_to: rd via a_id [cascade], belongs_to: rd via b_id [set_null] }"#
            ),
        ],
        after: &[
            table!(
                "rd",
                r#"Rd, table: "rds", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "sd",
                r#"Sd, table: "sds", pk: id => i32, { a_id: int [changed_from: "b_id", nullable], b_id: int [changed_from: "a_id", nullable] }, relations: { belongs_to: rd via a_id [set_null], belongs_to: rd via b_id [cascade] }"#
            ),
        ],
        rows: &[
            "INSERT INTO rds (id) VALUES (1), (2)",
            "INSERT INTO sds (id, a_id, b_id) VALUES (1, 1, 2)",
        ],
        changed: &[
            ("SELECT a_id FROM sds", &["2"]),
            ("SELECT b_id FROM sds", &["1"]),
        ],
        undone: &[
            ("SELECT a_id FROM sds", &["1"]),
            ("SELECT b_id FROM sds", &["2"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "made_unique",
        before: &[
            table!(
                "re",
                r#"Re, table: "res", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "se",
                r#"Se, table: "ses", pk: id => i32, { re_id: int [nullable] }, relations: { belongs_to: re via re_id [cascade] }"#
            ),
        ],
        after: &[
            table!(
                "re",
                r#"Re, table: "res", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "se",
                r#"Se, table: "ses", pk: id => i32, { re_id: int [unique, nullable] }, relations: { belongs_to: re via re_id [cascade] }"#
            ),
        ],
        rows: &[
            "INSERT INTO res (id) VALUES (1)",
            "INSERT INTO ses (id, re_id) VALUES (1, 1)",
        ],
        changed: &[("SELECT re_id FROM ses", &["1"])],
        refused: &["INSERT INTO ses (id, re_id) VALUES (2, 1)"],
        undone: &[("SELECT re_id FROM ses", &["1"])],
        ..Case::EMPTY
    },
    Case {
        name: "made_required",
        before: &[
            table!(
                "rf",
                r#"Rf, table: "rfs", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "sf",
                r#"Sf, table: "sfs", pk: id => i32, { rf_id: int [nullable] }, relations: { belongs_to: rf via rf_id [cascade] }"#
            ),
        ],
        after: &[
            table!(
                "rf",
                r#"Rf, table: "rfs", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "sf",
                r#"Sf, table: "sfs", pk: id => i32, { rf_id: int [required] }, relations: { belongs_to: rf via rf_id [cascade] }"#
            ),
        ],
        filled: &[Typed::Column("sfs", "rf_id", "2")],
        rows: &[
            "INSERT INTO rfs (id) VALUES (1), (2)",
            "INSERT INTO sfs (id, rf_id) VALUES (1, 1), (2, NULL)",
        ],
        changed: &[("SELECT rf_id FROM sfs ORDER BY id", &["1", "2"])],
        refused: &["INSERT INTO sfs (id) VALUES (3)"],
        undone: &[("SELECT rf_id FROM sfs ORDER BY id", &["1", "2"])],
        ..Case::EMPTY
    },
    Case {
        name: "converted_as_it_takes_its_key",
        before: &[
            table!(
                "rg",
                r#"Rg, table: "rgs", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "sg",
                r#"Sg, table: "sgs", pk: id => i32, { rg_id: bigint [nullable] }"#
            ),
        ],
        after: &[
            table!(
                "rg",
                r#"Rg, table: "rgs", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "sg",
                r#"Sg, table: "sgs", pk: id => i32, { rg_id: int [nullable] }, relations: { belongs_to: rg via rg_id [set_null] }"#
            ),
        ],
        destroys: &["sgs"],
        rows: &[
            "INSERT INTO rgs (id) VALUES (1)",
            "INSERT INTO sgs (id, rg_id) VALUES (1, 1)",
        ],
        changed: &[("SELECT rg_id FROM sgs", &["1"])],
        refused: &["INSERT INTO sgs (id, rg_id) VALUES (2, 99)"],
        undone: &[("SELECT rg_id FROM sgs", &["1"])],
        ..Case::EMPTY
    },
];

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn every_change_of_a_key() {
    play("keys", KEYS).await;
}

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn columns_that_carry_a_key() {
    play("key_columns", COLUMNS).await;
}
