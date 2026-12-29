use crate::migration::builder_data::read::treat::*;

/// The table renames `model` declares: see [`ParsedModel::renames`].
pub(in crate::migration::builder_data::read::treat) fn declared_renames(
    model: &ModelInput,
) -> Vec<NameChange> {
    let former_table = model.changed_from.as_deref().unwrap_or(&model.table);
    let mut renames: Vec<NameChange> = Vec::new();
    if former_table != model.table {
        renames.push(NameChange {
            from: former_table.to_string(),
            to: model.table.clone(),
        });
    }
    for decl in &model.lists {
        let name = decl.name.to_string();
        let former_field = decl
            .attrs
            .iter()
            .find_map(|a| match a {
                FormFieldAttr::ChangedFrom(old) => Some(old.as_str()),
                _ => None,
            })
            .unwrap_or(&name);
        let former = format!("{former_table}_{former_field}");
        let now = format!("{}_{}", model.table, name);
        if former != now {
            renames.push(NameChange {
                from: former,
                to: now,
            });
        }
    }
    renames
}
