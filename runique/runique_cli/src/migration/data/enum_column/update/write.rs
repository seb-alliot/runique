use crate::migration::{
    data::{
        alter_table, column::col_type_method, enum_column::enum_column_type, enum_type,
        unless_sqlite,
    },
    types::ParsedColumn,
};

/// A column entering or leaving enum-ness, both directions (`up`: old -> new,
/// `down`: new -> old) — reusing sea-query's builder (`ColumnDef::using`) rather
/// than hand-written SQL for the `ALTER COLUMN ... TYPE ... USING` cast: bare
/// `modify_column` renders `ALTER COLUMN x TYPE enum_type` with no `USING`
/// clause at all, which Postgres rejects on an existing non-enum column (it
/// requires an explicit cast to know how to reinterpret each row's data).
/// `.using()` is Postgres-specific — the other backends' `TableAlterOption`
/// renderers never read `column_def.spec.using`, so setting it unconditionally
/// is harmless there; MySQL's `ENUM(...)` is inline (no separate type to create
/// first) and SQLite has no native enum (plain column either way).
///
/// One direction of that change: `from` is the column's current shape, `to`
/// is what it becomes after this statement runs.
pub(crate) fn write(table: &str, from: &ParsedColumn, to: &ParsedColumn) -> String {
    let mut out = String::new();
    let from_is_enum = !from.enum_string_values.is_empty();
    let to_is_enum = !to.enum_string_values.is_empty();

    // The enum a column enters exists by then: created by its own migration,
    // earlier in the run, when it is new.

    let col_def = if to_is_enum {
        format!(
            "ColumnDef::new_with_type(Alias::new(\"{col}\"), {ty})",
            col = to.name,
            ty = enum_column_type(to),
        )
    } else {
        format!(
            "ColumnDef::new(Alias::new(\"{col}\")).{ty}",
            col = to.name,
            ty = col_type_method(to),
        )
    };
    // Postgres reinterprets each existing row's value through this cast target —
    // the enum name when entering it, `text` when leaving back to a plain column.
    let cast_target = if to_is_enum {
        to.enum_name.as_deref().unwrap_or(&to.name).to_string()
    } else {
        "text".to_string()
    };

    // No `.null()`/`.not_null()` on this modify_column: sea-query's Postgres backend
    // renders `spec.nullable` as a SEPARATE "ALTER COLUMN ... SET/DROP NOT NULL" clause,
    // and `.using()` is appended at the very end of the whole statement regardless of
    // which clause it "belongs" to — combining both produces the invalid
    // "TYPE t, ALTER COLUMN x SET NOT NULL USING expr" (USING stranded after NOT NULL
    // instead of right after TYPE). An enum transition never changes nullability
    // anyway, so the column's existing NOT NULL/NULL constraint is simply left alone.
    // sea-query's SQLite backend `panic!`s unconditionally on ANY `modify_column`
    // (not a SQL-syntax rejection at runtime — the statement builder itself refuses
    // to render one), so this whole ALTER must be skipped there rather than merely
    // guarded like the CREATE/DROP TYPE calls. Harmless to skip: SQLite has no native
    // enum (`ColumnType::Enum` renders as plain `enum_text`), so the column already
    // behaves as free-form text before and after this migration on that engine.
    let change = format!(
        "modify_column({col_def}.using(Expr::col(Alias::new(\"{}\")).cast_as(Alias::new(\"{cast_target}\"))))",
        to.name,
    );
    out.push_str(&unless_sqlite(&alter_table(table, &change, "            ")));
    out.push('\n');

    // The old type is only droppable once nothing references it any more — after
    // the ALTER above has moved the column off it.
    if from_is_enum && !to_is_enum {
        let enum_name = from.enum_name.as_deref().unwrap_or(&from.name);
        out.push_str(&enum_type::delete::write(enum_name));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column(enum_name: Option<&str>, values: &[&str]) -> ParsedColumn {
        ParsedColumn {
            name: "kind".into(),
            enum_name: enum_name.map(str::to_string),
            enum_string_values: values.iter().map(|value| value.to_string()).collect(),
            ..ParsedColumn::default()
        }
    }

    // The type is dropped when the column leaves it, and in no other case:
    // not when it enters one, not when it goes from an enum to another, not
    // when no enum is involved.
    #[test]
    fn the_old_type_is_dropped_only_when_the_column_leaves_its_enum() {
        let (text, genre) = (column(None, &[]), column(Some("Genre"), &["Roman"]));
        let other = column(Some("Mood"), &["Calm"]);
        let drops = |from: &ParsedColumn, to: &ParsedColumn| {
            write("books", from, to).contains("drop_enum_type")
        };

        assert!(drops(&genre, &text));
        assert!(!drops(&text, &genre));
        assert!(!drops(&genre, &other));
        assert!(!drops(&text, &text));
        assert!(
            write("books", &genre, &text).contains(r#"drop_enum_type(manager, "genre")"#),
            "the type of the column it leaves"
        );
    }
}
