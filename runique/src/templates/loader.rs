//! Loading and initialization of the Tera template engine (internal + user).
use std::{error::Error, path::Path};

use regex::Captures;
use tera::Tera;

use super::constants::*;
use crate::{
    component::{self, Replacements},
    config::RuniqueConfig,
    templates::{integrity::build_integrity_map, static_tera},
    utils::{
        aliases::{ARlockmap, StrMap},
        same_line_count,
    },
};

/// Loads and configures the Tera instance with internal framework templates and project templates.
pub(crate) struct TemplateLoader;

/// `content` rewritten as Runique loads its templates (`{% csrf %}`,
/// `{% static %}`, `{% runique_static %}`, `{% link %}`…), without the SRI
/// hashes: for a test that builds its own Tera from Runique's templates.
#[doc(hidden)]
pub fn preprocess(content: &str) -> String {
    TemplateLoader::process_content(content.to_string(), &Integrity::default(), &[])
}

/// The SRI hashes of the static files, by folder: the project's
/// (`{% static %}`) and Runique's own (`{% runique_static %}`, the admin's
/// sheets and scripts).
#[derive(Default)]
pub(crate) struct Integrity {
    pub site: StrMap,
    pub runique: StrMap,
}

/// A block the developer replaced: what `{% dev_block "<name>" %}` becomes,
/// in place of the include of Runique's template for it.
#[doc(hidden)]
#[derive(Debug, Clone, Default)]
pub struct BlockDispatch {
    pub name: String,
    pub content: String,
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

    /// Runique's templates and the developer's, with no admin block replaced:
    /// what Runique's own admin pages read, for the override check.
    #[cfg(feature = "admin")]
    pub(crate) fn load_without_replacements(
        config: &RuniqueConfig,
        url_registry: ARlockmap,
    ) -> Result<Tera, Box<dyn Error>> {
        let mut config = config.clone();
        config.block_dispatch.clear();
        Self::load(&config, url_registry, &Integrity::default())
    }

