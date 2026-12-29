use super::*;

/// C2: `checked_data` is fail-closed: None as long as CSRF isn't validated,
/// even if `.data` (raw) contains fields.
#[test]
fn checked_data_gates_on_csrf_valid() {
    let mut data = StrMap::new();
    data.insert("field".to_string(), "value".to_string());

    let invalid = Prisme {
        data: data.clone(),
        csrf_valid: false,
        staging: None,
    };
    assert!(invalid.checked_data().is_none(), "CSRF KO → aucune donnée");
    assert!(
        !invalid.data.is_empty(),
        ".data reste peuplé en interne (pub(crate)) — seul l'accès externe est fermé"
    );

    let valid = Prisme {
        data,
        csrf_valid: true,
        staging: None,
    };
    assert!(valid.checked_data().is_some(), "CSRF OK → données dispo");
}
