use super::*;

// Every table right has its message, each its own, and it exists.
#[test]
fn each_table_right_has_its_own_message() {
    let mut seen = std::collections::HashSet::new();
    for right in Crud::ALL.map(Crud::name) {
        let key = table_right_label(right).unwrap_or_else(|| panic!("{right}: no message"));
        assert!(seen.insert(key), "{right} shares {key}");
        assert!(key.ends_with(&format!("right_{right}")), "{right}: {key}");
        assert_ne!(t(key), key, "{right}: no text for {key}");
    }
}

// A column has three rights; the others are the table's alone.
#[test]
fn a_column_has_three_rights_and_no_other() {
    for right in ["read", "create", "update"] {
        let key = column_right_label(right).unwrap_or_else(|| panic!("{right}: no message"));
        assert!(key.ends_with(&format!("col_{right}")), "{right}: {key}");
        assert_ne!(t(key), key, "{right}: no text for {key}");
        assert_ne!(Some(key), table_right_label(right), "{right}");
    }
    for right in ["delete", "read_own", "update_own", "delete_own"] {
        assert_eq!(column_right_label(right), None, "{right}");
    }
}

// A name that isn't a right has no message: the page shows the name,
// never a key.
#[test]
fn a_name_that_is_not_a_right_is_shown_as_it_is() {
    for wrong in ["", "Create", "create ", "right_create", "admin", "creat"] {
        assert_eq!(table_right_label(wrong), None, "{wrong:?}");
        assert_eq!(column_right_label(wrong), None, "{wrong:?}");
    }
    assert_eq!(right_text(None, "publish"), "publish");
    assert_eq!(
        right_text(table_right_label("create"), "create"),
        t(runique_i18n::keys::admin::rights::label::RIGHT_CREATE)
    );
}
