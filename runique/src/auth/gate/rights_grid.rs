//! An admin's own rights: the grid a dirigeant (or the superuser) ticks for
//! him, table by table and column by column. Never set from a form field of
//! the account: only this operation writes them.
use std::collections::BTreeMap;

use sea_orm::{
    ActiveModelTrait, ColumnTrait, DbErr, EntityTrait, QueryFilter, QuerySelect, Set,
    TransactionTrait,
};

use super::refusal::{Refusal, RefusalReason};
use crate::{
    auth::{
        constants::resource_key,
        current_user::CurrentUser,
        history::{ActionLog, log_action},
        permissions::{Permission, group, group_rights, group_rows_within, rank::Rang},
        user,
    },
    schema::pk::{Pk, copy_pk},
    utils::aliases::ADb,
};

/// The table rights of one row: create, read, read_own, update, update_own,
/// delete, delete_own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TableRights {
    pub create: bool,
    pub read: bool,
    pub read_own: bool,
    pub update: bool,
    pub update_own: bool,
    pub delete: bool,
    pub delete_own: bool,
}

impl TableRights {
    fn any(&self) -> bool {
        !self.names().is_empty()
    }

    /// The ticked rights, in the grid's order.
    fn names(&self) -> Vec<&'static str> {
        [
            (self.create, "create"),
            (self.read, "read"),
            (self.read_own, "read_own"),
            (self.update, "update"),
            (self.update_own, "update_own"),
            (self.delete, "delete"),
            (self.delete_own, "delete_own"),
        ]
        .into_iter()
        .filter_map(|(ticked, name)| ticked.then_some(name))
        .collect()
    }
}

/// What a column may: read, create, update.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ColumnGrant {
    pub column: String,
    pub read: bool,
    pub create: bool,
    pub update: bool,
}

/// One table of the grid.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TableGrant {
    pub resource_key: String,
    pub table: TableRights,
    pub columns: Vec<ColumnGrant>,
}

impl ColumnGrant {
    /// The ticked rights, in the grid's order.
    fn names(&self) -> Vec<&'static str> {
        [
            (self.read, "read"),
            (self.create, "create"),
            (self.update, "update"),
        ]
        .into_iter()
        .filter_map(|(ticked, name)| ticked.then_some(name))
        .collect()
    }
}

/// The grid as it is stored: a table's row, then its columns' rows.
pub(in crate::auth::gate) fn from_rows(rows: &[group_rights::Model]) -> Vec<TableGrant> {
    let mut tables: BTreeMap<&str, TableGrant> = Default::default();
    for row in rows {
        let table = tables
            .entry(row.resource_key.as_str())
            .or_insert_with(|| TableGrant {
                resource_key: row.resource_key.clone(),
                ..Default::default()
            });
        if row.colonne.is_empty() {
            table.table = TableRights {
                create: row.can_create,
                read: row.can_read,
                read_own: row.can_read_own,
                update: row.can_update,
                update_own: row.can_update_own,
                delete: row.can_delete,
                delete_own: row.can_delete_own,
            };
        } else {
            table.columns.push(ColumnGrant {
                column: row.colonne.clone(),
                read: row.can_read,
                create: row.can_create,
                update: row.can_update,
            });
        }
    }
    tables.into_values().collect()
}

