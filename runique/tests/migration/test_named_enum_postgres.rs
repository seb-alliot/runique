//! `as "Name"` and `array(Enum)` on a real PostgreSQL: a type whose name has
//! upper case, shared by two models, alone in a column and in an array, then
//! given a value and relieved of one.
//!
//! Needs `docker compose up -d` and `DATABASE_URL_PG` in `.env.test`; without
//! it, the test returns early.
use runique::sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait, QueryFilter,
    Set,
};
use runique_cli::migration::runtime::{
    add_enum_value, create_enum_type, drop_enum_type, merge_enum_value,
};
use sea_orm_migration::SchemaManager;
use sea_query::{
    Alias, ColumnDef, ColumnType, IntoIden, RcOrArc, Table, extension::postgres::Type,
};
use serial_test::serial;

use crate::helpers::db_postgres;

mod rule {
    use runique::prelude::*;

    model! {
        Rule,
        table: "rq_named_rules",
        pk: id => i32,
        enums: { Sanction as "RqSanction": [Ban = "BAN", Kick = "KICK", Warn = "WARN"] },
        {
            actions: array(Sanction) [nullable, default: ["BAN"]],
        }
    }
}

mod member {
    use runique::prelude::*;

    model! {
        Member,
        table: "rq_named_members",
        pk: id => i32,
        enums: { Sanction as "RqSanction": [Ban = "BAN", Kick = "KICK", Warn = "WARN"] },
        {
            last: choice [enum(Sanction), required],
        }
    }
}

/// The name as a migration writes it.
const TYPE: &str = "\"RqSanction\"";
const TABLES: [&str; 2] = ["rq_named_rules", "rq_named_members"];

async fn clean(db: &DatabaseConnection) {
    for table in TABLES {
        let drop = Table::drop()
            .table(Alias::new(table))
            .if_exists()
            .to_owned();
        db.execute(&drop).await.unwrap();
    }
    let drop = Type::drop()
        .if_exists()
        .name(Alias::new("RqSanction"))
        .to_owned();
    db.execute(&drop).await.unwrap();
}

fn of_enum() -> ColumnType {
    ColumnType::Enum {
        name: Alias::new(TYPE).into_iden(),
        variants: Vec::new(),
    }
}

fn id() -> ColumnDef {
    ColumnDef::new(Alias::new("id"))
        .integer()
        .not_null()
        .auto_increment()
        .primary_key()
        .to_owned()
}

#[tokio::test]
#[serial]
async fn a_named_enum_is_shared_and_kept_in_arrays() {
    use member::Sanction as Last;
    use rule::Sanction::{Ban, Kick, Warn};

    let Some(db) = db_postgres::connect().await else {
        return;
    };
    clean(&db).await;
    let manager = SchemaManager::new(&db);
    create_enum_type(&manager, TYPE, &["BAN", "KICK"])
        .await
        .unwrap();
    // The definitions `makemigrations` writes for these fields.
    let mut actions = ColumnDef::new_with_type(
        Alias::new("actions"),
        ColumnType::Array(RcOrArc::new(of_enum())),
    );
    let mut last = ColumnDef::new_with_type(Alias::new("last"), of_enum());
    for (table, column) in [
        (TABLES[0], actions.null().default(r#"{"BAN"}"#)),
        (TABLES[1], last.not_null()),
    ] {
        db.execute(
            &Table::create()
                .table(Alias::new(table))
                .col(id())
                .col(column)
                .to_owned(),
        )
        .await
        .unwrap();
    }

    // Written, read and looked for by the two entities.
    let by_default = <rule::ActiveModel as Default>::default()
        .insert(&db)
        .await
        .unwrap();
    assert_eq!(by_default.actions, Some(vec![Ban]));
    let given = rule::ActiveModel {
        actions: Set(Some(vec![Kick, Ban])),
        ..Default::default()
    }
    .insert(&db)
    .await
    .unwrap();
    let member = member::ActiveModel {
        last: Set(Last::Kick),
        ..Default::default()
    }
    .insert(&db)
    .await
    .unwrap();
    let kicked = member::Entity::find()
        .filter(member::Column::Last.eq(Last::Kick))
        .all(&db)
        .await
        .unwrap();
    assert_eq!(kicked.len(), 1);
    let json = rule::Entity::find_by_id(given.id)
        .into_json()
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(json["actions"], serde_json::json!(["KICK", "BAN"]));

    // A value more: the type is replaced under both columns, and the default
    // of the array stays.
    add_enum_value(&manager, TYPE, "WARN").await.unwrap();
    let warned = rule::ActiveModel {
        actions: Set(Some(vec![Warn])),
        ..Default::default()
    }
    .insert(&db)
    .await
    .unwrap();
    assert_eq!(warned.actions, Some(vec![Warn]));
    let by_default = <rule::ActiveModel as Default>::default()
        .insert(&db)
        .await
        .unwrap();
    assert_eq!(by_default.actions, Some(vec![Ban]));

    // A value less: the rows take the other one, alone or in an array.
    merge_enum_value(&manager, TYPE, "KICK", "WARN", &[])
        .await
        .unwrap();
    let rule = rule::Entity::find_by_id(given.id)
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(rule.actions, Some(vec![Warn, Ban]));
    let member = member::Entity::find_by_id(member.id)
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(member.last, Last::Warn);

    // The type stays as long as a table uses it, in an array too.
    db.execute(&Table::drop().table(Alias::new(TABLES[1])).to_owned())
        .await
        .unwrap();
    drop_enum_type(&manager, TYPE).await.unwrap();
    assert!(
        rule::Entity::find_by_id(given.id)
            .one(&db)
            .await
            .unwrap()
            .is_some()
    );
    clean(&db).await;
}