    /// Runique's templates alone, nothing replaced: the signatures its own
    /// components have.
    pub(crate) fn load_runique_only(
        config: &RuniqueConfig,
        url_registry: ARlockmap,
    ) -> Result<Tera, Box<dyn Error>> {
        let mut config = config.clone();
        config.block_dispatch.clear();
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

        // 1b. Register custom filters (static, media, form, etc.)
        static_tera::register_asset_filters(
            &mut tera,
            config.static_files.static_url.clone(),
            config.static_files.media_url.clone(),
            config.static_files.static_runique_url.clone(),
            config.static_files.media_runique.clone(),
            url_registry.clone(),
        );

        if let Some(site) = &config.site_langs {
            static_tera::register_lang_link(&mut tera, url_registry, site.clone());
        }

        // `UTC`, the default, changes nothing: dates are stored in it.
        if let Ok(zone) = config.timezone.parse::<chrono_tz::Tz>()
            && zone != chrono_tz::UTC
        {
            static_tera::register_time_zone(&mut tera, zone);
        }

        static_tera::register_integrity_filter(&mut tera, integrity_map.site.clone());

        // 3. Runique's templates, the admin's with their block includes
        //    rewritten, then the developer's (WITH preprocess). One batch:
        //    Tera checks every include once all are in, so a rewritten include
        //    naming a developer's template resolves.
        let mut all_templates =
            Self::internal_templates(integrity_map, &config.block_dispatch, &config.components)?;
        let internal_loaded = all_templates.len();
        // The project's own components, called by the blocks it composed.
        all_templates.extend(config.components.own_components().map(|(name, content)| {
            let content =
                Self::process_content(content.to_string(), integrity_map, &config.block_dispatch);
            (name.to_string(), content)
        }));

        // 4. Processing loop for configured template directories (dev) (WITH preprocess)
        // The extensions Tera escapes (`autoescape_on` above), and no other.
        for dir_string in &config.static_files.templates_dir {
            let template_dir = Path::new(dir_string);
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

                        let processed =
                            Self::process_content(content, integrity_map, &config.block_dispatch);

                        all_templates.push((name, processed));
                    }
                }
            }
        }

        let user_count = all_templates.len() - internal_loaded;
        if let Err(e) = tera.add_raw_templates(all_templates) {
            // Tera's error message already contains the template name and line number
            tracing::error!(error = %e, "{}", crate::translation::t(runique_i18n::keys::framework::build::log::TEMPLATES_FAILED_LOAD));
            return Err(Box::new(e));
        }

        if let Some(level) = crate::log::log_level!(builder.templates) {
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

    /// Applies all Runique transformations on a template content
    fn process_content(
        mut content: String,
        integrity_map: &Integrity,
        blocks: &[BlockDispatch],
    ) -> String {
        // A block the developer may replace, by its name: what he declared
        // for it, else Runique's template (written before Tera reads it, Tera
        // naming an include once). An unknown name stays, refused by Tera.
        content = DEV_BLOCK_REGEX
            .replace_all(&content, |caps: &Captures| {
                let name = &caps["name"];
                match blocks.iter().find(|b| b.name == name) {
                    Some(block) => same_line_count(&caps[0], block.content.clone()),
                    None => match admin_block(name) {
                        Some(path) => {
                            same_line_count(&caps[0], format!(r#"{{% include "{path}" %}}"#))
                        }
                        None => caps[0].to_string(),
                    },
                }
            })
            .to_string();

        // Simple replacements (Runique DSL)
        content = content.replace("{% csrf %}", r#"{% include "csrf.html" %}"#);
        content = content.replace("{% messages %}", r#"{% include "message.html" %}"#);
        content = content.replace("{% csp %}", r#"{% include "csp.html" %}"#);
        content = content.replace("{% hreflang %}", r#"{% include "hreflang.html" %}"#);

        // Form processing (Isolated fields)
        // No `| safe` is appended: the `form` filter declares `is_safe()`, so the
        // HTML it returns is emitted unescaped on its own authority. Same for
        // `| markdown` and `| sanitize`, which no longer need a rewrite at all.
        content = FORM_FIELD_REGEX
            .replace_all(&content, |caps: &Captures| {
                same_line_count(
                    &caps[0],
                    format!(r"{{{{ {} | form(field='{}') }}}}", &caps[1], &caps[2]),
                )
            })
            .to_string();

        // Form processing (Full form)
        content = FORM_FULL_REGEX
            .replace_all(&content, |caps: &Captures| {
                same_line_count(&caps[0], format!("{{{{ {} | form }}}}", &caps[1]))
            })
            .to_string();

        // Named link processing (link)
        content = LINK_REGEX
            .replace_all(&content, |caps: &Captures| {
                let name = &caps["name"];
                let params = caps
                    .name("params")
                    .map(|m| m.as_str().trim())
                    .filter(|s| !s.is_empty());
                let written = match params {
                    Some(p) => format!(r"{{{{ link(link='{}', {}) }}}}", name, p),
                    None => format!(r"{{{{ link(link='{}') }}}}", name),
                };
                same_line_count(&caps[0], written)
            })
            .to_string();

        // Admin form HTML ({{ form_fields.html }} → {{ form_fields.html | safe }})
        // form_fields.html is always Runique-generated HTML, never raw user input.
        content = ADMIN_FORM_HTML_REGEX
            .replace_all(&content, |caps: &Captures| {
                same_line_count(&caps[0], "{{ form_fields.html | safe }}".to_string())
            })
            .to_string();

        // Static/Media processing — literal strings: {% static "path" %} / {% media "path" %}
        content = BALISE_LINK
            .replace_all(&content, |caps: &Captures| {
                let path = &caps["link"];
                let tag = &caps["tag"];
                let q = &caps["q"];
                let url = format!(r#"{{{{ "{}" | {} }}}}"#, path, tag);
                // Each tag's files are hashed from its own folder.
                let map = match tag {
                    "runique_static" => &integrity_map.runique,
                    _ => &integrity_map.site,
                };
                let written = match map.get(path) {
                    Some(hash) => {
                        format!(
                            r#"{}{}{} integrity="{}" crossorigin="anonymous""#,
                            q, url, q, hash
                        )
                    }
                    None => format!("{}{}{}", q, url, q),
                };
                same_line_count(&caps[0], written)
            })
            .to_string();

        // Static/Media processing — Tera variables: {% media var %} / {% static var %}
        content = BALISE_LINK_VAR
            .replace_all(&content, |caps: &Captures| {
                same_line_count(
                    &caps[0],
                    format!("{{{{ {} | {} }}}}", &caps["var"], &caps["tag"]),
                )
            })
            .to_string();

        content
    }

    /// The HTML templates embedded in the Runique binary (WITH preprocess),
    /// each `{% dev_block %}` written from `blocks`, each component the project
    /// replaced taken from `replaced`, and each block of components written
    /// from it: refused when a component can't take what its block gives.
    ///
    /// Returned to be added in the same single batch as the developer's:
    /// Tera 2 resolves `{% include %}` and `{% extends %}` when a template is
    /// added, so templates added one by one reject any whose dependency comes
    /// later (`debug.html` includes six partials declared after it), and a
    /// `{% dev_block %}` naming a developer's template needs his in the set.
    fn internal_templates(
        integrity_map: &Integrity,
        blocks: &[BlockDispatch],
        replaced: &Replacements,
    ) -> Result<Vec<(String, String)>, String> {
        let components = replaced.written()?;
        Ok(SIMPLE_TEMPLATES
            .iter()
            .chain(ERROR_CORPS.iter())
            .chain(AUTH_TEMPLATES.iter())
            .chain(LOADED_ADMIN_TEMPLATES.iter())
            .map(|(name, content)| (*name, content.to_string()))
            .chain(components.into_iter().map(|(c, content)| (c.name, content)))
            .map(|(name, content)| {
                (
                    name.to_string(),
                    Self::process_content(content, integrity_map, blocks),
                )
            })
            .collect())
    }
}

/// Written from cargo-mutants survivors (2026-10-02): the preprocessor's
/// rewrites, checked on their exact output.
#[cfg(test)]
mod process_content_tests {
    use tracing_test::traced_test;

    use super::TemplateLoader;
    use crate::utils::aliases::StrMap;

    fn process(src: &str) -> String {
        TemplateLoader::process_content(src.to_string(), &super::Integrity::default(), &[])
    }

    fn with_runique(path: &str) -> super::Integrity {
        let mut runique = StrMap::new();
        runique.insert(path.to_string(), "sha384-abc".to_string());
        super::Integrity {
            runique,
            ..Default::default()
        }
    }

    /// Runique's own files get their SRI from Runique's folder.
    fn loaded_with(dev: bool) -> (String, super::Integrity) {
        use super::TemplateLoader;
        use crate::config::RuniqueConfig;

        let root = std::env::temp_dir().join(format!("rq_sri_{}", uuid::Uuid::new_v4()));
        let (statics, templates) = (root.join("static"), root.join("templates"));
        std::fs::create_dir_all(&statics).unwrap();
        std::fs::create_dir_all(&templates).unwrap();
        std::fs::write(statics.join("app.css"), "body{}").unwrap();
        std::fs::write(
            templates.join("page.html"),
            r#"<link rel="stylesheet" href="{% static "app.css" %}">"#,
        )
        .unwrap();
        let mut config = RuniqueConfig {
            dev,
            ..Default::default()
        };
        config.static_files.staticfiles_dirs = statics.to_string_lossy().into_owned();
        config.static_files.templates_dir = vec![templates.to_string_lossy().into_owned()];
        config.static_files.static_url = "/static".into();

        let reloaded = TemplateLoader::init(&config, Default::default()).unwrap();
        let (booted, hashes) =
            TemplateLoader::init_with_integrity(&config, Default::default()).unwrap();
        let context = tera::Context::new();
        let page = reloaded.render("page.html", &context).unwrap();
        assert_eq!(
            booted.render("page.html", &context).unwrap(),
            page,
            "the boot and the reload write the same page"
        );
        let _ = std::fs::remove_dir_all(&root);
        (page, hashes)
    }

    #[test]
    fn development_pages_carry_no_integrity_but_the_boot_still_hashes() {
        let (page, hashes) = loaded_with(true);
        assert!(page.contains("/static/app.css"), "{page}");
        assert!(!page.contains("integrity"), "{page}");
        assert!(hashes.site.contains_key("app.css"));
    }

    #[test]
    fn production_pages_carry_their_integrity() {
        let (page, hashes) = loaded_with(false);
        assert!(page.contains(r#"integrity="sha384-"#), "{page}");
        assert!(hashes.site.contains_key("app.css"));
    }

    #[test]
    fn a_runique_static_file_gets_its_integrity() {
        let out = TemplateLoader::process_content(
            r#"<link href="{% runique_static "css/a.css" %}">"#.to_string(),
            &with_runique("css/a.css"),
            &[],
        );
        assert!(
            out.contains(r#"{{ "css/a.css" | runique_static }}"#),
            "{out}"
        );
        assert!(
            out.contains(r#"integrity="sha384-abc" crossorigin="anonymous""#),
            "{out}"
        );
    }

    /// Each tag is hashed from its own folder: a project file of the same
    /// path never takes Runique's hash, nor the reverse.
    #[test]
    fn the_folders_never_lend_each_other_a_hash() {
        let out = TemplateLoader::process_content(
            r#"<link href="{% static "css/a.css" %}">"#.to_string(),
            &with_runique("css/a.css"),
            &[],
        );
        assert!(!out.contains("integrity"), "{out}");
    }

    /// A replaceable block is Runique's include, or the developer's dispatch
    /// when he replaced it; the other blocks stay Runique's.
    #[test]
    fn a_dev_block_is_runiques_unless_replaced() {
        let src = r#"{% dev_block "list_table" %}|{% dev_block "sidebar" %}"#;
        let plain = process(src);
        assert_eq!(
            plain,
            r#"{% include "admin/blocks/list/table.html" %}|{% include "admin/blocks/layout/sidebar.html" %}"#
        );
        let replaced = TemplateLoader::process_content(
            src.to_string(),
            &super::Integrity::default(),
            &[super::BlockDispatch {
                name: "list_table".into(),
                content: r#"{% include "mine.html" %}"#.into(),
            }],
        );
        assert_eq!(
            replaced,
            r#"{% include "mine.html" %}|{% include "admin/blocks/layout/sidebar.html" %}"#
        );
        assert_eq!(
            process(r#"{% dev_block "nope" %}"#),
            r#"{% dev_block "nope" %}"#,
            "left for Tera to refuse"
        );
    }

    #[test]
    fn runique_tags_become_tera() {
        assert_eq!(process("{% csrf %}"), r#"{% include "csrf.html" %}"#);
        assert_eq!(process("{% messages %}"), r#"{% include "message.html" %}"#);
        assert_eq!(process("{% csp %}"), r#"{% include "csp.html" %}"#);
        assert_eq!(
            process("{% form.contact.email %}"),
            "{{ contact | form(field='email') }}"
        );
        assert_eq!(process("{% form.contact %}"), "{{ contact | form }}");
        assert_eq!(
            process("{{ form_fields.html }}"),
            "{{ form_fields.html | safe }}"
        );
    }

    /// A development configuration whose template folder holds `files`; the
    /// folder is returned to be removed.
    fn config_with(
        files: &[(&str, &str)],
        timezone: &str,
    ) -> (crate::config::RuniqueConfig, std::path::PathBuf) {
        let root = std::env::temp_dir().join(format!("rq_tpl_{}", uuid::Uuid::new_v4()));
        let templates = root.join("templates");
        std::fs::create_dir_all(&templates).unwrap();
        for (name, content) in files {
            std::fs::write(templates.join(name), content).unwrap();
        }
        let mut config = crate::config::RuniqueConfig {
            dev: true,
            timezone: timezone.to_string(),
            ..Default::default()
        };
        config.static_files.templates_dir = vec![templates.to_string_lossy().into_owned()];
        (config, root)
    }

    /// What a site whose time zone is `timezone` shows for `value`.
    fn displayed_in(timezone: &str, value: &str) -> String {
        let (config, root) = config_with(&[("page.html", "{{ value | display_time }}")], timezone);
        let tera = TemplateLoader::init(&config, Default::default()).unwrap();
        let mut context = tera::Context::new();
        context.insert("value", value);
        let page = tera.render("page.html", &context).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        page
    }

    // A zone other than UTC is registered: a date with its offset is shown at
    // the site's hour.
    #[test]
    fn a_site_zone_other_than_utc_is_applied_to_the_dates() {
        assert_eq!(
            displayed_in("Europe/Paris", "2026-11-06T14:58:32Z"),
            "2026-11-06 15:58:32"
        );
        assert_eq!(
            displayed_in("Asia/Tokyo", "2026-11-06T14:58:32Z"),
            "2026-11-06 23:58:32"
        );
    }

    // The other side: UTC (the default) registers nothing, and so does a zone
    // that can't be read; the offset of the date is not converted.
    #[test]
    fn utc_and_an_unknown_zone_leave_the_dates_as_stored() {
        for zone in ["UTC", "Not/AZone", ""] {
            assert_eq!(
                displayed_in(zone, "2026-11-06T14:58:32+02:00"),
                "2026-11-06 14:58:32",
                "zone {zone:?}"
            );
        }
    }

    /// The fields of the line `TEMPLATES_LOADED` writes, by name.
    fn loaded_counts(lines: &[&str]) -> Result<std::collections::HashMap<String, usize>, String> {
        let line = lines
            .iter()
            .find(|line| line.contains(" internal="))
            .ok_or_else(|| format!("no load line in {lines:?}"))?;
        Ok(line
            .split_whitespace()
            .filter_map(|token| token.split_once('='))
            .filter_map(|(name, count)| Some((name.to_string(), count.parse().ok()?)))
            .collect())
    }

    #[traced_test]
    #[test]
    #[serial_test::serial]
    fn the_load_log_counts_the_internal_and_the_user_templates() {
        use tracing::Level;

        use crate::{
            component,
            log::{RuniqueLog, log_init, reset_log_for_test},
            templates::constants::{
                AUTH_TEMPLATES, ERROR_CORPS, LOADED_ADMIN_TEMPLATES, SIMPLE_TEMPLATES,
            },
        };
        let internal = SIMPLE_TEMPLATES.len()
            + ERROR_CORPS.len()
            + component::all().count()
            + AUTH_TEMPLATES.len()
            + LOADED_ADMIN_TEMPLATES.len();

        reset_log_for_test();
        log_init(RuniqueLog::new().builder(|b| b.templates(Level::INFO)));
        // Three of the developer's: two pages and a feed, no more.
        let (config, root) = config_with(
            &[("a.html", "a"), ("b.html", "b"), ("feed.xml", "<feed/>")],
            "UTC",
        );
        TemplateLoader::init(&config, Default::default()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        logs_assert(|lines| {
            let counts = loaded_counts(lines)?;
            let seen = (counts["internal"], counts["user"], counts["total"]);
            if seen == (internal, 3, internal + 3) {
                Ok(())
            } else {
                Err(format!(
                    "{seen:?}, expected {:?}",
                    (internal, 3, internal + 3)
                ))
            }
        });
        reset_log_for_test();
    }

    // The other side: none of the developer's, so the total is Runique's own.
    #[traced_test]
    #[test]
    #[serial_test::serial]
    fn without_a_template_of_the_developer_the_total_is_the_internal_count() {
        use tracing::Level;

        use crate::{
            component,
            log::{RuniqueLog, log_init, reset_log_for_test},
            templates::constants::{
                AUTH_TEMPLATES, ERROR_CORPS, LOADED_ADMIN_TEMPLATES, SIMPLE_TEMPLATES,
            },
        };
        let internal = SIMPLE_TEMPLATES.len()
            + ERROR_CORPS.len()
            + component::all().count()
            + AUTH_TEMPLATES.len()
            + LOADED_ADMIN_TEMPLATES.len();

        reset_log_for_test();
        log_init(RuniqueLog::new().builder(|b| b.templates(Level::INFO)));
        let (config, root) = config_with(&[], "UTC");
        TemplateLoader::init(&config, Default::default()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        logs_assert(|lines| {
            let counts = loaded_counts(lines)?;
            let seen = (counts["internal"], counts["user"], counts["total"]);
            if seen == (internal, 0, internal) {
                Ok(())
            } else {
                Err(format!("{seen:?}, expected {:?}", (internal, 0, internal)))
            }
        });
        reset_log_for_test();
    }

    #[test]
    fn link_passes_its_parameters_only_when_there_are_some() {
        assert_eq!(process(r#"{% link "home" %}"#), "{{ link(link='home') }}");
        assert_eq!(
            process(r#"{% link "post", id=post.id %}"#),
            "{{ link(link='post', id=post.id) }}"
        );
    }

    /// A tag written over several lines is rewritten on one: the lines after
    /// it keep their number, so a Tera error names the line of the file on disk.
    #[test]
    fn a_tag_over_several_lines_keeps_the_lines_after_it() {
        for src in [
            "{%\n form.f %}\nok\n{{ x }}",
            "{% form.f.name\n %}\nok\n{{ x }}",
            "{% link \"post\",\n id=1 %}\nok\n{{ x }}",
            "'{%\n static \"a.css\" %}'\nok\n{{ x }}",
            "{% media\n file %}\nok\n{{ x }}",
            "{{\n form_fields.html }}\nok\n{{ x }}",
        ] {
            let out = process(src);
            assert_ne!(out, src, "{src:?} is rewritten");
            assert_eq!(
                out.lines().count(),
                src.lines().count(),
                "{src:?} → {out:?}"
            );
            assert_eq!(out.lines().nth(3), Some("{{ x }}"), "{src:?} → {out:?}");
        }
    }

    /// A tag on one line is rewritten as before: nothing is added to it.
    #[test]
    fn a_tag_on_one_line_gets_no_padding() {
        assert_eq!(process("{% form.f %}"), "{{ f | form }}");
        assert_eq!(
            process(r#"{% link "post", id=1 %}"#),
            "{{ link(link='post', id=1) }}"
        );
    }

    /// The lines go inside the rewritten tag, before its closing delimiter.
    #[test]
    fn the_missing_lines_go_inside_the_closing_delimiter() {
        assert_eq!(process("{%\n form.f %}"), "{{ f | form \n}}");
        assert_eq!(
            process("{% dev_block \"list_table\"\n %}"),
            "{% include \"admin/blocks/list/table.html\" \n%}"
        );
    }

    /// A replaced block is written by Runique (`assemble::dispatch_of`), on one
    /// line: a marker over several keeps the lines after it.
    #[test]
    fn a_replaced_block_over_several_lines_keeps_the_lines_after_it() {
        let block = super::BlockDispatch {
            name: "list_table".to_string(),
            content: r#"{% if resource.key == "a" %}{% include "a.html" %}{% else %}{% include "b.html" %}{% endif %}"#
                .to_string(),
        };
        let src = "{% dev_block \"list_table\"\n %}\nok";
        let out = TemplateLoader::process_content(
            src.to_string(),
            &super::Integrity::default(),
            std::slice::from_ref(&block),
        );
        assert_eq!(
            out,
            format!(
                "{}\nok",
                block.content.replace("{% endif %}", "{% endif \n%}")
            )
        );
    }

    /// The padding renders nothing: the page is the same as with the tag on
    /// one line.
    #[test]
    fn the_padding_writes_nothing_in_the_page() {
        let out = process("<p>{{\n form_fields.html }}</p>");
        let mut context = tera::Context::new();
        context.insert("form_fields", &serde_json::json!({ "html": "<b>x</b>" }));
        let html = tera::Tera::one_off(&out, &context, true).unwrap();
        assert_eq!(html, "<p><b>x</b></p>");
    }

    /// A comment the developer wrote around a tag over several lines stays
    /// closed where he closed it: nothing he commented out reaches the page.
    #[test]
    fn the_padding_keeps_a_dev_comment_closed() {
        for src in [
            "{#\n{% link \"post\",\n id=1 %}\n<p>hidden</p>\n#}after",
            "{#\n{{\n form_fields.html }}\n<p>hidden</p>\n#}after",
            "{#\n{%\n form.f %}\n<p>hidden</p>\n#}after",
            "{#\n'{%\n static \"a.css\" %}'\n<p>hidden</p>\n#}after",
        ] {
            let out = process(src);
            assert_eq!(
                out.lines().count(),
                src.lines().count(),
                "{src:?} → {out:?}"
            );
            let html = tera::Tera::one_off(&out, &tera::Context::new(), true).unwrap();
            assert_eq!(html, "after", "{src:?} → {out:?}");
        }
    }

    /// In a `{% raw %}` block no comment marker shows: only the newlines the
    /// tag already had.
    #[test]
    fn the_padding_adds_no_marker_in_a_raw_block() {
        let out = process("{% raw %}{%\n form.f %}{% endraw %}");
        let html = tera::Tera::one_off(&out, &tera::Context::new(), true).unwrap();
        assert!(!html.contains("{#"), "{html:?}");
        assert_eq!(html, "{{ f | form \n}}");
    }
}
