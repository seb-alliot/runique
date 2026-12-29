//! Loading and initialization of the Tera template engine (internal + user).
use std::{error::Error, path::Path};

use tera::Tera;

use super::constants::*;
use crate::{
    aliases::{ARlockmap, StrMap},
    component::{self, Replacements},
    config::RuniqueConfig,
    templates::{filters::assets, integrity::build_integrity_map},
};

/// Loads and configures the Tera instance with internal framework templates and project templates.
pub(crate) struct TemplateLoader;

/// The SRI hashes of the static files, by folder: the project's
/// (`{% static %}`) and Runique's own (`{% runique_static %}`, the admin's
/// sheets and scripts).
#[derive(Default)]
pub(crate) struct Integrity {
    pub site: StrMap,
    pub runique: StrMap,
}

impl TemplateLoader {
    /// Initializes Tera and processes all templates (internal + users). Called
    /// on every render in development, where nothing is hashed: a stylesheet
    /// being edited must load, and hashing every file on each page has a cost.
    pub fn init(config: &RuniqueConfig, url_registry: ARlockmap) -> Result<Tera, Box<dyn Error>> {
        if config.dev {
            return Self::load(config, url_registry, &Integrity::default());
        }
        Self::init_with_integrity(config, url_registry).map(|(tera, _)| tera)
    }

    /// Runique's templates alone, nothing replaced: the signatures its own
    /// components have.
    pub(crate) fn load_runique_only(
        config: &RuniqueConfig,
        url_registry: ARlockmap,
    ) -> Result<Tera, Box<dyn Error>> {
        let mut config = config.clone();
        config.components = Replacements::default();
        config.static_files.templates_dir.clear();
        Self::load(&config, url_registry, &Integrity::default())
    }

    /// The boot's `init`: the hashes are always computed, in development too,
    /// for the admin to refuse a stylesheet that isn't a file of the static
    /// folder. Its pages only carry them in production.
    pub(crate) fn init_with_integrity(
        config: &RuniqueConfig,
        url_registry: ARlockmap,
    ) -> Result<(Tera, Integrity), Box<dyn Error>> {
        let hashes = Integrity {
            site: build_integrity_map(Path::new(&config.static_files.staticfiles_dirs)),
            runique: build_integrity_map(Path::new(&config.static_files.static_runique_path)),
        };
        let tera = if config.dev {
            Self::load(config, url_registry, &Integrity::default())?
        } else {
            Self::load(config, url_registry, &hashes)?
        };
        Ok((tera, hashes))
    }

