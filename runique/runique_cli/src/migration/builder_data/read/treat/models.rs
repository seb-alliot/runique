use std::collections::{BTreeMap, HashMap};

use crate::migration::{
    builder_data::read::{
        collect_data::{EntitiesFolder, ModelFile},
        treat::{NameChange, ParsedModel},
        validate::enums_of::{DeclaredEnum, enums_of},
    },
    data::enum_type::file_name,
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
    /// Each database enum by the name of its files, as the models and the
    /// `extend!{}` blocks declare it.
    pub(crate) enums: BTreeMap<String, Vec<DeclaredEnum>>,
    /// In the order of the models, then of their keys.
    pub(crate) unknown_targets: Vec<UnknownTarget>,
    /// Each module that more than one file of the entities folder is named
    /// after, with those files, sorted by path: `makemigrations` declares
    /// each file as a module of the folder by its name, and a `belongs_to`
    /// names a model by its file.
    pub(crate) modules_twice: BTreeMap<String, Vec<String>>,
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
/// table and primary key of its target (the entity module of that name, or
/// a framework table). Nothing is refused here: what the validation needs is
/// in `checks`, the files of `folder` that share a name included.
pub(crate) fn treat_models(
    files: Vec<ModelFile>,
    extend_blocks: &[ParsedSchema],
    folder: &EntitiesFolder,
) -> TreatedModels {
    let mut paused: Vec<String> = Vec::new();
    let mut renames: Vec<NameChange> = Vec::new();
    let mut schemas = Vec::new();
    let mut enums: BTreeMap<String, Vec<DeclaredEnum>> = BTreeMap::new();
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
        for declared in enums_of(&schema.table_name, &schema, &lists) {
            enums
                .entry(file_name(&declared.name))
                .or_default()
                .push(declared);
        }
        schemas.push(schema);
        list_schemas.extend(lists);
        renames.extend(declared);
    }

    for block in extend_blocks {
        for declared in enums_of(&format!("extend!{{}} {}", block.table_name), block, &[]) {
            enums
                .entry(file_name(&declared.name))
                .or_default()
                .push(declared);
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
            modules_twice: modules_twice(folder),
        },
    }
}

