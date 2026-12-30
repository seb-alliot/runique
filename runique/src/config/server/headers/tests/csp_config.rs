use super::*;

#[test]
fn same_item_opposite_values_is_a_conflict() {
    let csp = CspConfig::default().strict(|t| t.images(|i| i.data(true).data(false)));
    assert_eq!(csp.conflicts, vec!["images.data".to_string()]);
}

#[test]
fn a_contradiction_split_over_two_calls_is_caught() {
    let csp = CspConfig::default()
        .strict(|t| t.styles(|s| s.external(true)).styles(|s| s.external(false)));
    assert_eq!(csp.conflicts, vec!["styles.external".to_string()]);
}

#[test]
fn same_item_same_value_twice_is_no_conflict() {
    let csp = CspConfig::default().strict(|t| t.images(|i| i.data(true).data(true)));
    assert!(csp.conflicts.is_empty());
}

#[test]
fn an_item_overrides_the_preset_and_keeps_the_rest() {
    // Permissive img-src is ['self', data:, https:]; data(false) drops data:,
    // 'self' and https: stay.
    let csp = CspConfig::default().permissive(|t| t.images(|i| i.data(false)));
    assert_eq!(
        csp.get_policy().img_src,
        vec!["'self'".to_string(), "https:".to_string()]
    );
}

#[test]
fn none_posture_is_disabled() {
    assert!(!CspConfig::default().none().get_policy().enabled);
}

#[test]
fn framing_tracks_its_two_items_apart() {
    let csp = CspConfig::default().strict(|t| t.framing(|f| f.embed(true).embedded_by(true)));
    assert_eq!(csp.conflicts, Vec::<String>::new());
    assert_eq!(csp.get_policy().frame_src, vec!["'self'".to_string()]);
    assert_eq!(csp.get_policy().frame_ancestors, vec!["'self'".to_string()]);
}

#[test]
fn emptying_frame_ancestors_floors_to_none() {
    // Permissive frame-ancestors is ['self']; embedded_by(false) empties it,
    // and a no-fallback directive must not render absent.
    let csp = CspConfig::default().permissive(|t| t.framing(|f| f.embedded_by(false)));
    assert_eq!(csp.get_policy().frame_ancestors, vec!["'none'".to_string()]);
}

#[test]
fn workers_and_manifest_are_configurable() {
    let csp = CspConfig::default().strict(|t| {
        t.workers(|w| w.allow(true).from("https://w.example"))
            .manifest(|m| m.allow(true))
    });
    assert!(csp.get_policy().worker_src.contains(&"'self'".to_string()));
    assert!(
        csp.get_policy()
            .worker_src
            .contains(&"https://w.example".to_string())
    );
    assert_eq!(csp.get_policy().manifest_src, vec!["'self'".to_string()]);
}

/// Each theme writes its own directive, and leaves the nine others as they were.
#[test]
fn a_theme_edits_its_directive_only() {
    const HOST: &str = "https://only.example";
    type Theme = fn(CspThemes) -> CspThemes;
    let themes: [(&str, Theme); 10] = [
        ("script-src", |t| t.scripts(|x| x.from(HOST))),
        ("style-src", |t| t.styles(|x| x.from(HOST))),
        ("img-src", |t| t.images(|x| x.from(HOST))),
        ("font-src", |t| t.fonts(|x| x.from(HOST))),
        ("media-src", |t| t.media(|x| x.from(HOST))),
        ("connect-src", |t| t.connections(|x| x.from(HOST))),
        ("form-action", |t| t.forms(|x| x.from(HOST))),
        ("object-src", |t| t.objects(|x| x.from(HOST))),
        ("worker-src", |t| t.workers(|x| x.from(HOST))),
        ("manifest-src", |t| t.manifest(|x| x.from(HOST))),
    ];
    let directives = |policy: &SecurityPolicy| {
        [
            ("script-src", policy.script_src.clone()),
            ("style-src", policy.style_src.clone()),
            ("img-src", policy.img_src.clone()),
            ("font-src", policy.font_src.clone()),
            ("media-src", policy.media_src.clone()),
            ("connect-src", policy.connect_src.clone()),
            ("form-action", policy.form_action.clone()),
            ("object-src", policy.object_src.clone()),
            ("worker-src", policy.worker_src.clone()),
            ("manifest-src", policy.manifest_src.clone()),
        ]
    };
    let preset = directives(&SecurityPolicy::strict());
    for (edited, theme) in themes {
        let csp = CspConfig::default().strict(theme);
        for ((name, before), (_, after)) in preset.iter().zip(directives(csp.get_policy())) {
            if *name == edited {
                assert!(after.contains(&HOST.to_string()), "{edited}: {after:?}");
            } else {
                assert_eq!(*before, after, "{edited} changed {name}");
            }
        }
    }
}
