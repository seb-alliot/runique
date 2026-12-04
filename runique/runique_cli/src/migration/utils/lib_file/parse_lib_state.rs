use super::{LibState, SEA_ORM_CLI_PLACEHOLDER_MODULE, extract_box_entries, find_vec_span};

/// What a migration crate's `lib.rs` declares: its modules, the entries of
/// `Migrator::migrations()`, and whether it uses the framework's
/// `migrations_table`; the placeholder module of `sea-orm-cli` is left out.
pub(crate) fn parse_lib_state(content: &str) -> LibState {
    let uses_migrations_table = content.contains("migrations_table");
    let mut mods = Vec::new();
    for line in content.lines() {
        if let Some(rest) = line.trim().strip_prefix("mod ")
            && let Some(name) = rest.strip_suffix(';')
            && name != SEA_ORM_CLI_PLACEHOLDER_MODULE
            && !mods.contains(&name.to_string())
        {
            mods.push(name.to_string());
        }
    }
    let entries = match find_vec_span(content) {
        Some((s, e)) => extract_box_entries(&content[s..e])
            .into_iter()
            .filter(|entry| !entry.contains(SEA_ORM_CLI_PLACEHOLDER_MODULE))
            .collect(),
        None => Vec::new(),
    };
    LibState {
        uses_migrations_table,
        mods,
        entries,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD_LIB: &str = "use sea_orm_migration::prelude::*;
mod m20250101_000000_create_old_table;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(m20250101_000000_create_old_table::Migration)]
    }
}
";

    #[test]
    fn a_lib_with_a_vec_gives_its_entries_and_one_without_gives_none() {
        let with = parse_lib_state(OLD_LIB);
        assert_eq!(with.mods, ["m20250101_000000_create_old_table"]);
        assert_eq!(
            with.entries,
            ["Box::new(m20250101_000000_create_old_table::Migration)"]
        );
        assert!(!with.uses_migrations_table);

        let without = parse_lib_state("mod m1_create_a_table;\nmod m2_create_b_table;\n");
        assert_eq!(without.mods, ["m1_create_a_table", "m2_create_b_table"]);
        assert!(without.entries.is_empty());
    }
}
