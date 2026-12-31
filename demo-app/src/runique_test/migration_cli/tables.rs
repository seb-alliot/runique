//! Tables created, dropped, renamed.
use runique::tokio;

use super::case::{Case, play};

const CASES: &[Case] = &[
    Case {
        name: "created_with_its_index",
        after: &[table!(
            "note",
            r#"Note, table: "notes", pk: id => i32, { title: text [required], body: textarea [nullable] }, meta: { indexes: [(title)] }"#
        )],
        accepted: &["INSERT INTO notes (id, title) VALUES (1, 'a')"],
        refused: &["INSERT INTO notes (id, body) VALUES (1, 'no title')"],
        ..Case::EMPTY
    },
    Case {
        name: "created_with_other_keys",
        after: &[
            table!(
                "token",
                r#"Token, table: "tokens", pk: id => uuid, { a: text [nullable] }"#
            ),
            table!(
                "visit",
                r#"Visit, table: "visits", pk: id => i64, { a: text [nullable] }"#
            ),
            table!(
                "pair",
                r#"Pair, table: "pairs", pk: (a, b), { a: int [required], b: int [required], v: text [nullable] }"#
            ),
        ],
        accepted: &[
            "INSERT INTO visits (id) VALUES (5000000000)",
            "INSERT INTO pairs (a, b) VALUES (1, 1), (1, 2)",
        ],
        refused: &["INSERT INTO pairs (a, b) VALUES (1, 2), (1, 2)"],
        ..Case::EMPTY
    },
    Case {
        name: "dropped",
        before: &[table!(
            "old",
            r#"Old, table: "olds", pk: id => i32, { a: text [required], n: int [unique, nullable] }, meta: { indexes: [(a)] }"#
        )],
        destroys: &["olds"],
        rows: &["INSERT INTO olds (id, a) VALUES (1, 'lost')"],
        refused: &["SELECT a FROM olds"],
        undone: &[("SELECT count(*) FROM olds", &["0"])],
        ..Case::EMPTY
    },
    Case {
        name: "dropped_with_the_key_that_points_to_it",
        before: &[
            table!(
                "owner",
                r#"Owner, table: "owners", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "house",
                r#"House, table: "houses", pk: id => i32, { owner_id: int [nullable] }, relations: { belongs_to: owner via owner_id [cascade] }"#
            ),
        ],
        after: &[table!(
            "house",
            r#"House, table: "houses", pk: id => i32, { owner_id: int [nullable] }"#
        )],
        destroys: &["houses", "owners"],
        rows: &["INSERT INTO houses (id) VALUES (1)"],
        changed: &[("SELECT count(*) FROM houses", &["1"])],
        accepted: &["INSERT INTO houses (id, owner_id) VALUES (2, 99)"],
        undone: &[("SELECT count(*) FROM houses", &["1"])],
        refused_again: &["INSERT INTO houses (id, owner_id) VALUES (2, 99)"],
        ..Case::EMPTY
    },
    Case {
        name: "dropped_as_its_target_is_renamed",
        before: &[
            table!(
                "maker",
                r#"Maker, table: "makers", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "tool",
                r#"Tool, table: "tools", pk: id => i32, { maker_id: int [nullable] }, relations: { belongs_to: maker via maker_id [cascade] }"#
            ),
        ],
        after: &[table!(
            "maker",
            r#"Maker, table: "brands", changed_from: "makers", pk: id => i32, { name: text [nullable] }"#
        )],
        destroys: &["tools"],
        rows: &["INSERT INTO makers (id, name) VALUES (1, 'Facom')"],
        changed: &[("SELECT name FROM brands", &["Facom"])],
        undone: &[("SELECT name FROM makers", &["Facom"])],
        ..Case::EMPTY
    },
    Case {
        name: "renamed_with_the_keys_to_it",
        before: &[
            table!(
                "author",
                r#"Author, table: "authors", pk: id => i32, { name: text [nullable] }, meta: { indexes: [(name)] }"#
            ),
            table!(
                "book",
                r#"Book, table: "books", pk: id => i32, { label: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] }"#
            ),
        ],
        after: &[
            table!(
                "author",
                r#"Author, table: "writers", changed_from: "authors", pk: id => i32, { name: text [nullable] }, meta: { indexes: [(name)] }"#
            ),
            table!(
                "book",
                r#"Book, table: "books", pk: id => i32, { label: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] }"#
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, label, author_id) VALUES (1, 'book', 1)",
        ],
        changed: &[(
            "SELECT writers.name FROM books JOIN writers ON writers.id = author_id",
            &["Hugo"],
        )],
        refused: &["INSERT INTO books (id, author_id) VALUES (2, 99)"],
        undone: &[(
            "SELECT authors.name FROM books JOIN authors ON authors.id = author_id",
            &["Hugo"],
        )],
        ..Case::EMPTY
    },
    // The former name is not given: a table goes, another one comes.
    Case {
        name: "renamed_without_saying_so",
        before: &[table!(
            "draft",
            r#"Draft, table: "drafts", pk: id => i32, { a: text [nullable] }"#
        )],
        after: &[table!(
            "draft",
            r#"Draft, table: "sketches", pk: id => i32, { a: text [nullable] }"#
        )],
        destroys: &["drafts"],
        rows: &["INSERT INTO drafts (id, a) VALUES (1, 'lost')"],
        changed: &[("SELECT count(*) FROM sketches", &["0"])],
        undone: &[("SELECT count(*) FROM drafts", &["0"])],
        ..Case::EMPTY
    },
    Case {
        name: "renamed_and_changed",
        before: &[table!(
            "shop",
            r#"Shop, table: "shops", pk: id => i32, { label: text [nullable], old_note: text [nullable], size: int [nullable] }, meta: { indexes: [(label)] }"#
        )],
        after: &[
            table!(
                "town",
                r#"Town, table: "towns", pk: id => i32, { name: text [nullable] }"#
            ),
            table!(
                "shop",
                r#"Shop, table: "bakeries", changed_from: "shops", pk: id => i32, { title: text [nullable, changed_from: "label"], size: bigint [nullable], town_id: int [nullable] }, relations: { belongs_to: town via town_id [set_null] }, meta: { indexes: [(title)] }"#
            ),
        ],
        destroys: &["bakeries"],
        rows: &["INSERT INTO shops (id, label, size) VALUES (1, 'Ble', 3)"],
        changed: &[
            ("SELECT title FROM bakeries", &["Ble"]),
            ("SELECT size FROM bakeries", &["3"]),
        ],
        undone: &[
            ("SELECT label FROM shops", &["Ble"]),
            ("SELECT size FROM shops", &["3"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "names_swapped",
        before: &[
            table!(
                "cat",
                r#"Cat, table: "cats", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] }"#
            ),
            table!(
                "dog",
                r#"Dog, table: "dogs", pk: id => i32, { label: text [nullable], cat_id: int [nullable] }, relations: { belongs_to: cat via cat_id [set_null] }, meta: { indexes: [(label)] }"#
            ),
        ],
        after: &[
            table!(
                "cat",
                r#"Cat, table: "dogs", changed_from: "cats", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] }"#
            ),
            table!(
                "dog",
                r#"Dog, table: "cats", changed_from: "dogs", pk: id => i32, { label: text [nullable], cat_id: int [nullable] }, relations: { belongs_to: cat via cat_id [set_null] }, meta: { indexes: [(label)] }"#
            ),
        ],
        rows: &[
            "INSERT INTO cats (id, label) VALUES (1, 'cat')",
            "INSERT INTO dogs (id, label, cat_id) VALUES (1, 'dog', 1)",
        ],
        changed: &[
            ("SELECT label FROM dogs", &["cat"]),
            ("SELECT label FROM cats", &["dog"]),
        ],
        undone: &[
            ("SELECT label FROM cats", &["cat"]),
            ("SELECT label FROM dogs", &["dog"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "names_shifted",
        before: &[
            table!(
                "plane",
                r#"Plane, table: "planes", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] }"#
            ),
            table!(
                "train",
                r#"Train, table: "trains", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] }"#
            ),
        ],
        after: &[
            table!(
                "plane",
                r#"Plane, table: "trains", changed_from: "planes", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] }"#
            ),
            table!(
                "train",
                r#"Train, table: "buses", changed_from: "trains", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] }"#
            ),
        ],
        rows: &[
            "INSERT INTO planes (id, label) VALUES (1, 'plane')",
            "INSERT INTO trains (id, label) VALUES (1, 'train')",
        ],
        changed: &[
            ("SELECT label FROM trains", &["plane"]),
            ("SELECT label FROM buses", &["train"]),
        ],
        undone: &[
            ("SELECT label FROM planes", &["plane"]),
            ("SELECT label FROM trains", &["train"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "names_rotated",
        before: &[
            table!(
                "red",
                r#"Red, table: "reds", pk: id => i32, { label: text [nullable] }"#
            ),
            table!(
                "green",
                r#"Green, table: "greens", pk: id => i32, { label: text [nullable] }"#
            ),
            table!(
                "blue",
                r#"Blue, table: "blues", pk: id => i32, { label: text [nullable] }"#
            ),
        ],
        after: &[
            table!(
                "red",
                r#"Red, table: "greens", changed_from: "reds", pk: id => i32, { label: text [nullable] }"#
            ),
            table!(
                "green",
                r#"Green, table: "blues", changed_from: "greens", pk: id => i32, { label: text [nullable] }"#
            ),
            table!(
                "blue",
                r#"Blue, table: "reds", changed_from: "blues", pk: id => i32, { label: text [nullable] }"#
            ),
        ],
        rows: &[
            "INSERT INTO reds (id, label) VALUES (1, 'red')",
            "INSERT INTO greens (id, label) VALUES (1, 'green')",
            "INSERT INTO blues (id, label) VALUES (1, 'blue')",
        ],
        changed: &[
            ("SELECT label FROM greens", &["red"]),
            ("SELECT label FROM blues", &["green"]),
            ("SELECT label FROM reds", &["blue"]),
        ],
        undone: &[
            ("SELECT label FROM reds", &["red"]),
            ("SELECT label FROM greens", &["green"]),
            ("SELECT label FROM blues", &["blue"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "cycle_created",
        after: &[
            table!(
                "team",
                r#"Team, table: "teams", pk: id => i32, { captain_id: int [nullable] }, relations: { belongs_to: player via captain_id [set_null] }"#
            ),
            table!(
                "player",
                r#"Player, table: "players", pk: id => i32, { team_id: int [nullable] }, relations: { belongs_to: team via team_id [cascade] }"#
            ),
        ],
        refused: &[
            "INSERT INTO teams (id, captain_id) VALUES (1, 99)",
            "INSERT INTO players (id, team_id) VALUES (1, 99)",
        ],
        ..Case::EMPTY
    },
    Case {
        name: "cycle_dropped",
        before: &[
            table!(
                "egg",
                r#"Egg, table: "eggs", pk: id => i32, { hen_id: int [nullable] }, relations: { belongs_to: hen via hen_id [set_null] }"#
            ),
            table!(
                "hen",
                r#"Hen, table: "hens", pk: id => i32, { egg_id: int [nullable] }, relations: { belongs_to: egg via egg_id [cascade] }"#
            ),
        ],
        destroys: &["eggs", "hens"],
        refused_again: &["INSERT INTO eggs (id, hen_id) VALUES (1, 99)"],
        ..Case::EMPTY
    },
    Case {
        name: "pointing_to_itself_renamed",
        before: &[table!(
            "page",
            r#"Page, table: "pages", pk: id => i32, { parent_id: int [nullable] }, relations: { belongs_to: page via parent_id [set_null] }"#
        )],
        after: &[table!(
            "page",
            r#"Page, table: "sheets", changed_from: "pages", pk: id => i32, { parent_id: int [nullable] }, relations: { belongs_to: page via parent_id [set_null] }"#
        )],
        rows: &[
            "INSERT INTO pages (id) VALUES (1)",
            "INSERT INTO pages (id, parent_id) VALUES (2, 1)",
        ],
        changed: &[("SELECT parent_id FROM sheets ORDER BY id", &["-", "1"])],
        refused: &["INSERT INTO sheets (id, parent_id) VALUES (3, 99)"],
        undone: &[("SELECT parent_id FROM pages ORDER BY id", &["-", "1"])],
        ..Case::EMPTY
    },
];

#[tokio::test]
#[ignore = "runs the installed `runique` command in Docker databases"]
async fn every_change_of_a_table() {
    play("tables", CASES).await;
}
