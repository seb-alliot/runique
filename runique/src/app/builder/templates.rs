//! The templates at startup: what the models of the admin change added to what
//! the project does, Tera loaded, then every component checked.
use tera::Tera;

#[cfg(feature = "admin")]
use crate::app::staging::AdminStaging;
use crate::{
    config::RuniqueConfig,
    errors::build::BuildError,
    templates::loader::{Integrity, TemplateLoader},
    utils::aliases::ARlockmap,
};

/// Tera with every template of the project and of Runique, and the
/// integrity hashes of the static files. A component the project replaced must
/// take what Runique passes to its own, and every component declare what it
/// reads.
pub(super) fn load_templates(
    config: &RuniqueConfig,
    url_registry: &ARlockmap,
) -> Result<(Tera, Integrity), BuildError> {
    let replaced = &config.components;
    replaced.check_contents().map_err(BuildError::template)?;
    let (tera, integrity) = TemplateLoader::init_with_integrity(config, url_registry.clone())
        .map_err(|e| BuildError::template(e.to_string()))?;
    if !replaced.is_empty() {
        let runique = TemplateLoader::load_runique_only(config, url_registry.clone())
            .map_err(|e| BuildError::template(e.to_string()))?;
        replaced
            .check_signatures(&runique, &tera)
            .map_err(BuildError::template)?;
    }
    replaced.check_bodies(&tera).map_err(BuildError::template)?;
    Ok((tera, integrity))
}

/// What each model of the admin changes, given to the templates before Tera
/// loads them; a file that has the name of a template of the admin is refused
/// first: it no longer replaces it.
#[cfg(feature = "admin")]
pub(super) fn add_admin_models(
    admin: &AdminStaging,
    config: &mut RuniqueConfig,
) -> Result<(), BuildError> {
    if !admin.enabled {
        return Ok(());
    }
    crate::admin::template::closed::check_files(config).map_err(BuildError::template)?;
    for model in admin.site.models() {
        config
            .components
            .add_model(model.key(), model.components().clone());
    }
    Ok(())
}

/// What a model changes is on one of its pages: elsewhere, nobody would see it.
#[cfg(feature = "admin")]
pub(super) fn check_admin_models(
    admin: &AdminStaging,
    config: &RuniqueConfig,
) -> Result<(), BuildError> {
    use crate::admin::template::{calls::Calls, trial::replaced_details};
    if !admin.enabled {
        return Ok(());
    }
    Calls::of(&config.components)
        .and_then(|calls| {
            calls.check_models(&config.components, &admin.site, &replaced_details(admin))
        })
        .map_err(BuildError::template)
}
