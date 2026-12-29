use std::sync::Arc;

use serial_test::serial;
use tracing::Level;
use tracing_test::traced_test;

use super::log_url_registry;
use crate::{
    aliases::AEngine,
    config::RuniqueConfig,
    engine::RuniqueEngine,
    log::{RuniqueLog, log_init, reset_log_for_test},
    router::register_name_url,
    translation::t,
};

async fn engine() -> AEngine {
    let db = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    Arc::new(RuniqueEngine::new(
        RuniqueConfig::default(),
        tera::Tera::default(),
        db,
    ))
}

fn named_urls(engine: &AEngine) -> usize {
    register_name_url(engine, "home", "/");
    register_name_url(engine, "about", "/about");
    engine.url_registry.read().unwrap().len()
}

#[tokio::test]
#[serial]
#[traced_test]
async fn the_url_count_is_traced_on_the_routes_channel() {
    let engine = engine().await;
    let count = named_urls(&engine);
    reset_log_for_test();
    log_init(RuniqueLog::new().builder(|b| b.routes(Level::INFO)));
    log_url_registry(&engine);
    reset_log_for_test();
    assert!(count >= 2);
    assert!(logs_contain(&t(
        runique_i18n::keys::framework::build::log::URL_REGISTRY
    )));
    assert!(logs_contain(&format!("routes={count}")));
}

#[tokio::test]
#[serial]
#[traced_test]
async fn the_url_count_is_not_traced_when_the_channel_is_off() {
    let engine = engine().await;
    named_urls(&engine);
    reset_log_for_test();
    log_init(RuniqueLog::new());
    log_url_registry(&engine);
    reset_log_for_test();
    assert!(!logs_contain(&t(
        runique_i18n::keys::framework::build::log::URL_REGISTRY
    )));
}

#[cfg(feature = "admin")]
mod prune {
    use runique_i18n::keys::framework::build::log::{
        ORPHAN_GROUP_RIGHTS_PRUNED_BOOT, PRUNE_FAILED,
    };
    use sea_orm::{ActiveModelTrait, ConnectionTrait, EntityTrait, Schema, Set};

    use super::*;
    use crate::{
        admin::AdminStaging,
        admin::builder::model_admin::ModelAdmin,
        app::builder::routes::drop_unregistered_rights,
        auth::{gate::test_support::fixtures::note, permissions::group_rights},
    };

    /// An engine whose `eihwaz_groupes_droits` holds one row per key, or
    /// has no such table at all.
    async fn engine_with_rights(keys: &[&str], table: bool) -> AEngine {
        let engine = engine().await;
        if table {
            let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
            for table in [
                schema.create_table_from_entity(crate::auth::user::Entity),
                schema.create_table_from_entity(crate::auth::permissions::group::Entity),
                schema.create_table_from_entity(group_rights::Entity),
            ] {
                engine.db.execute(&table).await.unwrap();
            }
        }
        for key in keys {
            group_rights::ActiveModel {
                resource_key: Set((*key).to_string()),
                colonne: Set(String::new()),
                can_create: Set(false),
                can_read: Set(true),
                can_read_own: Set(false),
                can_update: Set(false),
                can_update_own: Set(false),
                can_delete: Set(false),
                can_delete_own: Set(false),
                ..Default::default()
            }
            .insert(&engine.db)
            .await
            .unwrap();
        }
        engine
    }

    async fn kept(engine: &AEngine) -> Vec<String> {
        let mut keys: Vec<String> = group_rights::Entity::find()
            .all(&engine.db)
            .await
            .unwrap()
            .into_iter()
            .map(|row| row.resource_key)
            .collect();
        keys.sort();
        keys
    }

    fn with_notes() -> AdminStaging {
        AdminStaging::new().site(|site| site.register(ModelAdmin::<note::Entity>::new()))
    }

    fn registry_channel(level: Option<Level>) {
        reset_log_for_test();
        log_init(match level {
            Some(level) => RuniqueLog::new().builder(|b| b.registry(level)),
            None => RuniqueLog::new(),
        });
    }

    #[tokio::test]
    #[serial]
    #[traced_test]
    async fn a_pruned_right_is_traced_with_its_count() {
        let engine = engine_with_rights(&["notes", "ghost"], true).await;
        registry_channel(Some(Level::INFO));
        drop_unregistered_rights(&engine, &with_notes()).await;
        reset_log_for_test();
        assert_eq!(kept(&engine).await, ["notes"]);
        assert!(logs_contain(&t(ORPHAN_GROUP_RIGHTS_PRUNED_BOOT)));
        assert!(logs_contain("pruned=1"));
        assert!(!logs_contain(&t(PRUNE_FAILED)));
    }

    #[tokio::test]
    #[serial]
    #[traced_test]
    async fn nothing_to_prune_traces_nothing() {
        let engine = engine_with_rights(&["notes"], true).await;
        registry_channel(Some(Level::INFO));
        drop_unregistered_rights(&engine, &with_notes()).await;
        reset_log_for_test();
        assert_eq!(kept(&engine).await, ["notes"]);
        assert!(!logs_contain(&t(ORPHAN_GROUP_RIGHTS_PRUNED_BOOT)));
        assert!(!logs_contain("pruned="));
        assert!(!logs_contain(&t(PRUNE_FAILED)));
    }

    #[tokio::test]
    #[serial]
    #[traced_test]
    async fn a_pruned_right_is_deleted_even_with_the_channel_off() {
        let engine = engine_with_rights(&["notes", "ghost"], true).await;
        registry_channel(None);
        drop_unregistered_rights(&engine, &with_notes()).await;
        reset_log_for_test();
        assert_eq!(kept(&engine).await, ["notes"]);
        assert!(!logs_contain(&t(ORPHAN_GROUP_RIGHTS_PRUNED_BOOT)));
    }

    #[tokio::test]
    #[serial]
    #[traced_test]
    async fn a_failed_prune_is_warned_whatever_the_channel() {
        let engine = engine_with_rights(&[], false).await;
        registry_channel(None);
        drop_unregistered_rights(&engine, &with_notes()).await;
        reset_log_for_test();
        assert!(logs_contain(&t(PRUNE_FAILED)));
        assert!(!logs_contain(&t(ORPHAN_GROUP_RIGHTS_PRUNED_BOOT)));
    }
}
