use tracing_test::traced_test;

use super::TemplateLoader;
use crate::aliases::StrMap;

fn process(src: &str) -> String {
    TemplateLoader::process_content(src.to_string(), &super::Integrity::default())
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
    );
    assert!(!out.contains("integrity"), "{out}");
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

/// `templates.load` says the same line as `builder.templates`, once.
#[traced_test]
#[test]
#[serial_test::serial]
fn the_load_is_said_on_the_templates_channel_too() {
    use tracing::Level;

    use crate::log::{RuniqueLog, log_init, reset_log_for_test};
    reset_log_for_test();
    log_init(RuniqueLog::new().templates(|t| t.load(Level::INFO)));
    let (config, root) = config_with(&[("a.html", "a")], "UTC");
    let loaded = TemplateLoader::init(&config, Default::default());
    reset_log_for_test();
    let _ = std::fs::remove_dir_all(&root);
    assert!(loaded.is_ok());
    assert!(logs_contain(&crate::translation::t(
        runique_i18n::keys::framework::build::log::TEMPLATES_LOADED
    )));
    assert!(logs_contain("user=1"));
}
