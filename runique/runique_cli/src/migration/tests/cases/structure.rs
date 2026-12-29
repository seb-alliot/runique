//! What a database holds, one line per column, index, key and enum type,
//! without what two ways of reaching the same models may leave different:
//! the place of a column in its table, the order of the values of an enum,
//! the names the engine gives by itself.
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};

/// The first `N` columns of every row `sql` gives, as text.
pub(super) async fn read<const N: usize>(db: &DatabaseConnection, sql: &str) -> Vec<[String; N]> {
    let rows = db
        .query_all_raw(Statement::from_string(db.get_database_backend(), sql))
        .await
        .unwrap_or_else(|e| panic!("{e}\n{sql}"));
    rows.iter()
        .map(|row| {
            std::array::from_fn(|at| {
                row.try_get_by_index::<Option<String>>(at)
                    .or_else(|_| {
                        row.try_get_by_index::<Option<i64>>(at)
                            .map(|number| number.map(|n| n.to_string()))
                    })
                    .or_else(|_| {
                        row.try_get_by_index::<Option<i32>>(at)
                            .map(|number| number.map(|n| n.to_string()))
                    })
                    .or_else(|_| {
                        row.try_get_by_index::<Option<Vec<u8>>>(at)
                            .map(|bytes| bytes.map(|b| String::from_utf8_lossy(&b).into_owned()))
                    })
                    .unwrap_or_else(|e| panic!("{e}\n{sql}"))
                    .unwrap_or_else(|| "-".into())
            })
        })
        .collect()
}

pub(super) async fn structure(db: &DatabaseConnection) -> Vec<String> {
    let mut lines = match db.get_database_backend() {
        DbBackend::Postgres => postgres(db).await,
        DbBackend::MySql => mysql(db).await,
        _ => sqlite(db).await,
    };
    lines.sort();
    lines
}

/// An index, without the name the engine gives to the uniqueness of one
/// column.
fn index(table: &str, name: &str, unique: bool, columns: &str) -> String {
    let name = if unique && !columns.contains(',') {
        "-"
    } else {
        name
    };
    format!("index {table} {name} unique={unique} ({columns})")
}

async fn postgres(db: &DatabaseConnection) -> Vec<String> {
    let mut lines = Vec::new();
    for [table, column, kind, length, null, default] in read::<6>(
        db,
        "SELECT table_name::text, column_name::text, udt_name::text, concat(character_maximum_length, '/', numeric_precision, '/', numeric_scale), is_nullable::text, column_default::text FROM information_schema.columns WHERE table_schema = 'public'",
    )
    .await
    {
        lines.push(format!("column {table}.{column} {kind} {length} null={null} default={default}"));
    }
    for [table, name, unique, columns] in read::<4>(
        db,
        "SELECT t.relname::text, i.relname::text, x.indisunique::text, string_agg(a.attname::text, ',' ORDER BY k.n) FROM pg_index x JOIN pg_class t ON t.oid = x.indrelid JOIN pg_class i ON i.oid = x.indexrelid JOIN pg_namespace s ON s.oid = t.relnamespace CROSS JOIN LATERAL unnest(x.indkey) WITH ORDINALITY k(att, n) JOIN pg_attribute a ON a.attrelid = t.oid AND a.attnum = k.att WHERE s.nspname = 'public' AND NOT x.indisprimary GROUP BY 1, 2, 3",
    )
    .await
    {
        lines.push(index(&table, &name, unique == "true", &columns));
    }
    // What the columns of an index don't say: its condition, its search.
    for [definition] in read::<1>(
        db,
        "SELECT pg_get_indexdef(x.indexrelid) FROM pg_index x JOIN pg_class i ON i.oid = x.indexrelid JOIN pg_namespace s ON s.oid = i.relnamespace JOIN pg_am a ON a.oid = i.relam WHERE s.nspname = 'public' AND (x.indpred IS NOT NULL OR a.amname <> 'btree')",
    )
    .await
    {
        lines.push(definition);
    }
    for [table, name, definition] in read::<3>(
        db,
        "SELECT t.relname::text, c.conname::text, pg_get_constraintdef(c.oid) FROM pg_constraint c JOIN pg_class t ON t.oid = c.conrelid JOIN pg_namespace s ON s.oid = t.relnamespace WHERE s.nspname = 'public' AND c.contype = 'f'",
    )
    .await
    {
        lines.push(format!("key {table} {name} {definition}"));
    }
    for [table, columns] in read::<2>(
        db,
        "SELECT t.relname::text, pg_get_constraintdef(c.oid) FROM pg_constraint c JOIN pg_class t ON t.oid = c.conrelid JOIN pg_namespace s ON s.oid = t.relnamespace WHERE s.nspname = 'public' AND c.contype = 'p'",
    )
    .await
    {
        lines.push(format!("primary {table} {columns}"));
    }
    for [name, values] in read::<2>(
        db,
        "SELECT t.typname::text, string_agg(e.enumlabel::text, ',' ORDER BY e.enumlabel) FROM pg_type t JOIN pg_enum e ON e.enumtypid = t.oid GROUP BY 1",
    )
    .await
    {
        lines.push(format!("enum {name} ({values})"));
    }
    lines
}

