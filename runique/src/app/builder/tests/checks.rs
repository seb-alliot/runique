use crate::{app::builder::RuniqueAppBuilder, config::RuniqueConfig};

/// A builder whose database is set: every staging is ready.
fn ready() -> RuniqueAppBuilder {
    let builder = RuniqueAppBuilder::new(RuniqueConfig::default());
    #[cfg(feature = "orm")]
    let builder = builder.core(|core| {
        core.with_database_config(
            crate::db::DatabaseConfig::from_url("sqlite://unused.db")
                .unwrap()
                .build(),
        )
    });
    builder
}

#[test]
fn a_builder_with_everything_set_is_ready() {
    assert!(ready().all_ready());
    assert!(ready().admin_is_ready());
}

#[cfg(feature = "orm")]
#[test]
fn a_builder_without_database_is_not_ready() {
    let builder = RuniqueAppBuilder::new(RuniqueConfig::default());
    assert!(!builder.core.is_ready());
    assert!(builder.statics.is_ready());
    assert!(builder.admin_is_ready());
    assert!(!builder.all_ready());
}

#[cfg(feature = "admin")]
#[test]
fn a_disabled_admin_is_ready_whatever_its_prefix() {
    let mut builder = ready();
    builder.admin = builder.admin.path("");
    assert!(!builder.admin.enabled);
    assert!(builder.admin_is_ready());
    assert!(builder.all_ready());
}

#[cfg(feature = "admin")]
#[test]
fn an_enabled_admin_needs_a_prefix() {
    let with_prefix = ready().with_admin(|a| a.path("/admin"));
    assert!(with_prefix.admin_is_ready());
    assert!(with_prefix.all_ready());

    let without = ready().with_admin(|a| a.path(""));
    assert!(!without.admin_is_ready());
    assert!(!without.all_ready());
}

#[cfg(all(feature = "admin", feature = "orm"))]
#[test]
fn a_ready_admin_does_not_make_up_for_a_missing_database() {
    let builder = RuniqueAppBuilder::new(RuniqueConfig::default()).with_admin(|a| a.path("/admin"));
    assert!(builder.admin_is_ready());
    assert!(!builder.all_ready());
}

// Only compiled without the admin: the line that stands in for it.
#[cfg(not(feature = "admin"))]
#[test]
fn without_the_admin_it_is_always_ready() {
    assert!(ready().admin_is_ready());
}