/// Each module name that more than one file of `folder` carries, `mod.rs`
/// files aside, with those files sorted by path.
fn modules_twice(folder: &EntitiesFolder) -> BTreeMap<String, Vec<String>> {
    // module name → the files of that name
    let mut module_files: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in &folder.files {
        let Some(module) = path.file_stem().and_then(|n| n.to_str()) else {
            continue;
        };
        if module == "mod" {
            continue;
        }
        module_files
            .entry(module.to_string())
            .or_default()
            .push(path.display().to_string());
    }
    module_files.retain(|_, paths| paths.len() > 1);
    module_files
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::{
        FkAction,
        data::table::sample_table,
        types::{ParsedColumn, ParsedFk},
    };

    const FRAMEWORK: [&str; 7] = [
        "eihwaz_users",
        "eihwaz_groupes",
        "eihwaz_groupes_droits",
        "eihwaz_users_groupes",
        "eihwaz_sessions",
        "eihwaz_reset_tokens",
        "eihwaz_history",
    ];

    fn model(module: &str, schema: ParsedSchema, managed: bool) -> ModelFile {
        ModelFile {
            module: module.to_string(),
            model: ParsedModel {
                name: module.to_string(),
                schema,
                lists: Vec::new(),
                managed,
                renames: Vec::new(),
            },
        }
    }

    fn pointing_at(table: &str, target: &str) -> ParsedSchema {
        ParsedSchema {
            foreign_keys: vec![ParsedFk {
                from_column: format!("{target}_id"),
                to_table: target.to_string(),
                to_column: "id".into(),
                on_delete: FkAction::Cascade,
                on_update: FkAction::NoAction,
            }],
            ..sample_table(table)
        }
    }

    fn tables(treated: &TreatedModels) -> Vec<&str> {
        treated
            .schemas
            .iter()
            .map(|schema| schema.table_name.as_str())
            .collect()
    }

    // The tables the framework's migrations create are never migrated from a
    // model, managed or not: each of the seven is left out, and only theirs.
    #[test]
    fn a_model_of_a_framework_table_is_left_out_and_the_others_kept() {
        let mut files: Vec<ModelFile> = FRAMEWORK
            .iter()
            .map(|table| model(table, sample_table(table), true))
            .collect();
        files.push(model("note", sample_table("notes"), true));
        files.push(model("eihwaz_other", sample_table("eihwaz_other"), true));

        let treated = treat_models(files, &[], &EntitiesFolder::default());

        assert_eq!(tables(&treated), ["notes", "eihwaz_other"]);
        assert!(treated.paused.is_empty());
    }

    // Left out before the question of `managed`: a framework table declared
    // `managed: false` is not paused either, a project table is.
    #[test]
    fn a_paused_framework_table_is_not_paused() {
        let files = vec![
            model("eihwaz_history", sample_table("eihwaz_history"), false),
            model("note", sample_table("notes"), false),
        ];

        let treated = treat_models(files, &[], &EntitiesFolder::default());

        assert_eq!(treated.paused, ["notes"]);
        assert!(treated.schemas.is_empty());
    }

    // A key to a framework table is resolved without a model for it, each of
    // the seven, to its table and its `id`; one to nothing is unknown.
    #[test]
    fn a_key_to_a_framework_table_is_resolved_and_one_to_nothing_is_not() {
        let mut files: Vec<ModelFile> = FRAMEWORK
            .iter()
            .map(|target| {
                model(
                    &format!("from_{target}"),
                    pointing_at(&format!("on_{target}"), target),
                    true,
                )
            })
            .collect();
        files.push(model(
            "lost",
            pointing_at("lost_things", "eihwaz_unknown"),
            true,
        ));

        let treated = treat_models(files, &[], &EntitiesFolder::default());

        for target in FRAMEWORK {
            let schema = treated
                .schemas
                .iter()
                .find(|schema| schema.table_name == format!("on_{target}"))
                .unwrap();
            assert_eq!(schema.foreign_keys[0].to_table, target);
            assert_eq!(schema.foreign_keys[0].to_column, "id");
        }
        let unknown = &treated.checks.unknown_targets;
        assert_eq!(unknown.len(), 1);
        assert_eq!(
            (
                unknown[0].table.as_str(),
                unknown[0].target.as_str(),
                unknown[0].column.as_str()
            ),
            ("lost_things", "eihwaz_unknown", "eihwaz_unknown_id")
        );
    }

    // A key to an entity module takes the table and the primary key of that
    // module, not the name written in the key.
    #[test]
    fn a_key_to_an_entity_module_takes_its_table_and_its_key() {
        let target = ParsedSchema {
            primary_key: Some(ParsedColumn {
                name: "post_id".into(),
                ..ParsedColumn::default()
            }),
            ..sample_table("posts")
        };
        let files = vec![
            model("post", target, true),
            model("comment", pointing_at("comments", "post"), true),
        ];

        let treated = treat_models(files, &[], &EntitiesFolder::default());

        let fk = &treated.schemas[1].foreign_keys[0];
        assert_eq!(
            (fk.to_table.as_str(), fk.to_column.as_str()),
            ("posts", "post_id")
        );
        assert!(treated.checks.unknown_targets.is_empty());
    }

    // Two files of one name in the entities folder, models or not, at any
    // depth, are noted with their files sorted by path; a name used once is
    // not, and the `mod.rs` files are no module of the folder.
    #[test]
    fn two_files_of_one_name_are_noted_with_their_files() {
        let folder = EntitiesFolder {
            path: "src/entities".into(),
            declarations: None,
            files: [
                "src/entities/author.rs",
                "src/entities/blog/mod.rs",
                "src/entities/blog/post.rs",
                "src/entities/forum/mod.rs",
                "src/entities/forum/post.rs",
                "src/entities/mod.rs",
            ]
            .map(std::path::PathBuf::from)
            .to_vec(),
        };

        let treated = treat_models(Vec::new(), &[], &folder);

        assert_eq!(
            treated.checks.modules_twice.into_iter().collect::<Vec<_>>(),
            [(
                "post".to_string(),
                vec![
                    "src/entities/blog/post.rs".to_string(),
                    "src/entities/forum/post.rs".to_string()
                ]
            )]
        );
    }
}
