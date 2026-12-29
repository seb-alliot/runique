use super::admin_reset_page;
use crate::{
    admin::AdminStaging,
    auth::{PasswordResetConfig, PasswordResetStaging},
};

fn site_reset(route: &str) -> PasswordResetStaging {
    PasswordResetStaging {
        config: PasswordResetConfig::default().reset_route(route),
    }
}

fn admin(enabled: bool) -> AdminStaging {
    if enabled {
        AdminStaging::new().enable()
    } else {
        AdminStaging::new()
    }
}

fn link_route(admin: &AdminStaging) -> Option<String> {
    admin
        .config
        .reset_link
        .as_ref()
        .map(|link| link.reset_route.clone())
}

#[test]
fn an_enabled_admin_without_a_site_reset_gets_the_default_page() {
    let mut admin = admin(true);
    let page = admin_reset_page(&mut admin, None);
    let default = PasswordResetConfig::default().reset_route;
    assert_eq!(page.map(|config| config.reset_route), Some(default.clone()));
    assert_eq!(link_route(&admin), Some(default));
}

#[test]
fn a_disabled_admin_without_a_site_reset_gets_nothing() {
    let mut admin = admin(false);
    assert!(admin_reset_page(&mut admin, None).is_none());
    assert_eq!(link_route(&admin), None);
}

#[test]
fn an_enabled_admin_leaves_the_page_to_the_site_reset() {
    let mut admin = admin(true);
    let site = site_reset("/custom-reset");
    assert!(admin_reset_page(&mut admin, Some(&site)).is_none());
    assert_eq!(link_route(&admin).as_deref(), Some("/custom-reset"));
}

#[test]
fn a_disabled_admin_still_points_its_links_at_the_site_reset() {
    let mut admin = admin(false);
    let site = site_reset("/custom-reset");
    assert!(admin_reset_page(&mut admin, Some(&site)).is_none());
    assert_eq!(link_route(&admin).as_deref(), Some("/custom-reset"));
}
