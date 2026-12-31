//! Columns added, dropped, renamed, made required, nullable or unique.
use runique::tokio;

use super::{
    answers::Typed,
    case::{Case, play},
};

const ADDED_AND_DROPPED: &[Case] = &[
    Case {
        name: "nullable_added",
        before: &[table!(
            "aa",
            r#"Aa, table: "aas", pk: id => i32, { title: text [nullable] }"#
        )],
        after: &[table!(
            "aa",
            r#"Aa, table: "aas", pk: id => i32, { title: text [nullable], n: int [nullable] }"#
        )],
        rows: &["INSERT INTO aas (id, title) VALUES (1, 'kept')"],
        changed: &[
            ("SELECT title FROM aas", &["kept"]),
            ("SELECT n FROM aas", &["-"]),
        ],
        undone: &[("SELECT title FROM aas", &["kept"])],
        ..Case::EMPTY
    },
    Case {
        name: "added_with_a_default",
        before: &[table!(
            "ab",
            r#"Ab, table: "abz", pk: id => i32, { title: text [nullable] }"#
        )],
        after: &[table!(
            "ab",
            r#"Ab, table: "abz", pk: id => i32, { title: text [nullable], n: int [default: 5], written: datetime [auto_now] }"#
        )],
        rows: &["INSERT INTO abz (id, title) VALUES (1, 'kept')"],
        changed: &[
            ("SELECT n FROM abz", &["5"]),
            ("SELECT count(*) FROM abz WHERE written IS NULL", &["0"]),
        ],
        refused: &["INSERT INTO abz (id, n) VALUES (2, NULL)"],
        undone: &[("SELECT title FROM abz", &["kept"])],
        ..Case::EMPTY
    },
    Case {
        name: "unique_added",
        before: &[table!(
            "ac",
            r#"Ac, table: "acs", pk: id => i32, { title: text [nullable] }"#
        )],
        after: &[table!(
            "ac",
            r#"Ac, table: "acs", pk: id => i32, { title: text [nullable], slug: text [unique, nullable] }"#
        )],
        rows: &["INSERT INTO acs (id, title) VALUES (1, 'a'), (2, 'b')"],
        changed: &[("SELECT title FROM acs ORDER BY id", &["a", "b"])],
        refused: &["INSERT INTO acs (id, slug) VALUES (3, 'x'), (4, 'x')"],
        undone: &[("SELECT title FROM acs ORDER BY id", &["a", "b"])],
        ..Case::EMPTY
    },
    // The questions, one per column, for every type that takes a value.
    Case {
        name: "required_added_of_every_type",
        before: &[table!(
            "ad",
            r#"Ad, table: "ads", pk: id => i32, { title: text [nullable] }"#
        )],
        after: &[table!(
            "ad",
            r#"Ad, table: "ads", pk: id => i32, enums: { Tone: [Low, High] }, { title: text [nullable], n: int [required], b: bigint [required], s: i16 [required], f: float [required], t: text [required], body: textarea [required], o: bool [required], dc: decimal [max_digits: 8, decimal_places: 2, required], d: date [required], tm: time [required], dt: datetime [required], tz: timestamp_tz [required], u: uuid [required], j: json [required], g: choice [enum(Tone), required] }"#
        )],
        rows: &["INSERT INTO ads (id, title) VALUES (1, 'kept'), (2, 'too')"],
        filled: &[
            Typed::Column("ads", "n", "5"),
            Typed::Column("ads", "b", "-7"),
            Typed::Column("ads", "s", "3"),
            Typed::Column("ads", "f", "1.5"),
            Typed::Column("ads", "t", "l'été \"x\""),
            Typed::Column("ads", "body", "long"),
            Typed::Column("ads", "o", "true"),
            Typed::Column("ads", "dc", "12.5"),
            Typed::Column("ads", "d", "2026-01-31"),
            Typed::Column("ads", "tm", "14:30:00"),
            Typed::Column("ads", "dt", "2026-01-31 14:30:00"),
            Typed::Column("ads", "tz", "2026-01-31T14:30:00+00:00"),
            Typed::Column("ads", "u", "67e55044-10b1-426f-9247-bb680e5fe0c8"),
            Typed::Column("ads", "j", "{\"a\": 1}"),
            Typed::Column("ads", "g", "High"),
        ],
        changed: &[
            ("SELECT n FROM ads", &["5", "5"]),
            ("SELECT b FROM ads", &["-7", "-7"]),
            ("SELECT concat(s, '') FROM ads", &["3", "3"]),
            ("SELECT count(*) FROM ads WHERE f = 1.5", &["2"]),
            ("SELECT t FROM ads", &["l'été \"x\"", "l'été \"x\""]),
            ("SELECT body FROM ads", &["long", "long"]),
            (
                "SELECT CASE WHEN o THEN 'yes' ELSE 'no' END FROM ads",
                &["yes", "yes"],
            ),
            ("SELECT count(*) FROM ads WHERE dc = 12.5", &["2"]),
            (
                "SELECT concat(d, '') FROM ads",
                &["2026-01-31", "2026-01-31"],
            ),
            (
                "SELECT count(*) FROM ads WHERE tm IS NULL OR dt IS NULL OR tz IS NULL OR u IS NULL OR j IS NULL",
                &["0"],
            ),
            ("SELECT concat(g, '') FROM ads", &["High", "High"]),
        ],
        undone: &[("SELECT title FROM ads ORDER BY id", &["kept", "too"])],
        ..Case::EMPTY
    },
    Case {
        name: "nullable_dropped",
        before: &[table!(
            "ae",
            r#"Ae, table: "aes", pk: id => i32, { title: text [nullable], n: int [nullable] }"#
        )],
        after: &[table!(
            "ae",
            r#"Ae, table: "aes", pk: id => i32, { title: text [nullable] }"#
        )],
        destroys: &["aes"],
        rows: &["INSERT INTO aes (id, title, n) VALUES (1, 'kept', 7)"],
        changed: &[("SELECT title FROM aes", &["kept"])],
        refused: &["SELECT n FROM aes"],
        undone: &[
            ("SELECT title FROM aes", &["kept"]),
            ("SELECT n FROM aes", &["-"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "dropped_with_its_indexes",
        before: &[table!(
            "af",
            r#"Af, table: "afs", pk: id => i32, { title: text [nullable], slug: text [unique, nullable], tome: int [nullable] }, meta: { indexes: [(tome), (title, tome)] }"#
        )],
        after: &[table!(
            "af",
            r#"Af, table: "afs", pk: id => i32, { title: text [nullable] }"#
        )],
        destroys: &["afs"],
        rows: &["INSERT INTO afs (id, title, slug) VALUES (1, 'a', 'x'), (2, 'b', 'y')"],
        changed: &[("SELECT title FROM afs ORDER BY id", &["a", "b"])],
        undone: &[("SELECT title FROM afs ORDER BY id", &["a", "b"])],
        refused_again: &["INSERT INTO afs (id, slug) VALUES (3, 'z'), (4, 'z')"],
        ..Case::EMPTY
    },
    // Nothing gives the rows their values back: `down` asks for one.
    Case {
        name: "required_dropped",
        before: &[table!(
            "ag",
            r#"Ag, table: "ags", pk: id => i32, enums: { Hue: [Warm, Cold] }, { title: text [nullable], n: int [required], hue: choice [enum(Hue), required] }"#
        )],
        after: &[table!(
            "ag",
            r#"Ag, table: "ags", pk: id => i32, { title: text [nullable] }"#
        )],
        destroys: &["ags"],
        rows: &["INSERT INTO ags (id, n, hue) VALUES (1, 7, 'Warm'), (2, 8, 'Cold')"],
        changed: &[("SELECT count(*) FROM ags", &["2"])],
        typed: &[
            Typed::Column("ags", "n", "4"),
            Typed::Column("ags", "hue", "Cold"),
        ],
        undone: &[
            ("SELECT n FROM ags", &["4", "4"]),
            ("SELECT concat(hue, '') FROM ags", &["Cold", "Cold"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "required_with_a_default_dropped",
        before: &[table!(
            "ah",
            r#"Ah, table: "ahs", pk: id => i32, { title: text [nullable], n: int [default: 3, required] }"#
        )],
        after: &[table!(
            "ah",
            r#"Ah, table: "ahs", pk: id => i32, { title: text [nullable] }"#
        )],
        destroys: &["ahs"],
        rows: &["INSERT INTO ahs (id, n) VALUES (1, 7)"],
        changed: &[("SELECT count(*) FROM ahs", &["1"])],
        undone: &[("SELECT n FROM ahs", &["3"])],
        ..Case::EMPTY
    },
    Case {
        name: "added_and_dropped_together",
        before: &[table!(
            "ai",
            r#"Ai, table: "ais", pk: id => i32, { gone: text [nullable], n: int [nullable] }"#
        )],
        after: &[table!(
            "ai",
            r#"Ai, table: "ais", pk: id => i32, { came: text [nullable], n: int [nullable] }"#
        )],
        destroys: &["ais"],
        rows: &["INSERT INTO ais (id, gone, n) VALUES (1, 'lost', 2)"],
        changed: &[
            ("SELECT came FROM ais", &["-"]),
            ("SELECT n FROM ais", &["2"]),
        ],
        undone: &[
            ("SELECT gone FROM ais", &["-"]),
            ("SELECT n FROM ais", &["2"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "in_a_table_with_a_key_of_several_fields",
        before: &[table!(
            "aj",
            r#"Aj, table: "ajs", pk: (a, b), { a: int [required], b: int [required], v: text [nullable] }"#
        )],
        after: &[table!(
            "aj",
            r#"Aj, table: "ajs", pk: (a, b), { a: int [required], b: int [required], w: text [nullable, changed_from: "v"], x: int [default: 1] }"#
        )],
        rows: &["INSERT INTO ajs (a, b, v) VALUES (1, 2, 'kept')"],
        changed: &[
            ("SELECT w FROM ajs", &["kept"]),
            ("SELECT x FROM ajs", &["1"]),
        ],
        refused: &["INSERT INTO ajs (a, b) VALUES (1, 2)"],
        undone: &[("SELECT v FROM ajs", &["kept"])],
        ..Case::EMPTY
    },
    // The database writes another name than the field.
    Case {
        name: "with_a_name_of_its_own",
        before: &[table!(
            "ak",
            r#"Ak, table: "aks", columns: camelCase, pk: id => i32, { title: text [nullable], old_note: text [nullable] }"#
        )],
        after: &[table!(
            "ak",
            r#"Ak, table: "aks", columns: camelCase, pk: id => i32, { title: text [nullable], first_name: text [nullable], kind: text [nullable, column: "accessKind"] }"#
        )],
        destroys: &["aks"],
        rows: &["INSERT INTO aks (id, title) VALUES (1, 'kept')"],
        changed: &[("SELECT title FROM aks", &["kept"])],
        undone: &[("SELECT title FROM aks", &["kept"])],
        ..Case::EMPTY
    },
];

const RENAMED: &[Case] = &[
    Case {
        name: "renamed",
        before: &[table!(
            "ba",
            r#"Ba, table: "bas", pk: id => i32, { title: text [required] }"#
        )],
        after: &[table!(
            "ba",
            r#"Ba, table: "bas", pk: id => i32, { name: text [required, changed_from: "title"] }"#
        )],
        rows: &["INSERT INTO bas (id, title) VALUES (1, 'kept')"],
        changed: &[("SELECT name FROM bas", &["kept"])],
        undone: &[("SELECT title FROM bas", &["kept"])],
        ..Case::EMPTY
    },
    Case {
        name: "renamed_in_its_indexes",
        before: &[table!(
            "bb",
            r#"Bb, table: "bbs", pk: id => i32, { title: text [nullable], tome: int [nullable], code: text [unique, nullable] }, meta: { unique_together: [(title, tome)], indexes: [(title), (tome, title) as "bbs_by_tome"] }"#
        )],
        after: &[table!(
            "bb",
            r#"Bb, table: "bbs", pk: id => i32, { name: text [changed_from: "title", nullable], tome: int [nullable], ref_code: text [unique, nullable, changed_from: "code"] }, meta: { unique_together: [(name, tome)], indexes: [(name), (tome, name) as "bbs_by_tome"] }"#
        )],
        rows: &["INSERT INTO bbs (id, title, tome, code) VALUES (1, 'kept', 1, 'c')"],
        changed: &[
            ("SELECT name FROM bbs", &["kept"]),
            ("SELECT ref_code FROM bbs", &["c"]),
        ],
        refused: &[
            "INSERT INTO bbs (id, name, tome) VALUES (2, 'kept', 1)",
            "INSERT INTO bbs (id, ref_code) VALUES (2, 'c')",
        ],
        undone: &[("SELECT title FROM bbs", &["kept"])],
        refused_again: &["INSERT INTO bbs (id, title, tome) VALUES (2, 'kept', 1)"],
        ..Case::EMPTY
    },
    Case {
        name: "renamed_and_redefined",
        before: &[table!(
            "bc",
            r#"Bc, table: "bcs", pk: id => i32, { title: text [unique, nullable], pages: int [default: 1] }"#
        )],
        after: &[table!(
            "bc",
            r#"Bc, table: "bcs", pk: id => i32, { name: text [required, changed_from: "title"], sheets: bigint [default: 2, changed_from: "pages"] }"#
        )],
        destroys: &["bcs"],
        filled: &[Typed::Column("bcs", "name", "none")],
        rows: &[
            "INSERT INTO bcs (id, title) VALUES (1, 'kept')",
            "INSERT INTO bcs (id, pages) VALUES (2, 9)",
        ],
        changed: &[
            ("SELECT name FROM bcs ORDER BY id", &["kept", "none"]),
            ("SELECT sheets FROM bcs ORDER BY id", &["1", "9"]),
        ],
        undone: &[
            ("SELECT title FROM bcs ORDER BY id", &["kept", "none"]),
            ("SELECT pages FROM bcs ORDER BY id", &["1", "9"]),
        ],
        ..Case::EMPTY
    },
    // `down` fills the rows under the name the column has before going back.
    Case {
        name: "renamed_and_made_nullable",
        before: &[table!(
            "bd",
            r#"Bd, table: "bds", pk: id => i32, { title: text [required] }"#
        )],
        after: &[table!(
            "bd",
            r#"Bd, table: "bds", pk: id => i32, { name: text [nullable, changed_from: "title"] }"#
        )],
        rows: &["INSERT INTO bds (id, title) VALUES (1, 'kept')"],
        changed: &[("SELECT name FROM bds", &["kept"])],
        used: &["INSERT INTO bds (id) VALUES (2)"],
        typed: &[Typed::Column("bds", "name", "none")],
        undone: &[("SELECT title FROM bds ORDER BY id", &["kept", "none"])],
        ..Case::EMPTY
    },
    // The former name is not given: a column goes, another one comes.
    Case {
        name: "renamed_without_saying_so",
        before: &[table!(
            "be",
            r#"Be, table: "bes", pk: id => i32, { title: text [nullable] }"#
        )],
        after: &[table!(
            "be",
            r#"Be, table: "bes", pk: id => i32, { name: text [nullable] }"#
        )],
        destroys: &["bes"],
        rows: &["INSERT INTO bes (id, title) VALUES (1, 'lost')"],
        changed: &[("SELECT name FROM bes", &["-"])],
        undone: &[("SELECT title FROM bes", &["-"])],
        ..Case::EMPTY
    },
    Case {
        name: "names_swapped",
        before: &[table!(
            "bf",
            r#"Bf, table: "bfs", pk: id => i32, { title: text [unique, nullable], tagline: text [nullable] }, meta: { indexes: [(tagline)] }"#
        )],
        after: &[table!(
            "bf",
            r#"Bf, table: "bfs", pk: id => i32, { title: text [unique, nullable, changed_from: "tagline"], tagline: text [nullable, changed_from: "title"] }, meta: { indexes: [(tagline)] }"#
        )],
        rows: &["INSERT INTO bfs (id, title, tagline) VALUES (1, 'one', 'two')"],
        changed: &[
            ("SELECT title FROM bfs", &["two"]),
            ("SELECT tagline FROM bfs", &["one"]),
        ],
        refused: &["INSERT INTO bfs (id, title) VALUES (2, 'two')"],
        undone: &[
            ("SELECT title FROM bfs", &["one"]),
            ("SELECT tagline FROM bfs", &["two"]),
        ],
        refused_again: &["INSERT INTO bfs (id, title) VALUES (2, 'one')"],
        ..Case::EMPTY
    },
    Case {
        name: "names_shifted",
        before: &[table!(
            "bg",
            r#"Bg, table: "bgs", pk: id => i32, { title: text [nullable], tagline: int [nullable] }"#
        )],
        after: &[table!(
            "bg",
            r#"Bg, table: "bgs", pk: id => i32, { tagline: text [changed_from: "title", nullable], summary: int [changed_from: "tagline", nullable] }"#
        )],
        rows: &["INSERT INTO bgs (id, title, tagline) VALUES (1, 'one', 2)"],
        changed: &[
            ("SELECT tagline FROM bgs", &["one"]),
            ("SELECT summary FROM bgs", &["2"]),
        ],
        undone: &[
            ("SELECT title FROM bgs", &["one"]),
            ("SELECT tagline FROM bgs", &["2"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "names_rotated",
        before: &[table!(
            "bh",
            r#"Bh, table: "bhs", pk: id => i32, { a: text [nullable], b: int [nullable], c: text [nullable] }, meta: { unique_together: [(a, b)], indexes: [(c)] }"#
        )],
        after: &[table!(
            "bh",
            r#"Bh, table: "bhs", pk: id => i32, { a: text [changed_from: "c", nullable], b: text [changed_from: "a", nullable], c: int [changed_from: "b", nullable] }, meta: { unique_together: [(b, c)], indexes: [(c)] }"#
        )],
        rows: &["INSERT INTO bhs (id, a, b, c) VALUES (1, 'one', 2, 'three')"],
        changed: &[
            ("SELECT a FROM bhs", &["three"]),
            ("SELECT b FROM bhs", &["one"]),
            ("SELECT c FROM bhs", &["2"]),
        ],
        undone: &[
            ("SELECT a FROM bhs", &["one"]),
            ("SELECT b FROM bhs", &["2"]),
            ("SELECT c FROM bhs", &["three"]),
        ],
        ..Case::EMPTY
    },
];

const CONSTRAINED: &[Case] = &[
    Case {
        name: "made_required_with_a_value",
        before: &[table!(
            "ca",
            r#"Ca, table: "cas", pk: id => i32, { n: int [nullable] }"#
        )],
        after: &[table!(
            "ca",
            r#"Ca, table: "cas", pk: id => i32, { n: int [required] }"#
        )],
        filled: &[Typed::Column("cas", "n", "9")],
        rows: &[
            "INSERT INTO cas (id, n) VALUES (1, 7)",
            "INSERT INTO cas (id) VALUES (2)",
        ],
        changed: &[("SELECT n FROM cas ORDER BY id", &["7", "9"])],
        refused: &["INSERT INTO cas (id) VALUES (3)"],
        undone: &[("SELECT n FROM cas ORDER BY id", &["7", "9"])],
        ..Case::EMPTY
    },
    Case {
        name: "made_required_with_its_default",
        before: &[table!(
            "cb",
            r#"Cb, table: "cbs", pk: id => i32, { n: int [nullable] }"#
        )],
        after: &[table!(
            "cb",
            r#"Cb, table: "cbs", pk: id => i32, { n: int [default: 4, required] }"#
        )],
        destroys: &["cbs"],
        rows: &[
            "INSERT INTO cbs (id, n) VALUES (1, 7)",
            "INSERT INTO cbs (id) VALUES (2)",
        ],
        changed: &[("SELECT n FROM cbs ORDER BY id", &["7", "4"])],
        refused: &["INSERT INTO cbs (id, n) VALUES (3, NULL)"],
        undone: &[("SELECT n FROM cbs ORDER BY id", &["7", "4"])],
        ..Case::EMPTY
    },
    Case {
        name: "made_nullable",
        before: &[table!(
            "cc",
            r#"Cc, table: "ccs", pk: id => i32, { title: text [required], n: int [required] }"#
        )],
        after: &[table!(
            "cc",
            r#"Cc, table: "ccs", pk: id => i32, { title: text [nullable], n: int [nullable] }"#
        )],
        rows: &["INSERT INTO ccs (id, title, n) VALUES (1, 'kept', 7)"],
        changed: &[("SELECT title FROM ccs", &["kept"])],
        used: &["INSERT INTO ccs (id) VALUES (2)"],
        typed: &[
            Typed::Column("ccs", "title", "none"),
            Typed::Column("ccs", "n", "5"),
        ],
        undone: &[
            ("SELECT title FROM ccs ORDER BY id", &["kept", "none"]),
            ("SELECT n FROM ccs ORDER BY id", &["7", "5"]),
        ],
        refused_again: &["INSERT INTO ccs (id) VALUES (3)"],
        ..Case::EMPTY
    },
    // Its former default serves: `down` asks nothing.
    Case {
        name: "with_a_default_made_nullable",
        before: &[table!(
            "cd",
            r#"Cd, table: "cds", pk: id => i32, { n: int [default: 3, required] }"#
        )],
        after: &[table!(
            "cd",
            r#"Cd, table: "cds", pk: id => i32, { n: int [nullable] }"#
        )],
        rows: &["INSERT INTO cds (id, n) VALUES (1, 7)"],
        changed: &[("SELECT n FROM cds", &["7"])],
        used: &["INSERT INTO cds (id) VALUES (2)"],
        undone: &[("SELECT n FROM cds ORDER BY id", &["7", "3"])],
        ..Case::EMPTY
    },
    Case {
        name: "made_unique",
        before: &[table!(
            "ce",
            r#"Ce, table: "ces", pk: id => i32, { slug: text [nullable] }"#
        )],
        after: &[table!(
            "ce",
            r#"Ce, table: "ces", pk: id => i32, { slug: text [unique, nullable] }"#
        )],
        rows: &["INSERT INTO ces (id, slug) VALUES (1, 'a'), (2, NULL), (3, NULL)"],
        changed: &[("SELECT slug FROM ces ORDER BY id", &["a", "-", "-"])],
        refused: &["INSERT INTO ces (id, slug) VALUES (4, 'a')"],
        undone: &[("SELECT slug FROM ces ORDER BY id", &["a", "-", "-"])],
        ..Case::EMPTY
    },
    Case {
        name: "no_longer_unique",
        before: &[table!(
            "cf",
            r#"Cf, table: "cfs", pk: id => i32, { slug: text [unique, nullable] }"#
        )],
        after: &[table!(
            "cf",
            r#"Cf, table: "cfs", pk: id => i32, { slug: text [nullable] }"#
        )],
        rows: &["INSERT INTO cfs (id, slug) VALUES (1, 'a')"],
        changed: &[("SELECT slug FROM cfs", &["a"])],
        accepted: &["INSERT INTO cfs (id, slug) VALUES (2, 'a')"],
        undone: &[("SELECT slug FROM cfs", &["a"])],
        refused_again: &["INSERT INTO cfs (id, slug) VALUES (2, 'a')"],
        ..Case::EMPTY
    },
    Case {
        name: "everything_at_once",
        before: &[table!(
            "cg",
            r#"Cg, table: "cgs", pk: id => i32, { title: text [default: "x"], n: int [default: 1], tome: int [nullable], price: decimal [max_digits: 8, decimal_places: 2, nullable], code: text [unique, nullable], gone: text [nullable] }, meta: { indexes: [(tome)] }"#
        )],
        after: &[table!(
            "cg",
            r#"Cg, table: "cgs", pk: id => i32, { title: text [nullable], n: bigint [default: 3, required], volume: text [nullable, changed_from: "tome"], price: decimal [max_digits: 10, decimal_places: 3, nullable], code: text [nullable], came: int [default: 6] }, meta: { unique_together: [(title, code)] }"#
        )],
        destroys: &["cgs"],
        rows: &[
            "INSERT INTO cgs (id, title, n, tome, price, code) VALUES (1, 'kept', 7, 12, 3.50, 'c')",
        ],
        changed: &[
            ("SELECT title FROM cgs", &["kept"]),
            ("SELECT n FROM cgs", &["7"]),
            ("SELECT volume FROM cgs", &["12"]),
            ("SELECT count(*) FROM cgs WHERE price = 3.5", &["1"]),
            ("SELECT came FROM cgs", &["6"]),
        ],
        refused: &["INSERT INTO cgs (id, title, code) VALUES (2, 'kept', 'c')"],
        undone: &[
            ("SELECT title FROM cgs", &["kept"]),
            ("SELECT n FROM cgs", &["7"]),
            ("SELECT tome FROM cgs", &["12"]),
            ("SELECT count(*) FROM cgs WHERE price = 3.5", &["1"]),
        ],
        refused_again: &["INSERT INTO cgs (id, code) VALUES (2, 'c')"],
        ..Case::EMPTY
    },
];

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn columns_added_and_dropped() {
    play("columns_added", ADDED_AND_DROPPED).await;
}

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn columns_renamed() {
    play("columns_renamed", RENAMED).await;
}

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn columns_made_required_nullable_or_unique() {
    play("columns_constrained", CONSTRAINED).await;
}
