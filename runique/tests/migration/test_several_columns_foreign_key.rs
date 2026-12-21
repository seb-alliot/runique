//! `belongs_to: … via (a, b) to (c, d)`: the relation and the schema join on
//! each pair of columns, and the database holds the rows to it.
mod member {
    use runique::prelude::*;

    model! {
        Member,
        table: "pair_members",
        columns: camelCase,
        pk: id => i32,
        {
            guild_id: text [required],
            user_id: text [required],
        },
        meta: {
            unique_together: [(guild_id, user_id)],
        }
    }
}

mod battle {
    use runique::prelude::*;

    model! {
        Battle,
        table: "pair_battles",
        columns: camelCase,
        pk: id => i32,
        {
            guild_id: text [required],
            player_id: text [required],
        },
        relations: {
            belongs_to: member via (guild_id, player_id) to (guild_id, user_id) [cascade, cascade] as "pair_battles_fkey",
        }
    }
}

/// Known by two fields together, without an `id`.
mod day {
    use runique::prelude::*;

    model! {
        Day,
        table: "pair_days",
        pk: (guild_id, number),
        {
            guild_id: text [required],
            number: int [required],
        }
    }
}

mod note {
    use runique::prelude::*;

    model! {
        Note,
        table: "pair_notes",
        pk: id => i32,
        {
            guild: text [required],
            day: int [nullable],
        },
        relations: {
            belongs_to: day via (guild, day) to (guild_id, number) [cascade],
        }
    }
}

use runique::sea_orm::{
    ActiveModelTrait, ConnectionTrait, DatabaseBackend, DatabaseConnection, EntityTrait, Identity,
    ModelTrait, PaginatorTrait, RelationTrait, Schema, Set,
    sea_query::{Alias, ForeignKeyAction, Index},
};

use crate::helpers::db;

fn columns(identity: &Identity) -> Vec<String> {
    identity.iter().map(|column| column.to_string()).collect()
}

#[test]
fn the_relation_joins_each_column_with_its_own() {
    let rel = battle::Relation::GuildIdPlayerId.def();
    assert_eq!(columns(&rel.from_col), ["guildId", "playerId"]);
    assert_eq!(columns(&rel.to_col), ["guildId", "userId"]);
    assert!(matches!(rel.on_delete, Some(ForeignKeyAction::Cascade)));
    assert_eq!(rel.fk_name.as_deref(), Some("pair_battles_fkey"));
    assert_eq!(battle::BELONGS_TO, [("guild_id, player_id", "member")]);
}

#[test]
fn the_schema_names_the_field_of_each_side() {
    let schema = battle::schema();
    let key = &schema.foreign_keys[0];
    assert_eq!(key.to_table, "pair_members");
    assert!(
        key.columns()
            .eq([("guild_id", "guild_id"), ("player_id", "user_id")])
    );
    assert_eq!(key.name.as_deref(), Some("pair_battles_fkey"));
}

async fn create<E: EntityTrait>(db: &DatabaseConnection, entity: E) {
    db.execute(&Schema::new(DatabaseBackend::Sqlite).create_table_from_entity(entity))
        .await
        .unwrap();
}

#[tokio::test]
async fn the_database_takes_no_row_of_a_pair_that_is_not_there() {
    let db = db::fresh_db().await;
    create(&db, member::Entity).await;
    db.execute(
        &Index::create()
            .name("pair_members_key")
            .table(Alias::new("pair_members"))
            .col(Alias::new("guildId"))
            .col(Alias::new("userId"))
            .unique()
            .to_owned(),
    )
    .await
    .unwrap();
    create(&db, battle::Entity).await;

    let mut members = Vec::new();
    for (guild, user) in [("g1", "u1"), ("g2", "u2")] {
        let member = member::ActiveModel {
            guild_id: Set(guild.into()),
            user_id: Set(user.into()),
            ..Default::default()
        };
        members.push(member.insert(&db).await.unwrap());
    }
    let battle = |guild: &str, player: &str| battle::ActiveModel {
        guild_id: Set(guild.into()),
        player_id: Set(player.into()),
        ..Default::default()
    };
    let fought = battle("g1", "u1").insert(&db).await.unwrap();
    // Both are there, not together.
    assert!(battle("g1", "u2").insert(&db).await.is_err());

    let player = fought.find_related(member::Entity).one(&db).await.unwrap();
    assert_eq!(player.as_ref(), Some(&members[0]));
    members.remove(0).delete(&db).await.unwrap();
    assert_eq!(battle::Entity::find().count(&db).await.unwrap(), 0);
}

#[tokio::test]
async fn a_primary_key_of_several_fields_is_referred_to() {
    let rel = note::Relation::GuildDay.def();
    assert_eq!(columns(&rel.to_col), ["guild_id", "number"]);

    let db = db::fresh_db().await;
    create(&db, day::Entity).await;
    create(&db, note::Entity).await;
    let day = day::ActiveModel {
        guild_id: Set("g1".into()),
        number: Set(1),
    };
    let day = day.insert(&db).await.unwrap();
    let note = |number: Option<i32>| note::ActiveModel {
        guild: Set("g1".into()),
        day: Set(number),
        ..Default::default()
    };
    let written = note(Some(1)).insert(&db).await.unwrap();
    assert!(note(Some(2)).insert(&db).await.is_err());
    // A key with a column left empty points nowhere.
    note(None).insert(&db).await.unwrap();
    let found = written.find_related(day::Entity).one(&db).await.unwrap();
    assert_eq!(found, Some(day));
}
