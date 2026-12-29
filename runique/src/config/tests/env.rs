use super::{debug_from, flag_from};

#[test]
fn flags_are_read_whatever_the_case() {
    for on in ["true", "True", "TRUE", "1", "yes", "On", " true "] {
        assert_eq!(flag_from(on), Some(true), "{on:?}");
    }
    for off in ["false", "False", "0", "no", "OFF"] {
        assert_eq!(flag_from(off), Some(false), "{off:?}");
    }
    for neither in ["", "treu", "prod", "2"] {
        assert_eq!(flag_from(neither), None, "{neither:?}");
    }
}

#[test]
fn only_dev_selects_development() {
    for on in ["dev", "DEV", "Dev", " dev ", "\tdev\n"] {
        assert!(super::dev_from(Some(on)), "{on:?} should select dev");
    }
    for off in [
        "prod",
        "PROD",
        "development",
        "dev2",
        "de v",
        "true",
        "1",
        "",
        "  ",
    ] {
        assert!(!super::dev_from(Some(off)), "{off:?} should stay prod");
    }
    assert!(!super::dev_from(None));
}

#[test]
fn only_dev_and_prod_are_known_environments() {
    for known in ["dev", "DEV", " dev ", "prod", "PROD", "Prod", " prod\t"] {
        assert!(super::runique_env_is_known(known), "{known:?}");
    }
    for unknown in [
        "",
        " ",
        "development",
        "production",
        "staging",
        "true",
        "dev prod",
        "devs",
    ] {
        assert!(!super::runique_env_is_known(unknown), "{unknown:?}");
    }
}

#[test]
fn debug_values_are_read_whatever_the_case() {
    for on in ["true", "True", "TRUE", "1", "yes", "On", " true "] {
        assert!(debug_from(Some(on)), "{on:?} should turn debug on");
    }
    for off in ["false", "False", "0", "no", "", "prod"] {
        assert!(!debug_from(Some(off)), "{off:?} should leave debug off");
    }
    assert!(!debug_from(None));
}

/// The `?v=` token hashes every `.css` and `.js` under the static folder,
/// in name order, and nothing else. Written from cargo-mutants survivors
/// (2026-10-08): env.rs:82, 88, 107 (the asset version behind the SRI bug).
#[test]
fn the_asset_token_hashes_css_and_js_only() {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let dir = std::env::temp_dir().join(format!("rq_token_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(dir.join("css")).unwrap();
    std::fs::write(dir.join("css/a.css"), "body{}").unwrap();
    std::fs::write(dir.join("app.js"), "go()").unwrap();
    std::fs::write(dir.join("logo.svg"), "<svg/>").unwrap();

    let mut expected = DefaultHasher::new();
    // walkdir, sorted by name: app.js, css/a.css (logo.svg is skipped).
    "go()".to_string().hash(&mut expected);
    "body{}".to_string().hash(&mut expected);
    let token = crate::config::asset_token::hash_static_files(dir.to_str().unwrap());

    std::fs::write(dir.join("logo.svg"), "<svg changed/>").unwrap();
    let same = crate::config::asset_token::hash_static_files(dir.to_str().unwrap());
    let empty = crate::test_support::test_dir("rq_token_none");
    std::fs::write(empty.join("logo.svg"), "<svg/>").unwrap();
    let none = crate::config::asset_token::hash_static_files(empty.to_str().unwrap());
    let _ = (
        std::fs::remove_dir_all(&dir),
        std::fs::remove_dir_all(&empty),
    );

    assert_eq!(token, Some(format!("{:08x}", expected.finish())));
    assert_eq!(same, token, "an image change doesn't move the token");
    assert_eq!(none, None, "no stylesheet or script: no token");
}

#[test]
fn the_asset_token_follows_every_folder() {
    let root = std::env::temp_dir().join(format!("rq_token_{}", uuid::Uuid::new_v4()));
    let (project, framework) = (root.join("project"), root.join("framework"));
    std::fs::create_dir_all(&project).unwrap();
    std::fs::create_dir_all(&framework).unwrap();
    std::fs::write(project.join("site.css"), "a{}").unwrap();
    std::fs::write(framework.join("admin.css"), "b{}").unwrap();
    let (p, f) = (project.to_str().unwrap(), framework.to_str().unwrap());

    let before = crate::config::asset_token::asset_token(&[p, f]);
    std::fs::write(framework.join("admin.css"), "b{color:red}").unwrap();
    let framework_changed = crate::config::asset_token::asset_token(&[p, f]);
    std::fs::write(project.join("site.css"), "a{color:red}").unwrap();
    let project_changed = crate::config::asset_token::asset_token(&[p, f]);
    let one_missing = crate::config::asset_token::asset_token(&[p, "/rq_no_such_folder"]);
    let none = crate::config::asset_token::asset_token(&["/rq_no_such_folder"]);
    let _ = std::fs::remove_dir_all(&root);

    assert_ne!(framework_changed, before, "Runique's own file moves it");
    assert_ne!(project_changed, framework_changed, "the project's too");
    assert!(!one_missing.is_empty(), "a folder missing leaves the other");
    assert_eq!(none, "1000", "no folder: the fallback");
}

#[test]
fn css_token_is_the_cached_hash() {
    let token = crate::config::asset_token::css_token();
    assert!(
        !token.is_empty() && token.chars().all(|c| c.is_ascii_hexdigit()),
        "{token}"
    );
    assert_eq!(
        crate::config::asset_token::css_token(),
        token,
        "computed once"
    );
}
