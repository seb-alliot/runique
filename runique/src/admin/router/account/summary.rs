//! What the list and the detail of accounts show about each one: its rank and
//! its groups, read-only. Whoever may read the accounts sees them; changing
//! either goes through the gate.
use std::collections::HashMap;

use sea_orm::{ColumnTrait, DbErr, EntityTrait, QueryFilter};
use serde::Serialize;

use crate::{
    aliases::ADb,
    auth::{
        permissions::{group, rank::Rank, user_groups},
        user,
    },
    schema::pk_type::{Pk, copy_pk},
    translation::t,
};

/// An account's rank and groups, as a page shows them.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AccountSummary {
    /// `member`, `admin`, `director` or `superuser`.
    pub rank: &'static str,
    /// The rank in the viewer's language.
    pub rank_label: String,
    /// Its groups' names, sorted.
    pub groups: Vec<String>,
}

/// The name of `rank` in forms, templates and translation keys.
pub(crate) fn rank_key(rank: Rank) -> &'static str {
    match rank {
        Rank::Member => "member",
        Rank::Admin => "admin",
        Rank::Director => "director",
        Rank::Superuser => "superuser",
    }
}

/// The message that names `rank`.
pub(crate) fn rank_label(rank: Rank) -> &'static str {
    use runique_i18n::keys::admin::rank::label;
    match rank {
        Rank::Member => label::MEMBER,
        Rank::Admin => label::ADMIN,
        Rank::Director => label::DIRECTOR,
        Rank::Superuser => label::SUPERUSER,
    }
}

/// The summaries of `ids`, in two queries however many they are. An id without
/// an account has no entry.
pub(crate) async fn account_summaries(
    db: &ADb,
    ids: &[Pk],
) -> Result<HashMap<Pk, AccountSummary>, DbErr> {
    let accounts = user::Entity::find()
        .filter(user::Column::Id.is_in(ids.iter().map(copy_pk)))
        .all(db)
        .await?;
    let mut groups: HashMap<Pk, Vec<String>> = HashMap::new();
    let memberships = user_groups::Entity::find()
        .filter(user_groups::Column::UserId.is_in(ids.iter().map(copy_pk)))
        .find_also_related(group::Entity)
        .all(db)
        .await?;
    for (membership, group) in memberships {
        if let Some(group) = group {
            groups
                .entry(membership.user_id)
                .or_default()
                .push(group.name);
        }
    }
    Ok(accounts
        .iter()
        .map(|account| {
            let rank = Rank::from(account);
            let mut names = groups.remove(&account.id).unwrap_or_default();
            names.sort_unstable();
            let summary = AccountSummary {
                rank: rank_key(rank),
                rank_label: t(rank_label(rank)).into_owned(),
                groups: names,
            };
            (copy_pk(&account.id), summary)
        })
        .collect())
}

#[cfg(test)]
#[path = "tests/summary.rs"]
mod rank_label_tests;
