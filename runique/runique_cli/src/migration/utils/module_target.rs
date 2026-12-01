use crate::migration::up::apply::{enum_target, migration_target};

/// What a generated migration module is about: a table of a model, a table
/// an `extend!{}` block adds to, or an enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleTarget<'a> {
    Table(&'a str),
    Extend(&'a str),
    Enum(&'a str),
}

impl ModuleTarget<'_> {
    /// The name of the table or of the enum.
    pub fn name(&self) -> &str {
        match self {
            ModuleTarget::Table(name) | ModuleTarget::Extend(name) | ModuleTarget::Enum(name) => {
                name
            }
        }
    }
}

/// What a generated migration module is about; `None` for a module Runique
/// didn't name. Two modules about the same thing follow each other.
pub fn module_target(module: &str) -> Option<ModuleTarget<'_>> {
    match migration_target(module) {
        Some((true, table)) => Some(ModuleTarget::Extend(table)),
        Some((false, table)) => Some(ModuleTarget::Table(table)),
        None => enum_target(module).map(ModuleTarget::Enum),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        seaorm_alter_module_name, seaorm_enum_alter_module_name, seaorm_enum_create_module_name,
        seaorm_extend_module_name,
    };

    const TS: &str = "20250218_143000";

    // One question for the three kinds of module, and none answers for
    // another: a table, an extension and an enum of the same name differ.
    #[test]
    fn what_a_module_is_about_tells_tables_extensions_and_enums_apart() {
        let modules = [
            seaorm_alter_module_name(TS, "genre"),
            seaorm_extend_module_name(TS, "genre"),
            seaorm_enum_alter_module_name(TS, "genre"),
        ];
        let table = module_target(&modules[0]).unwrap();
        let extend = module_target(&modules[1]).unwrap();
        let of_enum = module_target(&modules[2]).unwrap();

        assert_eq!(table, ModuleTarget::Table("genre"));
        assert_eq!(extend, ModuleTarget::Extend("genre"));
        assert_eq!(of_enum, ModuleTarget::Enum("genre"));
        assert!(table != extend && extend != of_enum && table != of_enum);
        for target in [table, extend, of_enum] {
            assert_eq!(target.name(), "genre");
        }
        // Created then changed: the same enum, the two follow each other.
        assert_eq!(
            module_target(&seaorm_enum_create_module_name(TS, "genre")),
            Some(of_enum)
        );
        assert_eq!(module_target("m20250218_143000_seed_genre_table"), None);
    }
}
