//! The cases, in the order they are run in.
use super::{Case, Typed, engines::Engine};
use crate::migration::ColumnType;

pub(super) const CASES: &[Case] = &[
    Case {
        name: "unique_column_dropped",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], slug: text [unique, nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable] } }"#,
        )],
        rows: &[
            "INSERT INTO books (id, title, slug) VALUES (1, 'Gavroche', 'g'), (2, 'Cosette', 'c')",
        ],
        changed: &[(
            "SELECT title FROM books ORDER BY id",
            &["Gavroche", "Cosette"],
        )],
        undone: &[(
            "SELECT title FROM books ORDER BY id",
            &["Gavroche", "Cosette"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "unique_column_added",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], slug: text [unique, nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, title) VALUES (1, 'Gavroche')"],
        changed: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        undone: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        ..Case::EMPTY
    },
    Case {
        name: "column_renamed_in_its_indexes",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], tome: int [nullable] }, meta: { unique_together: [(title, tome)], indexes: [(title)] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { name: text [changed_from: "title", nullable], tome: int [nullable] }, meta: { unique_together: [(name, tome)], indexes: [(name)] } }"#,
        )],
        rows: &["INSERT INTO books (id, title) VALUES (1, 'Gavroche')"],
        changed: &[("SELECT name FROM books", &["Gavroche"])],
        undone: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        ..Case::EMPTY
    },
    Case {
        name: "named_index_redefined",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], tome: int [nullable] }, meta: { unique_together: [(title, tome) as "books_key"] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], tome: int [nullable] }, meta: { indexes: [(tome) as "books_key"] } }"#,
        )],
        rows: &["INSERT INTO books (id, title) VALUES (1, 'Gavroche')"],
        changed: &[("SELECT title FROM books", &["Gavroche"])],
        undone: &[("SELECT title FROM books", &["Gavroche"])],
        ..Case::EMPTY
    },
    Case {
        name: "column_renamed_in_its_named_index",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable] }, meta: { indexes: [(title) as "books_by_name"] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { name: text [changed_from: "title", nullable] }, meta: { indexes: [(name) as "books_by_name"] } }"#,
        )],
        rows: &["INSERT INTO books (id, title) VALUES (1, 'Gavroche')"],
        changed: &[("SELECT name FROM books", &["Gavroche"])],
        undone: &[("SELECT title FROM books", &["Gavroche"])],
        ..Case::EMPTY
    },
    Case {
        name: "column_renamed_and_redefined",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [unique, nullable], pages: int [default: 1] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { name: text [required, changed_from: "title"], sheets: int [default: 2, unique, changed_from: "pages"] } }"#,
        )],
        rows: &["INSERT INTO books (id, title) VALUES (1, 'Gavroche')"],
        changed: &[
            ("SELECT name FROM books", &["Gavroche"]),
            ("SELECT sheets FROM books", &["1"]),
        ],
        undone: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        ..Case::EMPTY
    },
    Case {
        name: "column_dropped_with_its_index",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], tome: int [nullable] }, meta: { indexes: [(tome), (title, tome)] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, title) VALUES (1, 'Gavroche')"],
        changed: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        undone: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        ..Case::EMPTY
    },
    Case {
        name: "columns_redefined",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [default: "x"], pages: int [default: 1], tome: int [nullable], price: decimal [max_digits: 8, decimal_places: 2, nullable], code: text [unique, nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], pages: bigint [default: 3, required], tome: text [nullable], price: decimal [max_digits: 10, decimal_places: 3, nullable], code: text [nullable] } }"#,
        )],
        rows: &[
            "INSERT INTO books (id, title, pages, tome, price, code) VALUES (1, 'Gavroche', 7, 12, 3.50, 'c')",
        ],
        changed: &[
            ("SELECT title FROM books ORDER BY id", &["Gavroche"]),
            ("SELECT pages FROM books", &["7"]),
            ("SELECT tome FROM books", &["12"]),
        ],
        undone: &[
            ("SELECT title FROM books ORDER BY id", &["Gavroche"]),
            ("SELECT pages FROM books", &["7"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "required_columns_added",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], pages: int [required], written: datetime [auto_now] } }"#,
        )],
        fill: &[("books", "pages", "Expr::val(5i64)")],
        rows: &["INSERT INTO books (id, title) VALUES (1, 'Gavroche')"],
        changed: &[
            ("SELECT title FROM books ORDER BY id", &["Gavroche"]),
            ("SELECT pages FROM books", &["5"]),
        ],
        undone: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        ..Case::EMPTY
    },
    Case {
        name: "columns_swapped",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], tagline: text [nullable] }, meta: { indexes: [(title)] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [changed_from: "tagline", nullable], tagline: text [changed_from: "title", nullable] }, meta: { indexes: [(title)] } }"#,
        )],
        rows: &["INSERT INTO books (id, title, tagline) VALUES (1, 'one', 'two')"],
        changed: &[
            ("SELECT title FROM books", &["two"]),
            ("SELECT tagline FROM books", &["one"]),
        ],
        undone: &[
            ("SELECT title FROM books", &["one"]),
            ("SELECT tagline FROM books", &["two"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "columns_shifted",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], tagline: int [nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { tagline: text [changed_from: "title", nullable], summary: int [changed_from: "tagline", nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, title, tagline) VALUES (1, 'one', 2)"],
        changed: &[
            ("SELECT tagline FROM books", &["one"]),
            ("SELECT summary FROM books", &["2"]),
        ],
        undone: &[
            ("SELECT title FROM books", &["one"]),
            ("SELECT tagline FROM books", &["2"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "unique_columns_swapped",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [unique, nullable], tagline: text [nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [unique, nullable, changed_from: "tagline"], tagline: text [nullable, changed_from: "title"] } }"#,
        )],
        rows: &["INSERT INTO books (id, title, tagline) VALUES (1, 'one', 'two')"],
        changed: &[
            ("SELECT title FROM books", &["two"]),
            ("SELECT tagline FROM books", &["one"]),
        ],
        undone: &[
            ("SELECT title FROM books", &["one"]),
            ("SELECT tagline FROM books", &["two"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "columns_rotated",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { a: text [nullable], b: int [nullable], c: text [nullable] }, meta: { unique_together: [(a, b)], indexes: [(c)] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { a: text [changed_from: "c", nullable], b: text [changed_from: "a", nullable], c: int [changed_from: "b", nullable] }, meta: { unique_together: [(b, c)], indexes: [(c)] } }"#,
        )],
        rows: &["INSERT INTO books (id, a, b, c) VALUES (1, 'one', 2, 'three')"],
        changed: &[
            ("SELECT a FROM books", &["three"]),
            ("SELECT b FROM books", &["one"]),
            ("SELECT c FROM books", &["2"]),
        ],
        undone: &[
            ("SELECT a FROM books", &["one"]),
            ("SELECT b FROM books", &["2"]),
            ("SELECT c FROM books", &["three"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "key_columns_swapped",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { author_id: int [nullable], editor_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade], belongs_to: author via editor_id [set_null] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { author_id: int [changed_from: "editor_id", nullable], editor_id: int [changed_from: "author_id", nullable] }, relations: { belongs_to: author via author_id [cascade], belongs_to: author via editor_id [set_null] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo'), (2, 'Sand')",
            "INSERT INTO books (id, author_id, editor_id) VALUES (1, 1, 2)",
        ],
        changed: &[
            ("SELECT author_id FROM books", &["2"]),
            ("SELECT editor_id FROM books", &["1"]),
        ],
        undone: &[
            ("SELECT author_id FROM books", &["1"]),
            ("SELECT editor_id FROM books", &["2"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "tables_swapped",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { label: text [nullable], parent_id: int [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade], belongs_to: book via parent_id [set_null] }, meta: { indexes: [(label)] } }"#,
            ),
            (
                "shelf",
                r#"model! { Shelf, table: "shelves", pk: id => i32, { label: text [nullable], author_id: int [nullable], book_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade], belongs_to: book via book_id [set_null] }, meta: { indexes: [(label)] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "shelves", changed_from: "books", pk: id => i32, { label: text [nullable], parent_id: int [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade], belongs_to: book via parent_id [set_null] }, meta: { indexes: [(label)] } }"#,
            ),
            (
                "shelf",
                r#"model! { Shelf, table: "books", changed_from: "shelves", pk: id => i32, { label: text [nullable], author_id: int [nullable], book_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade], belongs_to: book via book_id [set_null] }, meta: { indexes: [(label)] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, label, author_id) VALUES (1, 'book', 1)",
            "INSERT INTO shelves (id, label, author_id, book_id) VALUES (1, 'shelf', 1, 1)",
        ],
        changed: &[
            ("SELECT label FROM books", &["shelf"]),
            ("SELECT label FROM shelves", &["book"]),
        ],
        undone: &[
            ("SELECT label FROM books", &["book"]),
            ("SELECT label FROM shelves", &["shelf"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "tables_shifted",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { label: text [nullable], parent_id: int [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade], belongs_to: book via parent_id [set_null] }, meta: { indexes: [(label)] } }"#,
            ),
            (
                "shelf",
                r#"model! { Shelf, table: "shelves", pk: id => i32, { label: text [nullable], author_id: int [nullable], book_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade], belongs_to: book via book_id [set_null] }, meta: { indexes: [(label)] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "shelves", changed_from: "books", pk: id => i32, { label: text [nullable], parent_id: int [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade], belongs_to: book via parent_id [set_null] }, meta: { indexes: [(label)] } }"#,
            ),
            (
                "shelf",
                r#"model! { Shelf, table: "racks", changed_from: "shelves", pk: id => i32, { label: text [nullable], author_id: int [nullable], book_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade], belongs_to: book via book_id [set_null] }, meta: { indexes: [(label)] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, label, author_id) VALUES (1, 'book', 1)",
            "INSERT INTO shelves (id, label, author_id, book_id) VALUES (1, 'shelf', 1, 1)",
        ],
        changed: &[
            ("SELECT label FROM shelves", &["book"]),
            ("SELECT label FROM racks", &["shelf"]),
        ],
        undone: &[
            ("SELECT label FROM books", &["book"]),
            ("SELECT label FROM shelves", &["shelf"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "tables_renamed",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { label: text [nullable], parent_id: int [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade], belongs_to: book via parent_id [set_null] }, meta: { indexes: [(label)] } }"#,
            ),
            (
                "shelf",
                r#"model! { Shelf, table: "shelves", pk: id => i32, { label: text [nullable], author_id: int [nullable], book_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade], belongs_to: book via book_id [set_null] }, meta: { indexes: [(label)] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "writers", changed_from: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "works", changed_from: "books", pk: id => i32, { label: text [nullable], parent_id: int [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade], belongs_to: book via parent_id [set_null] }, meta: { indexes: [(label)] } }"#,
            ),
            (
                "shelf",
                r#"model! { Shelf, table: "shelves", pk: id => i32, { label: text [nullable], author_id: int [nullable], book_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade], belongs_to: book via book_id [set_null] }, meta: { indexes: [(label)] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, label, author_id) VALUES (1, 'book', 1)",
            "INSERT INTO shelves (id, label, author_id, book_id) VALUES (1, 'shelf', 1, 1)",
        ],
        changed: &[
            ("SELECT label FROM works", &["book"]),
            ("SELECT label FROM shelves", &["shelf"]),
        ],
        undone: &[("SELECT label FROM books", &["book"])],
        ..Case::EMPTY
    },
    Case {
        name: "tables_rotated",
        before: &[
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] } }"#,
            ),
            (
                "shelf",
                r#"model! { Shelf, table: "shelves", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] } }"#,
            ),
            (
                "room",
                r#"model! { Room, table: "rooms", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] } }"#,
            ),
        ],
        after: &[
            (
                "book",
                r#"model! { Book, table: "shelves", changed_from: "books", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] } }"#,
            ),
            (
                "shelf",
                r#"model! { Shelf, table: "rooms", changed_from: "shelves", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] } }"#,
            ),
            (
                "room",
                r#"model! { Room, table: "books", changed_from: "rooms", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO books (id, label) VALUES (1, 'book')",
            "INSERT INTO shelves (id, label) VALUES (1, 'shelf')",
            "INSERT INTO rooms (id, label) VALUES (1, 'room')",
        ],
        changed: &[
            ("SELECT label FROM shelves", &["book"]),
            ("SELECT label FROM rooms", &["shelf"]),
            ("SELECT label FROM books", &["room"]),
        ],
        undone: &[
            ("SELECT label FROM books", &["book"]),
            ("SELECT label FROM shelves", &["shelf"]),
            ("SELECT label FROM rooms", &["room"]),
        ],
        ..Case::EMPTY
    },
    // The first key keeps its model, whose table changes its name; the second
    // one keeps the name `shelves`, which is another model by then.
    Case {
        name: "tables_swapped_under_the_keys_of_another",
        before: &[
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] } }"#,
            ),
            (
                "shelf",
                r#"model! { Shelf, table: "shelves", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] } }"#,
            ),
            (
                "loan",
                r#"model! { Loan, table: "loans", pk: id => i32, { book_id: int [nullable], shelf_id: int [nullable] }, relations: { belongs_to: book via book_id [cascade], belongs_to: shelf via shelf_id [set_null] } }"#,
            ),
        ],
        after: &[
            (
                "book",
                r#"model! { Book, table: "shelves", changed_from: "books", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] } }"#,
            ),
            (
                "shelf",
                r#"model! { Shelf, table: "books", changed_from: "shelves", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] } }"#,
            ),
            (
                "loan",
                r#"model! { Loan, table: "loans", pk: id => i32, { book_id: int [nullable], shelf_id: int [nullable] }, relations: { belongs_to: book via book_id [cascade], belongs_to: book via shelf_id [set_null] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO books (id, label) VALUES (1, 'book')",
            "INSERT INTO shelves (id, label) VALUES (1, 'shelf')",
            "INSERT INTO loans (id, book_id, shelf_id) VALUES (1, 1, 1)",
        ],
        changed: &[(
            "SELECT shelves.label FROM loans JOIN shelves ON shelves.id = book_id",
            &["book"],
        )],
        undone: &[(
            "SELECT books.label FROM loans JOIN books ON books.id = book_id",
            &["book"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "tables_swapped_and_changed",
        before: &[
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { label: text [nullable], note: text [nullable] }, meta: { indexes: [(label), (note)] } }"#,
            ),
            (
                "shelf",
                r#"model! { Shelf, table: "shelves", pk: id => i32, { label: text [nullable], size: int [nullable] }, meta: { indexes: [(label)] } }"#,
            ),
        ],
        after: &[
            (
                "book",
                r#"model! { Book, table: "shelves", changed_from: "books", pk: id => i32, { label: text [nullable], note: text [nullable], shelf_id: int [nullable] }, relations: { belongs_to: shelf via shelf_id [set_null] }, meta: { indexes: [(note)] } }"#,
            ),
            (
                "shelf",
                r#"model! { Shelf, table: "books", changed_from: "shelves", pk: id => i32, { name: text [changed_from: "label", nullable] }, meta: { indexes: [(name)] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO books (id, label) VALUES (1, 'book')",
            "INSERT INTO shelves (id, label, size) VALUES (1, 'shelf', 3)",
        ],
        changed: &[
            ("SELECT label FROM shelves", &["book"]),
            ("SELECT name FROM books", &["shelf"]),
        ],
        undone: &[
            ("SELECT label FROM books", &["book"]),
            ("SELECT label FROM shelves", &["shelf"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "table_renamed_with_a_key_to_a_new_table",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { label: text [nullable] }, meta: { indexes: [(label)] } }"#,
        )],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "works", changed_from: "books", pk: id => i32, { label: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [set_null] }, meta: { indexes: [(label)] } }"#,
            ),
        ],
        rows: &["INSERT INTO books (id, label) VALUES (1, 'book')"],
        changed: &[("SELECT label FROM works", &["book"])],
        undone: &[("SELECT label FROM books", &["book"])],
        ..Case::EMPTY
    },
    Case {
        name: "key_dropped_as_its_target_is_renamed",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { label: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
            (
                "shelf",
                r#"model! { Shelf, table: "shelves", pk: id => i32, { author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "writers", changed_from: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "works", changed_from: "books", pk: id => i32, { label: text [nullable], author_id: int [nullable] } }"#,
            ),
            (
                "shelf",
                r#"model! { Shelf, table: "shelves", pk: id => i32, { author_id: int [nullable] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, label, author_id) VALUES (1, 'book', 1)",
        ],
        changed: &[("SELECT author_id FROM works", &["1"])],
        undone: &[("SELECT author_id FROM books", &["1"])],
        ..Case::EMPTY
    },
    Case {
        name: "table_dropped_as_its_target_is_renamed",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { label: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        after: &[(
            "author",
            r#"model! { Author, table: "writers", changed_from: "authors", pk: id => i32, { name: text [nullable] } }"#,
        )],
        rows: &["INSERT INTO authors (id, name) VALUES (1, 'Hugo')"],
        changed: &[("SELECT name FROM writers", &["Hugo"])],
        undone: &[("SELECT name FROM authors", &["Hugo"])],
        ..Case::EMPTY
    },
    Case {
        name: "key_added",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, title, author_id) VALUES (1, 'Gavroche', 1)",
        ],
        changed: &[("SELECT author_id FROM books", &["1"])],
        undone: &[("SELECT author_id FROM books", &["1"])],
        ..Case::EMPTY
    },
    Case {
        name: "key_dropped",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, title, author_id) VALUES (1, 'Gavroche', 1)",
        ],
        changed: &[("SELECT author_id FROM books", &["1"])],
        undone: &[("SELECT author_id FROM books", &["1"])],
        ..Case::EMPTY
    },
    Case {
        name: "key_action_changed",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [set_null] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, title, author_id) VALUES (1, 'Gavroche', 1)",
        ],
        changed: &[("SELECT author_id FROM books", &["1"])],
        undone: &[("SELECT author_id FROM books", &["1"])],
        ..Case::EMPTY
    },
    Case {
        name: "key_column_added",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, title) VALUES (1, 'Gavroche')",
        ],
        changed: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        undone: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        ..Case::EMPTY
    },
    Case {
        name: "key_column_dropped",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, title, author_id) VALUES (1, 'Gavroche', 1)",
        ],
        changed: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        undone: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        ..Case::EMPTY
    },
    Case {
        name: "key_column_renamed",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], writer_id: int [changed_from: "author_id", nullable] }, relations: { belongs_to: author via writer_id [cascade] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, title, author_id) VALUES (1, 'Gavroche', 1)",
        ],
        changed: &[("SELECT writer_id FROM books", &["1"])],
        undone: &[("SELECT author_id FROM books", &["1"])],
        ..Case::EMPTY
    },
    Case {
        name: "key_column_made_unique",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [unique, nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, title, author_id) VALUES (1, 'Gavroche', 1)",
        ],
        changed: &[("SELECT author_id FROM books", &["1"])],
        undone: &[("SELECT author_id FROM books", &["1"])],
        ..Case::EMPTY
    },
    Case {
        name: "column_retyped_as_it_takes_a_key",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: bigint [nullable] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, title, author_id) VALUES (1, 'Gavroche', 1)",
        ],
        changed: &[("SELECT author_id FROM books", &["1"])],
        undone: &[("SELECT author_id FROM books", &["1"])],
        ..Case::EMPTY
    },
    Case {
        name: "key_column_made_required",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable], code: int [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [required] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, title, author_id) VALUES (1, 'Gavroche', 1)",
        ],
        changed: &[("SELECT author_id FROM books", &["1"])],
        undone: &[("SELECT author_id FROM books", &["1"])],
        ..Case::EMPTY
    },
    Case {
        name: "target_dropped",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] } }"#,
        )],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, title, author_id) VALUES (1, 'Gavroche', NULL)",
        ],
        changed: &[("SELECT author_id FROM books", &["-"])],
        undone: &[("SELECT author_id FROM books", &["-"])],
        ..Case::EMPTY
    },
    Case {
        name: "index_on_a_key_added",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], tome: int [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], tome: int [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] }, meta: { indexes: [(author_id, tome)] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, title, author_id) VALUES (1, 'Gavroche', 1)",
        ],
        changed: &[("SELECT author_id FROM books", &["1"])],
        undone: &[("SELECT author_id FROM books", &["1"])],
        ..Case::EMPTY
    },
    Case {
        name: "index_on_a_key_dropped",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], tome: int [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] }, meta: { unique_together: [(author_id, tome)] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], tome: int [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, title, author_id) VALUES (1, 'Gavroche', 1)",
        ],
        changed: &[("SELECT author_id FROM books", &["1"])],
        undone: &[("SELECT author_id FROM books", &["1"])],
        ..Case::EMPTY
    },
    Case {
        name: "index_dropped_with_its_key",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], tome: int [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] }, meta: { indexes: [(author_id, tome)] } }"#,
            ),
        ],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], tome: int [nullable], author_id: int [nullable] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO authors (id, name) VALUES (1, 'Hugo')",
            "INSERT INTO books (id, title, author_id) VALUES (1, 'Gavroche', 1)",
        ],
        changed: &[("SELECT author_id FROM books", &["1"])],
        undone: &[("SELECT author_id FROM books", &["1"])],
        ..Case::EMPTY
    },
    Case {
        name: "cycle_of_keys_created",
        before: &[],
        after: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable], book_id: int [nullable] }, relations: { belongs_to: book via book_id [set_null] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "cycle_of_keys_dropped",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable], book_id: int [nullable] }, relations: { belongs_to: book via book_id [set_null] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], author_id: int [nullable] }, relations: { belongs_to: author via author_id [cascade] } }"#,
            ),
        ],
        after: &[],
        ..Case::EMPTY
    },
    Case {
        name: "enum_default_renamed",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { genre: choice [enum(Genre), default: "Roman"] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Novel [changed_from: "Roman"], Essai] }, { genre: choice [enum(Genre), default: "Novel"] } }"#,
        )],
        rows: &["INSERT INTO books (id, genre) VALUES (1, 'Roman'), (2, 'Essai')"],
        changed: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Novel", "Essai"],
        )],
        undone: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Essai"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "enum_value_renamed_then_used",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { genre: choice [enum(Genre), nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Novel [changed_from: "Roman"], Essai] }, { genre: choice [enum(Genre), nullable], other: choice [enum(Genre), default: "Novel"] } }"#,
        )],
        rows: &["INSERT INTO books (id, genre) VALUES (1, 'Roman'), (2, 'Essai')"],
        changed: &[
            (
                "SELECT concat(genre, '') FROM books ORDER BY id",
                &["Novel", "Essai"],
            ),
            (
                "SELECT concat(other, '') FROM books ORDER BY id",
                &["Novel", "Novel"],
            ),
        ],
        undone: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Essai"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "enum_value_merged",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { genre: choice [enum(Genre), nullable], old: int [nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman [changed_from: "Essai"]] }, { genre: choice [enum(Genre), nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, genre) VALUES (1, 'Roman'), (2, 'Essai')"],
        changed: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Roman"],
        )],
        undone: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Roman"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "enum_value_added",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { genre: choice [enum(Genre), nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai, Conte] }, { genre: choice [enum(Genre), default: "Conte"] } }"#,
        )],
        rows: &["INSERT INTO books (id, genre) VALUES (1, 'Roman'), (2, 'Essai')"],
        used: &["INSERT INTO books (id, genre) VALUES (3, 'Conte')"],
        typed: &[Typed::EnumRows("genre", "Conte", "Roman")],
        changed: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Essai"],
        )],
        undone: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Essai", "Roman"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "required_columns_dropped",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], pages: int [required], code: text [required, unique] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, title, pages, code) VALUES (1, 'Gavroche', 7, 'g')"],
        typed: &[
            Typed::Column("books", "pages", (ColumnType::Integer, None), "5"),
            Typed::Column("books", "code", (ColumnType::String, None), "c"),
        ],
        changed: &[("SELECT title FROM books", &["Gavroche"])],
        undone: &[
            ("SELECT pages FROM books", &["5"]),
            ("SELECT code FROM books", &["c"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "required_enum_column_dropped",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { title: text [nullable], genre: choice [enum(Genre), required] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, genre) VALUES (1, 'Roman'), (2, 'Essai')"],
        typed: &[Typed::Column(
            "books",
            "genre",
            (ColumnType::String, Some("Genre")),
            "Essai",
        )],
        changed: &[("SELECT count(*) FROM books", &["2"])],
        undone: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Essai", "Essai"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "columns_made_nullable",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [required], pages: int [required] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], pages: bigint [nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, title, pages) VALUES (1, 'Gavroche', 7)"],
        used: &["INSERT INTO books (id) VALUES (2)"],
        typed: &[
            Typed::Column("books", "title", (ColumnType::String, None), "Sans titre"),
            Typed::Column("books", "pages", (ColumnType::Integer, None), "5"),
        ],
        changed: &[
            ("SELECT title FROM books ORDER BY id", &["Gavroche"]),
            ("SELECT pages FROM books ORDER BY id", &["7"]),
        ],
        undone: &[
            (
                "SELECT title FROM books ORDER BY id",
                &["Gavroche", "Sans titre"],
            ),
            ("SELECT pages FROM books ORDER BY id", &["7", "5"]),
        ],
        ..Case::EMPTY
    },
    // Filled before it takes its former name back, under the one it has then.
    Case {
        name: "column_renamed_and_made_nullable",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [required] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { name: text [nullable, changed_from: "title"] } }"#,
        )],
        rows: &["INSERT INTO books (id, title) VALUES (1, 'Gavroche')"],
        used: &["INSERT INTO books (id) VALUES (2)"],
        typed: &[Typed::Column(
            "books",
            "name",
            (ColumnType::String, None),
            "Sans titre",
        )],
        changed: &[("SELECT name FROM books ORDER BY id", &["Gavroche"])],
        undone: &[(
            "SELECT title FROM books ORDER BY id",
            &["Gavroche", "Sans titre"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "enum_renamed",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { genre: choice [enum(Genre), default: "Roman"], second: choice [enum(Genre), nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Kind: [Roman, Essai] }, { genre: choice [enum(Kind), default: "Roman"], second: text [nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, genre) VALUES (1, 'Roman'), (2, 'Essai')"],
        changed: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Essai"],
        )],
        undone: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Essai"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "enum_column_dropped",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { title: text [nullable], genre: choice [enum(Genre), nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, genre) VALUES (1, 'Roman'), (2, 'Essai')"],
        changed: &[("SELECT count(*) FROM books", &["2"])],
        undone: &[("SELECT count(*) FROM books", &["2"])],
        ..Case::EMPTY
    },
    Case {
        name: "enum_column_left",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { genre: choice [enum(Genre), nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { genre: text [nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, genre) VALUES (1, 'Roman'), (2, 'Essai')"],
        changed: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Essai"],
        )],
        undone: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Essai"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "enum_column_entered",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { genre: text [nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { genre: choice [enum(Genre), nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, genre) VALUES (1, 'Roman'), (2, 'Essai')"],
        changed: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Essai"],
        )],
        undone: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Essai"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "enum_table_dropped",
        before: &[
            (
                "author",
                r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
            ),
            (
                "book",
                r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { genre: choice [enum(Genre), nullable] } }"#,
            ),
        ],
        after: &[(
            "author",
            r#"model! { Author, table: "authors", pk: id => i32, { name: text [nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, genre) VALUES (1, 'Roman'), (2, 'Essai')"],
        undone: &[("SELECT count(*) FROM books", &["0"])],
        ..Case::EMPTY
    },
    Case {
        name: "enum_column_moved_to_another",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai], Style: [Essai, Roman, Conte] }, { genre: choice [enum(Genre), nullable], second: choice [enum(Genre), nullable], style: choice [enum(Style), nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai], Style: [Essai, Roman, Conte] }, { genre: choice [enum(Style), default: "Conte"], second: choice [enum(Genre), nullable], style: choice [enum(Style), nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, genre) VALUES (1, 'Roman'), (2, 'Essai')"],
        changed: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Essai"],
        )],
        undone: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Essai"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "enum_column_moved_to_the_one_left",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai], Style: [Essai, Roman, Conte] }, { genre: choice [enum(Genre), nullable], style: choice [enum(Style), nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Style: [Essai, Roman, Conte] }, { genre: choice [enum(Style), nullable], style: choice [enum(Style), nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, genre) VALUES (1, 'Roman'), (2, 'Essai')"],
        changed: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Essai"],
        )],
        undone: &[(
            "SELECT concat(genre, '') FROM books ORDER BY id",
            &["Roman", "Essai"],
        )],
        ..Case::EMPTY
    },
    Case {
        name: "list_field_added",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { title: text [nullable], genres: checkbox [enum(Genre)] } }"#,
        )],
        rows: &["INSERT INTO books (id, title) VALUES (1, 'Gavroche')"],
        changed: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        undone: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        ..Case::EMPTY
    },
    Case {
        name: "list_field_dropped",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { title: text [nullable], genres: checkbox [enum(Genre)] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable] } }"#,
        )],
        rows: &[
            "INSERT INTO books (id, title) VALUES (1, 'Gavroche')",
            "INSERT INTO books_genres (id, owner_id, value) VALUES (1, 1, 'Roman')",
        ],
        changed: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        undone: &[("SELECT title FROM books ORDER BY id", &["Gavroche"])],
        ..Case::EMPTY
    },
    Case {
        name: "list_field_renamed",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Roman, Essai] }, { title: text [nullable], genres: checkbox [enum(Genre)] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Novel [changed_from: "Roman"], Essai] }, { title: text [nullable], styles: checkbox [enum(Genre), changed_from: "genres"] } }"#,
        )],
        rows: &[
            "INSERT INTO books (id, title) VALUES (1, 'Gavroche')",
            "INSERT INTO books_genres (id, owner_id, value) VALUES (1, 1, 'Roman')",
        ],
        changed: &[("SELECT concat(value, '') FROM books_styles", &["Novel"])],
        undone: &[("SELECT concat(value, '') FROM books_genres", &["Roman"])],
        ..Case::EMPTY
    },
    Case {
        name: "long_text_with_a_default",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], body: textarea [nullable] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], body: textarea [default: "empty"], note: textarea [default: "none", required], extra: json [default: "{}"] } }"#,
        )],
        rows: &["INSERT INTO books (id, title, body) VALUES (1, 'Gavroche', 'long')"],
        changed: &[
            ("SELECT title FROM books ORDER BY id", &["Gavroche"]),
            ("SELECT body FROM books", &["long"]),
            ("SELECT note FROM books", &["none"]),
        ],
        undone: &[
            ("SELECT title FROM books ORDER BY id", &["Gavroche"]),
            ("SELECT body FROM books", &["long"]),
        ],
        ..Case::EMPTY
    },
    Case {
        name: "long_text_default_dropped",
        before: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], body: textarea [default: "empty"] } }"#,
        )],
        after: &[(
            "book",
            r#"model! { Book, table: "books", pk: id => i32, { title: text [nullable], body: textarea [nullable] } }"#,
        )],
        rows: &["INSERT INTO books (id, title) VALUES (1, 'Gavroche')"],
        changed: &[("SELECT body FROM books", &["empty"])],
        undone: &[("SELECT body FROM books", &["empty"])],
        ..Case::EMPTY
    },
    Case {
        name: "partial_index_added",
        before: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, { guild: text [nullable], word: text [required] }, meta: { unique_together: [(guild, word) as "words_key"] } }"#,
        )],
        after: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, { guild: text [nullable], word: text [required] }, meta: { unique_together: [(guild, word) as "words_key", (word) where (guild isnull) as "words_global_key"] } }"#,
        )],
        rows: &["INSERT INTO words (id, guild, word) VALUES (1, 'g', 'a'), (2, NULL, 'b')"],
        used: &["INSERT INTO words (id, guild, word) VALUES (3, 'h', 'b')"],
        changed: &[("SELECT word FROM words ORDER BY id", &["a", "b"])],
        undone: &[("SELECT word FROM words ORDER BY id", &["a", "b", "b"])],
        engines: &[Engine::Postgres, Engine::Sqlite],
        ..Case::EMPTY
    },
    Case {
        name: "partial_index_condition_changed",
        before: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, { guild: text [nullable], word: text [required] }, meta: { indexes: [(word) where (guild ne "g") as "words_kept"] } }"#,
        )],
        after: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, { guild: text [nullable], word: text [required] }, meta: { indexes: [(word) where (guild ne "h", guild not_null) as "words_kept"] } }"#,
        )],
        rows: &["INSERT INTO words (id, guild, word) VALUES (1, 'g', 'a'), (2, NULL, 'b')"],
        changed: &[("SELECT word FROM words ORDER BY id", &["a", "b"])],
        undone: &[("SELECT word FROM words ORDER BY id", &["a", "b"])],
        engines: &[Engine::Postgres, Engine::Sqlite],
        ..Case::EMPTY
    },
    Case {
        name: "partial_index_column_renamed",
        before: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, { guild: text [nullable], word: text [required] }, meta: { indexes: [(word) where (guild isnull) as "words_kept"] } }"#,
        )],
        after: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, { server: text [changed_from: "guild", nullable], word: text [required] }, meta: { indexes: [(word) where (server isnull) as "words_kept"] } }"#,
        )],
        rows: &["INSERT INTO words (id, guild, word) VALUES (1, 'g', 'a'), (2, NULL, 'b')"],
        changed: &[("SELECT word FROM words ORDER BY id", &["a", "b"])],
        undone: &[("SELECT word FROM words ORDER BY id", &["a", "b"])],
        engines: &[Engine::Postgres, Engine::Sqlite],
        ..Case::EMPTY
    },
    Case {
        name: "partial_index_column_made_enum",
        before: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, { genre: text [required], word: text [required] }, meta: { indexes: [(word) where (genre eq "Roman") as "words_kept"] } }"#,
        )],
        after: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, enums: { Genre: [Roman, Essai] }, { genre: choice [enum(Genre), required], word: text [required] }, meta: { indexes: [(word) where (genre eq "Roman") as "words_kept"] } }"#,
        )],
        rows: &["INSERT INTO words (id, genre, word) VALUES (1, 'Roman', 'a'), (2, 'Essai', 'b')"],
        changed: &[(
            "SELECT concat(genre, '') FROM words ORDER BY id",
            &["Roman", "Essai"],
        )],
        undone: &[(
            "SELECT concat(genre, '') FROM words ORDER BY id",
            &["Roman", "Essai"],
        )],
        engines: &[Engine::Postgres, Engine::Sqlite],
        ..Case::EMPTY
    },
    Case {
        name: "partial_index_enum_value_added",
        before: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, enums: { Genre: [Roman, Essai] }, { genre: choice [enum(Genre), required], word: text [required] }, meta: { indexes: [(word) where (genre ne "Roman") as "words_kept"] } }"#,
        )],
        after: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, enums: { Genre: [Roman, Essai, Conte] }, { genre: choice [enum(Genre), required], word: text [required] }, meta: { indexes: [(word) where (genre ne "Roman") as "words_kept"] } }"#,
        )],
        rows: &["INSERT INTO words (id, genre, word) VALUES (1, 'Roman', 'a'), (2, 'Essai', 'b')"],
        changed: &[(
            "SELECT concat(genre, '') FROM words ORDER BY id",
            &["Roman", "Essai"],
        )],
        undone: &[(
            "SELECT concat(genre, '') FROM words ORDER BY id",
            &["Roman", "Essai"],
        )],
        engines: &[Engine::Postgres, Engine::Sqlite],
        ..Case::EMPTY
    },
    Case {
        name: "partial_index_enum_value_renamed",
        before: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, enums: { Genre: [Roman, Essai] }, { genre: choice [enum(Genre), required], word: text [required] }, meta: { indexes: [(word) where (genre eq "Roman") as "words_kept"] } }"#,
        )],
        after: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, enums: { Genre: [Novel [changed_from: "Roman"], Essai] }, { genre: choice [enum(Genre), required], word: text [required] }, meta: { indexes: [(word) where (genre eq "Novel") as "words_kept"] } }"#,
        )],
        rows: &["INSERT INTO words (id, genre, word) VALUES (1, 'Roman', 'a'), (2, 'Essai', 'b')"],
        changed: &[(
            "SELECT concat(genre, '') FROM words ORDER BY id",
            &["Novel", "Essai"],
        )],
        undone: &[(
            "SELECT concat(genre, '') FROM words ORDER BY id",
            &["Roman", "Essai"],
        )],
        engines: &[Engine::Postgres, Engine::Sqlite],
        ..Case::EMPTY
    },
    Case {
        name: "partial_index_enum_value_merged",
        before: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, enums: { Genre: [Roman, Essai] }, { genre: choice [enum(Genre), required], word: text [required] }, meta: { indexes: [(word) where (genre eq "Essai") as "words_kept"] } }"#,
        )],
        after: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, enums: { Genre: [Roman [changed_from: "Essai"]] }, { genre: choice [enum(Genre), required], word: text [required] }, meta: { indexes: [(word) where (genre eq "Roman") as "words_kept"] } }"#,
        )],
        rows: &["INSERT INTO words (id, genre, word) VALUES (1, 'Roman', 'a'), (2, 'Essai', 'b')"],
        changed: &[(
            "SELECT concat(genre, '') FROM words ORDER BY id",
            &["Roman", "Roman"],
        )],
        undone: &[(
            "SELECT concat(genre, '') FROM words ORDER BY id",
            &["Roman", "Roman"],
        )],
        engines: &[Engine::Postgres, Engine::Sqlite],
        ..Case::EMPTY
    },
    Case {
        name: "search_indexes_added",
        before: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, { guild: text [nullable], word: text [required] } }"#,
        )],
        after: &[(
            "word",
            r#"model! { Word, table: "words", pk: id => i32, { guild: text [nullable], word: text [required] }, meta: { extensions: ["unaccent"], indexes: [(word) using contains as "words_contains", (word) using icontains where (guild not_null) as "words_icontains", (guild, word) using full_text("simple") as "words_text"] } }"#,
        )],
        rows: &["INSERT INTO words (id, guild, word) VALUES (1, 'g', 'a'), (2, NULL, 'b')"],
        changed: &[("SELECT word FROM words ORDER BY id", &["a", "b"])],
        undone: &[("SELECT word FROM words ORDER BY id", &["a", "b"])],
        engines: &[Engine::Postgres],
        ..Case::EMPTY
    },
    Case {
        name: "renamed_table_pointed_to_by_several_columns",
        before: &[
            (
                "site",
                r#"model! { Site, table: "sites", pk: id => i32, { country: text [required, max_length: 10], num: int [required] }, meta: { unique_together: [(country, num)] } }"#,
            ),
            (
                "visit",
                r#"model! { Visit, table: "visits", pk: id => i32, { country: text [required, max_length: 10], num: int [required] }, relations: { belongs_to: site via (country, num) to (country, num) [cascade] } }"#,
            ),
        ],
        after: &[
            (
                "site",
                r#"model! { Site, table: "places", changed_from: "sites", pk: id => i32, { country: text [required, max_length: 10], num: int [required] }, meta: { unique_together: [(country, num)] } }"#,
            ),
            (
                "visit",
                r#"model! { Visit, table: "visits", pk: id => i32, { country: text [required, max_length: 10], num: int [required] }, relations: { belongs_to: site via (country, num) to (country, num) [cascade] } }"#,
            ),
        ],
        rows: &[
            "INSERT INTO sites (id, country, num) VALUES (1, 'fr', 1)",
            "INSERT INTO visits (id, country, num) VALUES (1, 'fr', 1)",
        ],
        changed: &[
            ("SELECT country FROM places", &["fr"]),
            ("SELECT country FROM visits", &["fr"]),
        ],
        undone: &[
            ("SELECT country FROM sites", &["fr"]),
            ("SELECT country FROM visits", &["fr"]),
        ],
        ..Case::EMPTY
    },
];
