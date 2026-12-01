/// Parsed, formatting-independent view of `Migrator::migrations()`'s `lib.rs`.
#[derive(Default)]
pub(crate) struct LibState {
    pub(crate) uses_migrations_table: bool,
    pub(crate) mods: Vec<String>,
    pub(crate) entries: Vec<String>,
}