async fn mysql(db: &DatabaseConnection) -> Vec<String> {
    let mut lines = Vec::new();
    for [table, column, kind, null, default, extra] in read::<6>(
        db,
        "SELECT TABLE_NAME, COLUMN_NAME, CAST(COLUMN_TYPE AS CHAR), IS_NULLABLE, CAST(COLUMN_DEFAULT AS CHAR), EXTRA FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE()",
    )
    .await
    {
        lines.push(format!("column {table}.{column} {kind} null={null} default={default} {extra}"));
    }
    let keys = read::<7>(
        db,
        "SELECT k.TABLE_NAME, k.COLUMN_NAME, k.CONSTRAINT_NAME, k.REFERENCED_TABLE_NAME, k.REFERENCED_COLUMN_NAME, r.DELETE_RULE, r.UPDATE_RULE FROM information_schema.KEY_COLUMN_USAGE k JOIN information_schema.REFERENTIAL_CONSTRAINTS r ON r.CONSTRAINT_SCHEMA = k.CONSTRAINT_SCHEMA AND r.CONSTRAINT_NAME = k.CONSTRAINT_NAME WHERE k.TABLE_SCHEMA = DATABASE() AND k.REFERENCED_TABLE_NAME IS NOT NULL",
    )
    .await;
    for [table, name, unique, columns] in read::<4>(
        db,
        "SELECT TABLE_NAME, INDEX_NAME, CAST(1 - MAX(NON_UNIQUE) AS CHAR), GROUP_CONCAT(COLUMN_NAME ORDER BY SEQ_IN_INDEX) FROM information_schema.STATISTICS WHERE TABLE_SCHEMA = DATABASE() GROUP BY TABLE_NAME, INDEX_NAME",
    )
    .await
    {
        lines.push(index(&table, &name, unique == "1", &columns));
    }
    lines.extend(keys.iter().map(|key| format!("key {}", key.join(" "))));
    lines
}

async fn sqlite(db: &DatabaseConnection) -> Vec<String> {
    let mut lines = Vec::new();
    for [definition] in read::<1>(
        db,
        "SELECT sql FROM sqlite_master WHERE type = 'index' AND sql LIKE '% WHERE %'",
    )
    .await
    {
        lines.push(definition);
    }
    for [table] in read::<1>(
        db,
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
    )
    .await
    {
        for [column, kind, required, default, key] in read::<5>(
            db,
            &format!("SELECT name, lower(type), \"notnull\", dflt_value, pk FROM pragma_table_info('{table}')"),
        )
        .await
        {
            lines.push(format!("column {table}.{column} {kind} required={required} default={default} key={key}"));
        }
        for [name, unique] in read::<2>(
            db,
            &format!("SELECT name, \"unique\" FROM pragma_index_list('{table}')"),
        )
        .await
        {
            let columns: Vec<String> = read::<1>(
                db,
                &format!("SELECT name FROM pragma_index_info('{name}') ORDER BY seqno"),
            )
            .await
            .into_iter()
            .map(|[column]| column)
            .collect();
            lines.push(index(&table, &name, unique == "1", &columns.join(",")));
        }
        for key in read::<5>(
            db,
            &format!("SELECT \"from\", \"table\", \"to\", on_delete, on_update FROM pragma_foreign_key_list('{table}')"),
        )
        .await
        {
            lines.push(format!("key {table} {}", key.join(" ")));
        }
    }
    lines
}
