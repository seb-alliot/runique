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
