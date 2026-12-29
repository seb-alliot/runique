use serde_json::{Value, json};

use super::{detail_fields, readable_in_order};
use crate::{
    admin::builder::model_admin::ModelAdmin, auth::gate::test_support::fixtures::note::Entity,
};

#[test]
fn the_order_is_the_declared_one_not_the_rows() {
    let entry = json!({ "b": 1, "a": 2, "c": 3 });
    assert_eq!(
        readable_in_order(vec!["c", "a", "b"], &entry),
        ["c", "a", "b"]
    );
}

#[test]
fn a_column_out_of_the_row_is_left_out() {
    let entry = json!({ "a": 1, "empty": null });
    assert_eq!(
        readable_in_order(vec!["hidden", "empty", "a"], &entry),
        ["empty", "a"]
    );
}

/// Its value stays out of the sheet, not only out of the HTML; the key
/// has its own line.
#[test]
fn the_sheet_holds_no_password_and_no_key() {
    let model = ModelAdmin::<Entity>::new();
    let entry = json!({ "id": 1, "owner_id": 2, "password": "hash" });
    let fields = detail_fields(&model, &entry, &["id", "owner_id", "password"]);
    let seen: Vec<(&str, &str, &Value, bool)> = fields
        .iter()
        .map(|f| (f.key, f.label.as_str(), &f.value, f.secret))
        .collect();
    assert_eq!(
        seen,
        [
            ("owner_id", "Owner id", &json!(2), false),
            ("password", "Password", &Value::Null, true),
        ]
    );
}
