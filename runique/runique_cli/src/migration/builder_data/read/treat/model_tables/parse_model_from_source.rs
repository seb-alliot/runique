use crate::{migration::builder_data::read::treat::*, utils::Refusal};

/// Parses the `model!{}` invocation of a Rust source file: its snake_case
/// name, its table, and the tables of its list fields. `Ok(None)` when the
/// file has no `model!{}`; an error when the file isn't valid Rust, when the
/// model doesn't parse, or when the file declares more than one model.
pub fn parse_model_from_source(source: &str) -> Result<Option<ParsedModel>> {
    let file = syn::parse_str::<syn::File>(source).map_err(|e| anyhow::anyhow!(located(&e)))?;
    let mut collector = MacroCollector::<ModelInput>::new("model");
    collector.visit_file(&file);

    let mut models = Vec::new();
    for parsed in collector.found {
        models.push(parsed.map_err(|e| anyhow::anyhow!(located(&e)))?);
    }
    if models.len() > 1 {
        return Err(Refusal::new(
            runique_i18n::keys::cli::makemigrations::error::MODELS_IN_ONE_FILE,
            [models.len()],
        )
        .into());
    }
    Ok(models.pop().map(|model| {
        let schema = model_to_parsed_schema(&model);
        ParsedModel {
            name: snake_case(&model.name.to_string()),
            lists: list_tables(&model, &schema),
            managed: model.meta.as_ref().is_none_or(|meta| meta.managed),
            renames: declared_renames(&model),
            columns: model
                .pk
                .one()
                .map(|pk| &pk.name)
                .into_iter()
                .chain(model.fields.iter().map(|field| &field.name))
                .map(|field| (field.to_string(), model.column_of(field)))
                .collect(),
            schema,
        }
    }))
}
