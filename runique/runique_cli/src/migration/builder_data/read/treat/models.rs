use std::collections::{BTreeMap, HashMap};

use crate::migration::{
    builder_data::read::{
        collect_data::ModelFile,
        treat::{NameChange, ParsedModel},
        validate::enums_of::enums_of,
    },
    types::ParsedSchema,
};
use crate::table_runique::table_name::{
    GROUPES, GROUPES_DROITS, HISTORY, RESET_TOKENS, SESSIONS, USERS, USERS_GROUPES,
};

/// Tables created by the framework's own migrations, in every project, never
/// migrated from the app's entities.
const FRAMEWORK_TABLES: &[&str] = &[
    USERS,
    GROUPES,
    GROUPES_DROITS,
    USERS_GROUPES,
    SESSIONS,
    RESET_TOKENS,
    HISTORY,
];

/// The key of a model whose target is no entity module and no framework
/// table.
pub(crate) struct UnknownTarget {
    pub(crate) table: String,
    pub(crate) target: String,
    pub(crate) column: String,
}

/// What the validation looks at in the models once they are put together.
#[derive(Default)]
pub(crate) struct ModelChecks {
    /// Each database enum, with the models and the `extend!{}` blocks that
    /// declare it.
    pub(crate) enums: BTreeMap<String, Vec<String>>,
    /// In the order of the models, then of their keys.
    pub(crate) unknown_targets: Vec<UnknownTarget>,
}

/// The models of a project, put together.
pub(crate) struct TreatedModels {
    /// The tables to migrate: those of the managed models, then those of
    /// their list fields.
    pub(crate) schemas: Vec<ParsedSchema>,
    /// The tables of the models declared `managed: false`, list tables
    /// included.
    pub(crate) paused: Vec<String>,
    /// The table renames the managed models declare.
    pub(crate) renames: Vec<NameChange>,
    pub(crate) checks: ModelChecks,
}

/// Puts the models read together: the framework's own tables are left out,
/// the paused ones named apart, and each `belongs_to` is given the real
/// table and primary key of its target — the entity module of that name, or
/// a framework table. Nothing is refused here: what the validation needs is
/// in `checks`.
pub(crate) fn treat_models(files: Vec<ModelFile>, extend_blocks: &[ParsedSchema]) -> TreatedModels {
    let mut paused: Vec<String> = Vec::new();
    let mut renames: Vec<NameChange> = Vec::new();
    let mut schemas = Vec::new();
    let mut enums: BTreeMap<String, Vec<String>> = BTreeMap::new();
    // List fields' tables: their key to the owner is already resolved.
    let mut list_schemas: Vec<ParsedSchema> = Vec::new();

    // module name → (table, primary key column)
    let mut targets: HashMap<String, (String, String)> = FRAMEWORK_TABLES
        .iter()
        .map(|t| (t.to_string(), (t.to_string(), "id".to_string())))
        .collect();

    for ModelFile { module, model } in files {
        let ParsedModel {
            schema,
            lists,
            managed,
            renames: declared,
            ..
        } = model;
        let pk = schema
            .primary_key
            .as_ref()
            .map_or_else(|| "id".to_string(), |pk| pk.name.clone());
        targets.insert(module, (schema.table_name.clone(), pk));
        // Ignore tables provided by the framework (its own migrations)
        if FRAMEWORK_TABLES.contains(&schema.table_name.as_str()) {
            continue;
        }
        if !managed {
            paused.push(schema.table_name);
            paused.extend(lists.into_iter().map(|list| list.table_name));
            continue;
        }
        for name in enums_of(&schema, &lists) {
            enums
                .entry(name)
                .or_default()
                .push(schema.table_name.clone());
        }
        schemas.push(schema);
        list_schemas.extend(lists);
        renames.extend(declared);
    }

    for block in extend_blocks {
        for name in enums_of(block, &[]) {
            enums
                .entry(name)
                .or_default()
                .push(format!("extend!{{}} {}", block.table_name));
        }
    }

    let mut unknown_targets: Vec<UnknownTarget> = Vec::new();
    for schema in &mut schemas {
        for fk in &mut schema.foreign_keys {
            match targets.get(&fk.to_table) {
                Some((table, pk)) => {
                    fk.to_table = table.clone();
                    fk.to_column = pk.clone();
                }
                None => unknown_targets.push(UnknownTarget {
                    table: schema.table_name.clone(),
                    target: fk.to_table.clone(),
                    column: fk.from_column.clone(),
                }),
            }
        }
    }

    schemas.extend(list_schemas);
    TreatedModels {
        schemas,
        paused,
        renames,
        checks: ModelChecks {
            enums,
            unknown_targets,
        },
    }
}