/// `grants` as the history shows them, tables and columns sorted so the old
/// grid and the new one compare: `notes (create, read; title: read)`. Only
/// what opens something: a table without a table right, a column without a
/// right, aren't written either.
pub(in crate::auth::gate) fn describe(grants: &[TableGrant]) -> String {
    let mut tables: Vec<&TableGrant> = grants.iter().filter(|g| g.table.any()).collect();
    tables.sort_by(|a, b| a.resource_key.cmp(&b.resource_key));
    tables
        .into_iter()
        .map(|grant| {
            let mut columns: Vec<&ColumnGrant> = grant
                .columns
                .iter()
                .filter(|c| !c.names().is_empty())
                .collect();
            columns.sort_by(|a, b| a.column.cmp(&b.column));
            let mut parts = vec![grant.table.names().join(", ")];
            parts.extend(
                columns
                    .into_iter()
                    .map(|c| format!("{}: {}", c.column, c.names().join(", "))),
            );
            format!("{} ({})", grant.resource_key, parts.join("; "))
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// The rights an admin may hold on the groups: create, and act on those he
/// answers for. A full right would open the other admins' groups and the
/// dirigeant's: never set, whoever ticks it.
pub(crate) const ADMIN_GROUP_RIGHTS: [&str; 4] = ["create", "read_own", "update_own", "delete_own"];

/// Whether `grant` keeps to `ADMIN_GROUP_RIGHTS` on the groups' table.
fn keeps_group_floor(grant: &TableGrant) -> bool {
    grant.resource_key != resource_key::GROUPES
        || !(grant.table.read || grant.table.update || grant.table.delete)
}

fn refused(reason: RefusalReason) -> DbErr {
    DbErr::Custom(Refusal::new(reason).message())
}

/// May `actor` set `target`'s grid: a dirigeant or the superuser, on an
/// admin, never on themselves. The target's rank is read here, in the write's
/// transaction for `set_admin_rights`.
pub(crate) fn may_set(actor: &CurrentUser, target: &user::Model) -> Result<(), DbErr> {
    if actor.rang < Rang::Dirigeant || target.id == actor.id {
        return Err(refused(RefusalReason::RankTooLow));
    }
    if Rang::from(target) != Rang::Admin {
        return Err(refused(RefusalReason::NotFound));
    }
    Ok(())
}

/// Replaces `target`'s whole grid with `grants`, as `actor`, with a history
/// row of the grid before and after; the groups `target` answers for are cut
/// down to it. A table without any table right keeps
/// no row: its column rows would open nothing (table right AND column
/// right). The caller has checked every key and column against the admin's
/// models: `grants` names nothing else.
pub(crate) async fn set_admin_rights(
    actor: &CurrentUser,
    target: Pk,
    grants: &[TableGrant],
    db: &ADb,
) -> Result<(), DbErr> {
    let txn = db.begin().await?;
    let Some(account) = user::Entity::find_by_id(copy_pk(&target)).one(&txn).await? else {
        return Err(refused(RefusalReason::NotFound));
    };
    may_set(actor, &account)?;
    if !grants.iter().all(keeps_group_floor) {
        return Err(refused(RefusalReason::NoRight));
    }

    let before = group_rights::Entity::find()
        .filter(group_rights::Column::UserId.eq(copy_pk(&target)))
        .all(&txn)
        .await?;
    group_rights::Entity::delete_many()
        .filter(group_rights::Column::UserId.eq(copy_pk(&target)))
        .exec(&txn)
        .await?;
    for grant in grants.iter().filter(|g| g.table.any()) {
        let t = grant.table;
        group_rights::ActiveModel {
            groupe_id: Set(None),
            user_id: Set(Some(copy_pk(&target))),
            resource_key: Set(grant.resource_key.clone()),
            colonne: Set(String::new()),
            can_create: Set(t.create),
            can_read: Set(t.read),
            can_read_own: Set(t.read_own),
            can_update: Set(t.update),
            can_update_own: Set(t.update_own),
            can_delete: Set(t.delete),
            can_delete_own: Set(t.delete_own),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        for col in grant
            .columns
            .iter()
            .filter(|c| c.read || c.create || c.update)
        {
            group_rights::ActiveModel {
                groupe_id: Set(None),
                user_id: Set(Some(copy_pk(&target))),
                resource_key: Set(grant.resource_key.clone()),
                colonne: Set(col.column.clone()),
                can_create: Set(col.create),
                can_read: Set(col.read),
                can_read_own: Set(false),
                can_update: Set(col.update),
                can_update_own: Set(false),
                can_delete: Set(false),
                can_delete_own: Set(false),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
        }
    }

    // A right taken from the admin is taken from the groups he answers for,
    // in the same transaction. Stored, not only read through his grid: a
    // right given back to him later wakes no dormant row of theirs.
    let groups: Vec<i32> = group::Entity::find()
        .select_only()
        .column(group::Column::Id)
        .filter(group::Column::ResponsableId.eq(copy_pk(&target)))
        .into_tuple()
        .all(&txn)
        .await?;
    if !groups.is_empty() {
        let grid = group_rights::Entity::find()
            .filter(group_rights::Column::UserId.eq(copy_pk(&target)))
            .all(&txn)
            .await?;
        let rows = group_rights::Entity::find()
            .filter(group_rights::Column::GroupeId.is_in(groups.iter().copied()))
            .all(&txn)
            .await?;
        group_rights::Entity::delete_many()
            .filter(group_rights::Column::GroupeId.is_in(groups.iter().copied()))
            .exec(&txn)
            .await?;
        for id in groups {
            let own = rows
                .iter()
                .filter(|r| r.groupe_id == Some(id))
                .cloned()
                .collect();
            let kept = group_rows_within(id, own, &grid);
            if !kept.is_empty() {
                group_rights::Entity::insert_many(kept).exec(&txn).await?;
            }
        }
    }

    let summary = serde_json::json!({
        "droits": { "old": describe(&from_rows(&before)), "new": describe(grants) }
    });
    log_action(
        &txn,
        ActionLog {
            user_id: copy_pk(&actor.id),
            username: &actor.username,
            resource_key: resource_key::USERS,
            object_pk: &target.to_string(),
            object_repr: &account.username,
            action: "rights",
            summary: Some(summary.to_string()),
            batch_id: None,
        },
    )
    .await?;
    txn.commit().await
}

/// May `actor` set group `group`'s rights: the superuser and a dirigeant on
/// any group; an admin on a group he answers for, when his grid lets him
/// update the groups.
pub(crate) fn may_set_group(actor: &CurrentUser, group: &group::Model) -> Result<(), DbErr> {
    if actor.rang >= Rang::Dirigeant {
        return Ok(());
    }
    let delegated = actor.rang == Rang::Admin
        && group.responsable_id == actor.id
        && actor
            .droits
            .iter()
            .any(|p| p.resource_key == resource_key::GROUPES && (p.can_update || p.can_update_own));
    if delegated {
        Ok(())
    } else {
        Err(refused(RefusalReason::NotFound))
    }
}

/// Whether `holder`'s grid holds every right `grant` ticks: an admin gives a
/// group only what he has himself, his full right covering an `_own` one.
fn covered(grant: &TableGrant, holder: &[Permission]) -> bool {
    let columns_ticked = grant.columns.iter().any(|c| c.read || c.create || c.update);
    if !grant.table.any() && !columns_ticked {
        return true;
    }
    let Some(h) = holder.iter().find(|p| p.resource_key == grant.resource_key) else {
        return false;
    };
    let t = &grant.table;
    let table = (!t.create || h.can_create)
        && (!t.read || h.can_read)
        && (!t.read_own || h.can_read_own || h.can_read)
        && (!t.update || h.can_update)
        && (!t.update_own || h.can_update_own || h.can_update)
        && (!t.delete || h.can_delete)
        && (!t.delete_own || h.can_delete_own || h.can_delete);
    table
        && grant.columns.iter().all(|c| {
            (!c.read && !c.create && !c.update)
                || h.colonnes
                    .iter()
                    .find(|hc| hc.colonne == c.column)
                    .is_some_and(|hc| {
                        (!c.read || hc.can_read)
                            && (!c.create || hc.can_create)
                            && (!c.update || hc.can_update)
                    })
        })
}

/// Replaces group `group_id`'s whole grid with `grants`, as `actor`, with a
/// history row of the grid before and after. Never a framework table (the
/// base refuses it too); from an admin, only rights he holds himself,
/// refused whole otherwise.
pub(crate) async fn set_group_rights(
    actor: &CurrentUser,
    group_id: i32,
    grants: &[TableGrant],
    db: &ADb,
) -> Result<(), DbErr> {
    let txn = db.begin().await?;
    let Some(group) = group::Entity::find_by_id(group_id).one(&txn).await? else {
        return Err(refused(RefusalReason::NotFound));
    };
    may_set_group(actor, &group)?;
    let framework = grants
        .iter()
        .any(|g| resource_key::FRAMEWORK_KEYS.contains(&g.resource_key.as_str()));
    let beyond = actor.rang == Rang::Admin && !grants.iter().all(|g| covered(g, &actor.droits));
    if framework || beyond {
        return Err(refused(RefusalReason::NoRight));
    }

    let before = group_rights::Entity::find()
        .filter(group_rights::Column::GroupeId.eq(group_id))
        .all(&txn)
        .await?;
    group_rights::Entity::delete_many()
        .filter(group_rights::Column::GroupeId.eq(group_id))
        .exec(&txn)
        .await?;
    let rows = grant_rows(grants, Some(group_id), None);
    if !rows.is_empty() {
        group_rights::Entity::insert_many(rows).exec(&txn).await?;
    }

    let summary = serde_json::json!({
        "droits": { "old": describe(&from_rows(&before)), "new": describe(grants) }
    });
    log_action(
        &txn,
        ActionLog {
            user_id: copy_pk(&actor.id),
            username: &actor.username,
            resource_key: resource_key::GROUPES,
            object_pk: &group_id.to_string(),
            object_repr: &group.nom,
            action: "rights",
            summary: Some(summary.to_string()),
            batch_id: None,
        },
    )
    .await?;
    txn.commit().await
}

/// The rows of `grants` for one holder, a group or an account: a table's row
/// when it has a table right, then its columns that have one.
fn grant_rows(
    grants: &[TableGrant],
    groupe_id: Option<i32>,
    user_id: Option<Pk>,
) -> Vec<group_rights::ActiveModel> {
    let mut rows = Vec::new();
    for grant in grants.iter().filter(|g| g.table.any()) {
        let t = grant.table;
        rows.push(group_rights::ActiveModel {
            groupe_id: Set(groupe_id),
            user_id: Set(user_id.as_ref().map(copy_pk)),
            resource_key: Set(grant.resource_key.clone()),
            colonne: Set(String::new()),
            can_create: Set(t.create),
            can_read: Set(t.read),
            can_read_own: Set(t.read_own),
            can_update: Set(t.update),
            can_update_own: Set(t.update_own),
            can_delete: Set(t.delete),
            can_delete_own: Set(t.delete_own),
            ..Default::default()
        });
        for col in grant
            .columns
            .iter()
            .filter(|c| c.read || c.create || c.update)
        {
            rows.push(group_rights::ActiveModel {
                groupe_id: Set(groupe_id),
                user_id: Set(user_id.as_ref().map(copy_pk)),
                resource_key: Set(grant.resource_key.clone()),
                colonne: Set(col.column.clone()),
                can_create: Set(col.create),
                can_read: Set(col.read),
                can_read_own: Set(false),
                can_update: Set(col.update),
                can_update_own: Set(false),
                can_delete: Set(false),
                can_delete_own: Set(false),
                ..Default::default()
            });
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(
        key: &str,
        colonne: &str,
        read: bool,
        create: bool,
        update: bool,
    ) -> group_rights::Model {
        group_rights::Model {
            id: 0,
            groupe_id: None,
            user_id: None,
            resource_key: key.into(),
            colonne: colonne.into(),
            can_create: create,
            can_read: read,
            can_read_own: false,
            can_update: update,
            can_update_own: false,
            can_delete: colonne.is_empty() && update,
            can_delete_own: false,
        }
    }

    #[test]
    fn a_stored_grid_reads_back_as_it_was_written() {
        let rows = [
            row("notes", "title", true, false, true),
            row("notes", "", true, true, true),
            row("blog", "", true, false, false),
        ];
        assert_eq!(
            describe(&from_rows(&rows)),
            "blog (read) | notes (create, read, update, delete; title: read, update)"
        );
    }

    #[test]
    fn a_change_inside_a_table_shows() {
        let before = [row("notes", "", true, false, false)];
        let after = [row("notes", "", true, false, true)];
        assert_ne!(describe(&from_rows(&before)), describe(&from_rows(&after)));
    }

    #[test]
    fn what_opens_nothing_is_left_out() {
        let grants = [
            TableGrant {
                resource_key: "ghost".into(),
                table: TableRights::default(),
                columns: vec![ColumnGrant {
                    column: "title".into(),
                    read: true,
                    ..Default::default()
                }],
            },
            TableGrant {
                resource_key: "notes".into(),
                table: TableRights {
                    read: true,
                    ..Default::default()
                },
                columns: vec![ColumnGrant {
                    column: "body".into(),
                    ..Default::default()
                }],
            },
        ];
        assert_eq!(describe(&grants), "notes (read)");
        assert_eq!(describe(&[]), "");
    }

    /// The grid read back from the base is the one sent: each table right on
    /// its own, a column with a single right kept, one without any left out.
    #[cfg(feature = "sqlite")]
    #[tokio::test]
    async fn every_right_of_the_grid_is_written() {
        use crate::auth::gate::test_support::fixtures::pk;
        let (db, actor) = grid_db().await;
        let column = |name: &str, read, create, update| ColumnGrant {
            column: name.into(),
            read,
            create,
            update,
        };
        let grant = TableGrant {
            resource_key: "notes".into(),
            table: TableRights {
                create: true,
                read: true,
                read_own: true,
                update: true,
                update_own: true,
                delete: true,
                delete_own: true,
            },
            columns: vec![
                column("a", false, true, false),
                column("b", false, false, true),
                column("c", true, false, false),
                column("d", false, false, false),
            ],
        };
        set_admin_rights(&actor, pk(33), &[grant], &db)
            .await
            .unwrap();

        let rows = group_rights::Entity::find()
            .filter(group_rights::Column::UserId.eq(pk(33)))
            .all(&db)
            .await
            .unwrap();
        assert_eq!(
            describe(&from_rows(&rows)),
            "notes (create, read, read_own, update, update_own, delete, delete_own; \
             a: create; b: update; c: read)"
        );
        assert_eq!(rows.len(), 4, "the table's row and three columns, not `d`");
    }

    /// The gate's fixture base with the groups' tables, and the dirigeant
    /// `boss` (32) who sets the grid of the admin `delegate` (33).
    #[cfg(feature = "sqlite")]
    async fn grid_db() -> (ADb, CurrentUser) {
        use sea_orm::{ConnectionTrait, Schema};

        use crate::auth::gate::test_support::fixtures::{db, pk};
        let db = db().await;
        let schema = Schema::new(sea_orm::DatabaseBackend::Sqlite);
        for table in [
            schema.create_table_from_entity(group::Entity),
            schema.create_table_from_entity(group_rights::Entity),
        ] {
            db.execute(&table).await.unwrap();
        }
        let actor = CurrentUser {
            id: pk(32),
            username: "boss".into(),
            rang: Rang::Dirigeant,
            groupes: Vec::new(),
            droits: Vec::new(),
        };
        (db, actor)
    }

    /// The rows of group `id`, as the grid reads them.
    #[cfg(feature = "sqlite")]
    async fn group_grid(db: &ADb, id: i32) -> String {
        let rows = group_rights::Entity::find()
            .filter(group_rights::Column::GroupeId.eq(id))
            .all(db)
            .await
            .unwrap();
        describe(&from_rows(&rows))
    }

    /// Taking a right from an admin takes it from the groups he answers for,
    /// stored; a table he no longer has leaves them. A group answering to
    /// someone else keeps all of its rights.
    #[cfg(feature = "sqlite")]
    #[tokio::test]
    async fn a_right_taken_from_an_admin_is_taken_from_his_groups() {
        use crate::auth::gate::test_support::fixtures::pk;
        let (db, actor) = grid_db().await;
        for (id, responsable) in [(1, pk(33)), (2, pk(32))] {
            group::ActiveModel {
                id: Set(id),
                nom: Set(format!("g{id}")),
                is_staff: Set(false),
                responsable_id: Set(responsable),
                repris_par: Set(None),
                is_active: Set(true),
            }
            .insert(&db)
            .await
            .unwrap();
            for (key, colonne) in [("notes", ""), ("notes", "a"), ("blog", "")] {
                group_rights::ActiveModel {
                    groupe_id: Set(Some(id)),
                    user_id: Set(None),
                    resource_key: Set(key.into()),
                    colonne: Set(colonne.into()),
                    can_create: Set(true),
                    can_read: Set(true),
                    can_read_own: Set(false),
                    can_update: Set(true),
                    can_update_own: Set(false),
                    can_delete: Set(false),
                    can_delete_own: Set(false),
                    ..Default::default()
                }
                .insert(&db)
                .await
                .unwrap();
            }
        }
        let before = group_grid(&db, 1).await;

        // The admin keeps reading the notes and their column `a`, nothing else.
        let grant = TableGrant {
            resource_key: "notes".into(),
            table: TableRights {
                read: true,
                ..Default::default()
            },
            columns: vec![ColumnGrant {
                column: "a".into(),
                read: true,
                ..Default::default()
            }],
        };
        set_admin_rights(&actor, pk(33), &[grant], &db)
            .await
            .unwrap();

        assert_eq!(group_grid(&db, 1).await, "notes (read; a: read)");
        assert_eq!(
            group_grid(&db, 2).await,
            before,
            "another's group untouched"
        );
    }

    /// The gate keeps the groups' floor even when the page is bypassed: a
    /// full right on the groups, for an admin, is refused whole.
    #[cfg(feature = "sqlite")]
    #[tokio::test]
    async fn an_admin_never_gets_a_full_right_on_the_groups() {
        use crate::auth::gate::test_support::fixtures::pk;
        let (db, actor) = grid_db().await;
        let grant = |table: TableRights| TableGrant {
            resource_key: resource_key::GROUPES.into(),
            table,
            columns: Vec::new(),
        };
        let full = grant(TableRights {
            read: true,
            ..Default::default()
        });
        assert!(
            set_admin_rights(&actor, pk(33), &[full], &db)
                .await
                .is_err()
        );
        let floor = grant(TableRights {
            create: true,
            read_own: true,
            update_own: true,
            delete_own: true,
            ..Default::default()
        });
        assert!(
            set_admin_rights(&actor, pk(33), &[floor], &db)
                .await
                .is_ok()
        );
    }
}

#[cfg(test)]
#[cfg(feature = "sqlite")]
mod rights_tests {
    use sea_orm::{PaginatorTrait, QueryOrder};

    use super::*;
    use crate::auth::{
        gate::test_support::fixtures::{account, as_rank, groups_db, pk},
        history,
        permissions::ColumnRight,
    };

    const RIGHTS: usize = 7;
    /// For each table right, the full right that covers it when it is an `_own`
    /// one, in `TableRights` order.
    const COVERED_BY: [Option<usize>; RIGHTS] = [None, None, Some(1), None, Some(3), None, Some(5)];

    fn ticks(mask: u8) -> [bool; RIGHTS] {
        std::array::from_fn(|i| ((mask >> i) & 1) == 1)
    }

    fn table_rights(mask: u8) -> TableRights {
        let [
            create,
            read,
            read_own,
            update,
            update_own,
            delete,
            delete_own,
        ] = ticks(mask);
        TableRights {
            create,
            read,
            read_own,
            update,
            update_own,
            delete,
            delete_own,
        }
    }

    fn column_ask(name: &str, mask: u8) -> ColumnGrant {
        let [read, create, update, ..] = ticks(mask);
        ColumnGrant {
            column: name.into(),
            read,
            create,
            update,
        }
    }

    fn column_held(name: &str, mask: u8) -> ColumnRight {
        let [can_read, can_create, can_update, ..] = ticks(mask);
        ColumnRight {
            colonne: name.into(),
            can_read,
            can_create,
            can_update,
        }
    }

    fn ask(key: &str, table: u8, columns: Vec<ColumnGrant>) -> TableGrant {
        TableGrant {
            resource_key: key.into(),
            table: table_rights(table),
            columns,
        }
    }

    fn held(key: &str, table: u8, columns: Vec<ColumnRight>) -> Permission {
        let [
            create,
            read,
            read_own,
            update,
            update_own,
            delete,
            delete_own,
        ] = ticks(table);
        Permission {
            resource_key: key.into(),
            can_create: create,
            can_read: read,
            can_read_own: read_own,
            can_update: update,
            can_delete: delete,
            can_update_own: update_own,
            can_delete_own: delete_own,
            colonnes: columns,
        }
    }

    // ── covered ──────────────────────────────────────────────────────────────

    /// Every table right, held or not, in every combination: a ticked right
    /// must be held, a full right covering its `_own` one and never the
    /// other way round; a right not ticked asks nothing.
    #[test]
    fn a_table_is_covered_exactly_when_each_ticked_right_is_held() {
        for asked in 0..128u8 {
            for holds in 0..128u8 {
                let (a, h) = (ticks(asked), ticks(holds));
                let expected =
                    (0..RIGHTS).all(|i| !a[i] || h[i] || COVERED_BY[i].is_some_and(|full| h[full]));
                assert_eq!(
                    covered(
                        &ask("notes", asked, vec![]),
                        &[held("notes", holds, vec![])]
                    ),
                    expected,
                    "asked {asked:07b}, held {holds:07b}"
                );
            }
        }
    }

    #[test]
    fn a_full_right_covers_its_own_one_and_an_own_right_never_covers_the_full() {
        let read = 0b0000_0010;
        let read_own = 0b0000_0100;
        let update = 0b0000_1000;
        let update_own = 0b0001_0000;
        let delete = 0b0010_0000;
        let delete_own = 0b0100_0000;
        for (full, own) in [(read, read_own), (update, update_own), (delete, delete_own)] {
            assert!(covered(
                &ask("notes", own, vec![]),
                &[held("notes", full, vec![])]
            ));
            assert!(covered(
                &ask("notes", own, vec![]),
                &[held("notes", own, vec![])]
            ));
            assert!(covered(
                &ask("notes", full, vec![]),
                &[held("notes", full, vec![])]
            ));
            assert!(!covered(
                &ask("notes", full, vec![]),
                &[held("notes", own, vec![])]
            ));
            assert!(!covered(
                &ask("notes", own, vec![]),
                &[held("notes", 0, vec![])]
            ));
        }
        assert!(
            !covered(
                &ask("notes", update_own, vec![]),
                &[held("notes", read, vec![])]
            ),
            "a right of another kind covers nothing"
        );
    }

    #[test]
    fn a_table_nobody_holds_is_covered_only_when_nothing_is_asked() {
        assert!(covered(&ask("notes", 0, vec![]), &[]));
        assert!(covered(&ask("notes", 0, vec![column_ask("a", 0)]), &[]));
        assert!(!covered(&ask("notes", 0b10, vec![]), &[]));
        let other = held("blog", 0b111_1111, vec![]);
        assert!(!covered(
            &ask("notes", 0b10, vec![]),
            std::slice::from_ref(&other)
        ));
        let none = held("notes", 0, vec![]);
        let all = held("blog", 0b111_1111, vec![]);
        assert!(!covered(
            &ask("notes", 0b10, vec![]),
            &[none.clone(), all.clone()]
        ));
        assert!(!covered(&ask("notes", 0b10, vec![]), &[all.clone(), none]));
        let notes = held("notes", 0b10, vec![]);
        assert!(covered(&ask("notes", 0b10, vec![]), &[all, notes]));
    }

    /// A column asks its table's right and its own: one asked column, held or
    /// not, in every combination, under a table right that is held.
    #[test]
    fn a_column_is_covered_exactly_when_the_holder_has_it_with_each_ticked_right() {
        for asked in 0..8u8 {
            let asks = [column_ask("title", asked)];
            let none_held = covered(&ask("notes", 0, asks.to_vec()), &[held("notes", 0, vec![])]);
            assert_eq!(none_held, asked == 0, "asked {asked:03b}, column not held");
            for holds in 0..8u8 {
                let expected = (asked & !holds) == 0;
                let holder = held("notes", 0, vec![column_held("title", holds)]);
                assert_eq!(
                    covered(
                        &ask("notes", 0, asks.to_vec()),
                        std::slice::from_ref(&holder)
                    ),
                    expected,
                    "asked {asked:03b}, held {holds:03b}"
                );
            }
        }
    }

    #[test]
    fn a_column_is_looked_up_by_its_name_alone() {
        let asks = ask("notes", 0, vec![column_ask("title", 0b111)]);
        let other = held("notes", 0, vec![column_held("body", 0b111)]);
        assert!(!covered(&asks, std::slice::from_ref(&other)));
        let both = held(
            "notes",
            0,
            vec![column_held("body", 0), column_held("title", 0b111)],
        );
        assert!(covered(&asks, std::slice::from_ref(&both)));
    }

    #[test]
    fn every_asked_column_must_be_held() {
        let asks = ask(
            "notes",
            0,
            vec![column_ask("title", 0b001), column_ask("body", 0b100)],
        );
        let full = held(
            "notes",
            0,
            vec![column_held("title", 0b001), column_held("body", 0b100)],
        );
        assert!(covered(&asks, std::slice::from_ref(&full)));
        let wrong_right = held(
            "notes",
            0,
            vec![column_held("title", 0b001), column_held("body", 0b011)],
        );
        assert!(!covered(&asks, std::slice::from_ref(&wrong_right)));
        let missing = held("notes", 0, vec![column_held("title", 0b001)]);
        assert!(!covered(&asks, std::slice::from_ref(&missing)));
        let first_missing = held("notes", 0, vec![column_held("body", 0b100)]);
        assert!(!covered(&asks, std::slice::from_ref(&first_missing)));
    }

    /// Both the table's rights and the columns' must be held.
    #[test]
    fn the_table_and_its_columns_are_both_needed() {
        let read = 0b10;
        let asks = ask("notes", read, vec![column_ask("title", 0b001)]);
        let both = held("notes", read, vec![column_held("title", 0b001)]);
        assert!(covered(&asks, std::slice::from_ref(&both)));
        let table_only = held("notes", read, vec![]);
        assert!(
            !covered(&asks, std::slice::from_ref(&table_only)),
            "column missing"
        );
        let column_only = held("notes", 0, vec![column_held("title", 0b001)]);
        assert!(
            !covered(&asks, std::slice::from_ref(&column_only)),
            "table right missing"
        );
    }

    // ── keeps_group_floor ────────────────────────────────────────────────────

    #[test]
    fn on_the_groups_only_the_admin_floor_rights_are_kept_to() {
        for mask in 0..128u8 {
            let t = table_rights(mask);
            let grant = ask(resource_key::GROUPES, mask, vec![]);
            assert_eq!(
                keeps_group_floor(&grant),
                !(t.read || t.update || t.delete),
                "{mask:07b}"
            );
            let elsewhere = ask("notes", mask, vec![]);
            assert!(keeps_group_floor(&elsewhere), "{mask:07b} on another table");
        }
        for right in ADMIN_GROUP_RIGHTS {
            let mut grant = ask(resource_key::GROUPES, 0, vec![]);
            match right {
                "create" => grant.table.create = true,
                "read_own" => grant.table.read_own = true,
                "update_own" => grant.table.update_own = true,
                "delete_own" => grant.table.delete_own = true,
                other => panic!("{other}"),
            }
            assert!(keeps_group_floor(&grant), "{right}");
        }
    }

    async fn grid_count(db: &ADb, target: u8) -> u64 {
        group_rights::Entity::find()
            .filter(group_rights::Column::UserId.eq(pk(target)))
            .count(db)
            .await
            .unwrap()
    }

    /// Whatever single full right on the groups, refused whole, nothing
    /// written; the same right on another table goes through.
    #[tokio::test]
    async fn an_admin_is_never_given_read_update_or_delete_on_the_groups() {
        let db = groups_db(pk(32)).await;
        let boss = as_rank(32, Rang::Dirigeant);
        for right in [0b010, 0b1000, 0b10_0000] {
            let grant = ask(resource_key::GROUPES, right, vec![]);
            assert!(
                set_admin_rights(&boss, pk(33), &[grant], &db)
                    .await
                    .is_err(),
                "{right:07b}"
            );
            assert_eq!(grid_count(&db, 33).await, 0, "{right:07b}: nothing written");
        }
        let elsewhere = ask("notes", 0b10_1010, vec![]);
        set_admin_rights(&boss, pk(33), &[elsewhere], &db)
            .await
            .unwrap();
        assert_eq!(grid_count(&db, 33).await, 1);
    }

    // ── may_set ──────────────────────────────────────────────────────────────

    #[test]
    fn only_a_dirigeant_or_above_sets_the_grid_of_another_admin() {
        let ranks = [Rang::Lambda, Rang::Admin, Rang::Dirigeant, Rang::Superuser];
        for actor_rank in ranks {
            for target_rank in ranks {
                for own in [false, true] {
                    let actor = as_rank(40, actor_rank);
                    let target = account(if own { 40 } else { 41 }, target_rank);
                    let expected =
                        actor_rank >= Rang::Dirigeant && !own && target_rank == Rang::Admin;
                    assert_eq!(
                        may_set(&actor, &target).is_ok(),
                        expected,
                        "{actor_rank:?} on {target_rank:?}, own account: {own}"
                    );
                }
            }
        }
    }

    #[tokio::test]
    async fn a_grid_is_refused_to_the_wrong_actor_and_the_wrong_target_without_a_trace() {
        let db = groups_db(pk(32)).await;
        let grant = ask("notes", 0b10, vec![]);
        let admin = as_rank(33, Rang::Admin);
        assert!(
            set_admin_rights(&admin, pk(33), std::slice::from_ref(&grant), &db)
                .await
                .is_err(),
            "an admin on himself"
        );
        let boss = as_rank(32, Rang::Dirigeant);
        for target in [30, 31, 32] {
            assert!(
                set_admin_rights(&boss, pk(target), std::slice::from_ref(&grant), &db)
                    .await
                    .is_err(),
                "target {target} is not an admin"
            );
        }
        let lambda = as_rank(31, Rang::Lambda);
        assert!(
            set_admin_rights(&lambda, pk(33), std::slice::from_ref(&grant), &db)
                .await
                .is_err()
        );
        assert_eq!(group_rights::Entity::find().count(&db).await.unwrap(), 0);
        assert_eq!(history::Entity::find().count(&db).await.unwrap(), 0);

        set_admin_rights(&boss, pk(33), std::slice::from_ref(&grant), &db)
            .await
            .unwrap();
        assert_eq!(grid_count(&db, 33).await, 1);
        let su = as_rank(30, Rang::Superuser);
        set_admin_rights(&su, pk(33), &[], &db).await.unwrap();
        assert_eq!(grid_count(&db, 33).await, 0, "the superuser sets it too");
    }

    // ── grant_rows ───────────────────────────────────────────────────────────

    fn mixed_grants() -> Vec<TableGrant> {
        vec![
            ask(
                "notes",
                0b0000_0110,
                vec![
                    column_ask("r", 0b001),
                    column_ask("c", 0b010),
                    column_ask("u", 0b100),
                    column_ask("none", 0),
                ],
            ),
            ask("ghost", 0, vec![column_ask("title", 0b111)]),
        ]
    }

    #[test]
    fn a_holder_gets_a_row_per_table_right_and_per_ticked_column() {
        let rows = grant_rows(&mixed_grants(), Some(5), None);
        assert_eq!(
            rows.len(),
            4,
            "the table's row and three columns, nothing for `ghost`"
        );
        let keys: Vec<_> = rows.iter().map(|r| r.colonne.clone().unwrap()).collect();
        assert_eq!(keys, ["", "r", "c", "u"]);
        for row in &rows {
            assert_eq!(row.groupe_id, Set(Some(5)));
            assert_eq!(row.user_id, Set(None));
            assert_eq!(row.resource_key, Set("notes".to_string()));
        }
        let table = &rows[0];
        assert_eq!(table.can_read, Set(true));
        assert_eq!(table.can_read_own, Set(true));
        assert_eq!(table.can_create, Set(false));
        for (row, (read, create, update)) in rows[1..].iter().zip([
            (true, false, false),
            (false, true, false),
            (false, false, true),
        ]) {
            assert_eq!(row.can_read, Set(read));
            assert_eq!(row.can_create, Set(create));
            assert_eq!(row.can_update, Set(update));
            assert_eq!(row.can_read_own, Set(false));
            assert_eq!(row.can_update_own, Set(false));
            assert_eq!(row.can_delete, Set(false));
            assert_eq!(row.can_delete_own, Set(false));
        }
    }

    #[test]
    fn the_rows_belong_to_the_account_when_the_holder_is_one() {
        let rows = grant_rows(&mixed_grants(), None, Some(pk(33)));
        assert_eq!(rows.len(), 4);
        for row in &rows {
            assert_eq!(row.groupe_id, Set(None));
            assert_eq!(row.user_id, Set(Some(pk(33))));
        }
    }

    // ── set_group_rights ─────────────────────────────────────────────────────

    async fn group_grid_rows(db: &ADb) -> Vec<group_rights::Model> {
        group_rights::Entity::find()
            .filter(group_rights::Column::GroupeId.eq(1))
            .order_by_asc(group_rights::Column::Id)
            .all(db)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn a_dirigeant_writes_a_groups_grid_and_replaces_it_whole() {
        let db = groups_db(pk(33)).await;
        let boss = as_rank(32, Rang::Dirigeant);
        set_group_rights(&boss, 1, &mixed_grants(), &db)
            .await
            .unwrap();

        let rows = group_grid_rows(&db).await;
        assert_eq!(rows.len(), 4);
        assert!(
            rows.iter()
                .all(|r| r.groupe_id == Some(1) && r.user_id.is_none())
        );
        assert_eq!(
            describe(&from_rows(&rows)),
            "notes (read, read_own; c: create; r: read; u: update)"
        );

        set_group_rights(&boss, 1, &[], &db).await.unwrap();
        assert!(group_grid_rows(&db).await.is_empty());
        let traces = history::Entity::find()
            .filter(history::Column::Action.eq("rights"))
            .count(&db)
            .await
            .unwrap();
        assert_eq!(traces, 2);
    }

    #[tokio::test]
    async fn the_superuser_sets_a_group_and_a_missing_group_is_refused() {
        let db = groups_db(pk(33)).await;
        let su = as_rank(30, Rang::Superuser);
        set_group_rights(&su, 1, &mixed_grants(), &db)
            .await
            .unwrap();
        assert_eq!(group_grid_rows(&db).await.len(), 4);
        assert!(
            set_group_rights(&su, 99, &mixed_grants(), &db)
                .await
                .is_err()
        );
        assert_eq!(
            group_grid_rows(&db).await.len(),
            4,
            "the missing group changed nothing"
        );
    }

    #[tokio::test]
    async fn the_framework_tables_are_never_given_to_a_group() {
        let db = groups_db(pk(33)).await;
        let boss = as_rank(32, Rang::Dirigeant);
        for key in resource_key::FRAMEWORK_KEYS {
            let grants = [ask(key, 0b10, vec![])];
            assert!(
                set_group_rights(&boss, 1, &grants, &db).await.is_err(),
                "{key}"
            );
        }
        let mixed = [
            ask("notes", 0b10, vec![]),
            ask(resource_key::USERS, 0b10, vec![]),
        ];
        assert!(set_group_rights(&boss, 1, &mixed, &db).await.is_err());
        assert!(group_grid_rows(&db).await.is_empty(), "refused whole");
    }

    fn delegated_admin(own_groups_right: bool) -> CurrentUser {
        let mut admin = as_rank(33, Rang::Admin);
        let mut notes = Permission::zeroed("notes".into());
        notes.can_read = true;
        notes.colonnes = vec![column_held("title", 0b001)];
        admin.droits = vec![notes];
        if own_groups_right {
            let mut groups = Permission::zeroed(resource_key::GROUPES.into());
            groups.can_update_own = true;
            admin.droits.push(groups);
        }
        admin
    }

    /// An admin gives a group only what his own grid holds, and only to a
    /// group he answers for.
    #[tokio::test]
    async fn an_admin_gives_a_group_only_what_he_holds() {
        let db = groups_db(pk(33)).await;
        let admin = delegated_admin(true);
        let within = ask("notes", 0b10, vec![column_ask("title", 0b001)]);
        set_group_rights(&admin, 1, std::slice::from_ref(&within), &db)
            .await
            .unwrap();
        assert_eq!(group_grid_rows(&db).await.len(), 2);

        let beyond = [
            ask("notes", 0b1010, vec![]),
            ask("notes", 0b10, vec![column_ask("title", 0b011)]),
            ask("notes", 0b10, vec![column_ask("body", 0b001)]),
            ask("blog", 0b10, vec![]),
            ask("blog", 0, vec![column_ask("title", 0b001)]),
        ];
        for grants in beyond {
            assert!(
                set_group_rights(&admin, 1, std::slice::from_ref(&grants), &db)
                    .await
                    .is_err(),
                "{grants:?}"
            );
            assert_eq!(group_grid_rows(&db).await.len(), 2, "the grid is as it was");
        }
        let two_tables = [within.clone(), ask("blog", 0b10, vec![])];
        assert!(set_group_rights(&admin, 1, &two_tables, &db).await.is_err());
        assert_eq!(group_grid_rows(&db).await.len(), 2);
    }

    #[tokio::test]
    async fn an_admin_sets_neither_another_ones_group_nor_one_without_the_groups_right() {
        let within = ask("notes", 0b10, vec![]);

        let db = groups_db(pk(32)).await;
        let admin = delegated_admin(true);
        assert!(
            set_group_rights(&admin, 1, std::slice::from_ref(&within), &db)
                .await
                .is_err(),
            "the group answers to the dirigeant"
        );
        assert!(group_grid_rows(&db).await.is_empty());

        let db = groups_db(pk(33)).await;
        let without = delegated_admin(false);
        assert!(
            set_group_rights(&without, 1, std::slice::from_ref(&within), &db)
                .await
                .is_err(),
            "no update right on the groups"
        );
        let lambda = as_rank(31, Rang::Lambda);
        assert!(
            set_group_rights(&lambda, 1, std::slice::from_ref(&within), &db)
                .await
                .is_err()
        );
        assert!(group_grid_rows(&db).await.is_empty());
    }

    /// Only an admin is held to his own grid: a dirigeant gives what he likes.
    #[tokio::test]
    async fn a_dirigeant_is_not_held_to_a_grid() {
        let db = groups_db(pk(33)).await;
        let boss = as_rank(32, Rang::Dirigeant);
        let grants = [ask("blog", 0b111_1111, vec![column_ask("title", 0b111)])];
        set_group_rights(&boss, 1, &grants, &db).await.unwrap();
        assert_eq!(group_grid_rows(&db).await.len(), 2);
    }
}