    fn load(
        config: &RuniqueConfig,
        url_registry: ARlockmap,
        integrity_map: &Integrity,
    ) -> Result<Tera, Box<dyn Error>> {
        let mut tera = Tera::default();
        tera.autoescape_on(TEMPLATE_EXTENSIONS.to_vec());

        // A library of the project first: its components are there for the
        // templates below, and Runique's own filters keep their names.
        for register in &config.tera_libraries {
            register(&mut tera).inspect_err(Self::tell_failure)?;
        }

        // 1b. Register custom filters (static, media, form, etc.)
        assets::register_asset_filters(
            &mut tera,
            config.static_files.static_url.clone(),
            config.static_files.media_url.clone(),
            config.static_files.static_runique_url.clone(),
            config.static_files.media_runique.clone(),
            url_registry.clone(),
        );

        if let Some(site) = &config.site_langs {
            assets::register_lang_link(&mut tera, url_registry, site.clone());
        }

        // `UTC`, the default, changes nothing: dates are stored in it.
        if let Ok(zone) = config.timezone.parse::<chrono_tz::Tz>()
            && zone != chrono_tz::UTC
        {
            crate::templates::register_time_zone(&mut tera, zone);
        }

        assets::register_integrity_filter(&mut tera, integrity_map.site.clone());

        // 3. Runique's templates, then the developer's (WITH preprocess). One
        //    batch: Tera checks every include and every call once all are in.
        let mut all_templates = Self::internal_templates(integrity_map, &config.components)?;
        let internal_loaded = all_templates.len();
        // The project's own components, called by the blocks it composed.
        all_templates.extend(config.components.own_components().map(|(name, content)| {
            let content = Self::process_content(content.to_string(), integrity_map);
            (name.to_string(), content)
        }));

        // 4. Processing loop for configured template directories (dev) (WITH preprocess)
        // Runique's own templates live under this crate's `templates/`, embedded
        // by `include_str!`; the block frames among them hold the
        // `{% components %}` marker that only the block pipeline resolves. Run
        // from the source tree, a project `templates_dir` of `templates`
        // resolves to this very folder, and globbing it would hand Tera those
        // raw frames. A deployed app never points here, so this is a no-op there.
        let own_templates = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("templates")
            .canonicalize()
            .ok();
        // The extensions Tera escapes (`autoescape_on` above), and no other.
        for dir_string in &config.static_files.templates_dir {
            let template_dir = Path::new(dir_string);
            if let Some(own) = &own_templates
                && let Ok(dir) = template_dir.canonicalize()
                && &dir == own
            {
                continue;
            }
            for extension in TEMPLATE_EXTENSIONS {
                let pattern = format!("{}/**/*.{extension}", template_dir.display());

                if let Ok(paths) = glob::glob(&pattern) {
                    for entry in paths.flatten() {
                        // Calculation of the template's logical name (relative path)
                        let name = entry
                            .strip_prefix(template_dir)?
                            .to_string_lossy()
                            .replace("\\", "/");
                        component::refuse_file(&name, &entry)?;

                        let content = std::fs::read_to_string(&entry)?;
                        component::refuse_dev_block(&content, &entry)?;

                        let processed = Self::process_content(content, integrity_map);

                        all_templates.push((name, processed));
                    }
                }
            }
        }

        let user_count = all_templates.len() - internal_loaded;
        tera.add_raw_templates(all_templates)
            .inspect_err(Self::tell_failure)?;

        // One line, for whichever of its two channels is on.
        if let Some(level) =
            crate::log::log_level!(templates.load).or(crate::log::log_level!(builder.templates))
        {
            let internal_count = SIMPLE_TEMPLATES.len()
                + ERROR_CORPS.len()
                + component::all().count()
                + AUTH_TEMPLATES.len()
                + LOADED_ADMIN_TEMPLATES.len();
            crate::runique_log!(
                level,
                internal = internal_count,
                user = user_count,
                total = internal_count + user_count,
                "{}",
                crate::translation::t(runique_i18n::keys::framework::build::log::TEMPLATES_LOADED)
            );
        }

        Ok(tera)
    }

    /// Tera's message already has the name of the template and the line.
    fn tell_failure(error: &tera::Error) {
        tracing::error!(%error, "{}", crate::translation::t(runique_i18n::keys::framework::build::log::TEMPLATES_FAILED_LOAD));
    }

    /// The HTML templates embedded in the Runique binary (WITH preprocess),
    /// each component the project replaced taken from `components`, and each
    /// block of components written from it: refused when a component can't take
    /// what its block gives.
    ///
    /// Returned to be added in the same single batch as the developer's:
    /// Tera 2 resolves `{% include %}` and `{% extends %}` when a template is
    /// added, so templates added one by one reject any whose dependency comes
    /// later (`debug.html` includes six partials declared after it).
    fn internal_templates(
        integrity_map: &Integrity,
        components: &Replacements,
    ) -> Result<Vec<(String, String)>, String> {
        let components = components.written()?;
        Ok(SIMPLE_TEMPLATES
            .iter()
            .chain(ERROR_CORPS.iter())
            .chain(AUTH_TEMPLATES.iter())
            .chain(LOADED_ADMIN_TEMPLATES.iter())
            .map(|(name, content)| (name.to_string(), content.to_string()))
            .chain(
                components
                    .into_iter()
                    .map(|written| (written.name, written.content)),
            )
            .map(|(name, content)| (name, Self::process_content(content, integrity_map)))
            .collect())
    }
}
