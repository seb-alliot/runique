//! What the database already applied: the migrations `seaql_migrations`
//! records. The status of each migration is made of it (`migration_status`).
use anyhow::Result;
use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder};
use sea_orm_migration::{SchemaManager, seaql_migrations};

/// The migrations `seaql_migrations` records, oldest first. Empty when the
/// table doesn't exist: nothing was ever applied to this database.
pub async fn read(db: &DatabaseConnection) -> Result<Vec<String>> {
    if !SchemaManager::new(db).has_table("seaql_migrations").await? {
        return Ok(Vec::new());
    }
    let rows = seaql_migrations::Entity::find()
        .order_by_asc(seaql_migrations::Column::Version)
        .all(db)
        .await?;
    Ok(rows.into_iter().map(|row| row.version).collect())
}

#[cfg(all(test, feature = "sqlite"))]
mod tests {
    use std::fs;

    use runique_i18n::tf;
    use sea_orm::{ActiveModelTrait, ConnectionTrait, Database, DbBackend, Schema, Set};

    use super::*;
    use crate::{
        atomic::tests::TempDir,
        auth::migrations_table::FRAMEWORK_MIGRATION_NAMES,
        master::{BuilderMaster, Command, Paths},
        migration::initial_lib,
    };

    const OWN: &str = "m20260101_000000_create_notes_table";

    /// A database whose `seaql_migrations` records `versions`.
    async fn database(url: &str, versions: &[&str]) -> DatabaseConnection {
        let db = Database::connect(url).await.unwrap();
        let table =
            Schema::new(DbBackend::Sqlite).create_table_from_entity(seaql_migrations::Entity);
        db.execute(&table).await.unwrap();
        for version in versions {
            seaql_migrations::ActiveModel {
                version: Set(version.to_string()),
                applied_at: Set(0),
            }
            .insert(&db)
            .await
            .unwrap();
        }
        db
    }

    /// A `migration/src` with the framework's `lib.rs`, plus `OWN` when asked.
    fn migrations_src(dir: &TempDir, with_own: bool) -> String {
        let src = dir.join("src");
        fs::create_dir_all(&src).unwrap();
        let mut lib = initial_lib();
        if with_own {
            lib = format!("mod {OWN};\n{lib}");
        }
        fs::write(src.join("lib.rs"), lib).unwrap();
        src.to_str().unwrap().to_string()
    }

    #[tokio::test]
    async fn a_database_without_the_table_has_applied_nothing() {
        let db = Database::connect("sqlite::memory:").await.unwrap();
        assert!(read(&db).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn the_recorded_migrations_are_read_oldest_first() {
        let db = database("sqlite::memory:", &[OWN, FRAMEWORK_MIGRATION_NAMES[0]]).await;
        assert_eq!(
            read(&db).await.unwrap(),
            [FRAMEWORK_MIGRATION_NAMES[0], OWN]
        );
    }

    // The whole command: the refusal comes before anything is written.
    #[tokio::test]
    async fn the_command_refuses_an_unknown_applied_migration_and_writes_nothing() {
        let (project, base) = (TempDir::new(), TempDir::new());
        let path = migrations_src(&project, false);
        // The crate `runique new` writes: the master refuses a project without.
        fs::write(
            project.join("Cargo.toml"),
            "[package]\nname = \"migration\"\n",
        )
        .unwrap();
        let entities = project.join("entities");
        fs::create_dir_all(&entities).unwrap();
        // Through the connection rule: it encodes a Windows path, which
        // SeaORM reads in no other form.
        let raw = format!("sqlite://{}?mode=rwc", base.join("base.sqlite").display());
        let url = crate::db::DatabaseConfig::from_url(raw)
            .unwrap()
            .build()
            .url;
        drop(database(&url, &[OWN]).await);
        let on_disk = project.entries();

        let get = |key: &str| (key == "DATABASE_URL").then(|| url.clone());
        // A project compiled for SQLite, as cargo describes it.
        let metadata = || {
            Ok(serde_json::json!({
                "packages": [
                    { "name": "runique", "id": "runique 4.1.0" },
                    { "name": "migration", "dependencies": [{ "name": "runique", "features": ["sqlite"] }] },
                ],
                "resolve": { "nodes": [{ "id": "runique 4.1.0", "features": ["sqlite"] }] },
            })
            .to_string())
        };
        let error = BuilderMaster::new()
            .env(get)
            .cargo(metadata)
            .execute(
                Command::MakeMigrations { force: false },
                Some(Paths {
                    entities: entities.to_str().unwrap().to_string(),
                    migrations: path.clone(),
                }),
            )
            .await
            .unwrap_err();

        assert_eq!(
            error.to_string(),
            tf(
                runique_i18n::keys::cli::makemigrations::error::APPLIED_UNKNOWN,
                &[OWN]
            )
        );
        assert_eq!(project.entries(), on_disk);
    }
}
