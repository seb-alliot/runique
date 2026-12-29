use super::AdminStaging;

#[test]
fn a_disabled_admin_is_ready_with_or_without_a_prefix() {
    for path in ["", "/admin"] {
        let admin = AdminStaging::new().path(path);
        assert!(!admin.enabled);
        assert!(admin.is_ready(), "{path:?}");
    }
}

#[test]
fn an_enabled_admin_is_ready_only_with_a_prefix() {
    assert!(!AdminStaging::new().enable().path("").is_ready());
    assert!(AdminStaging::new().enable().path("/admin").is_ready());
    assert!(AdminStaging::new().enable().path("/").is_ready());
}
