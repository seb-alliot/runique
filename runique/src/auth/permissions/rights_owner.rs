//! Whose rights the rows of `eihwaz_rights` are, and the grid they make.
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, sea_query::SimpleExpr,
};

#[cfg(feature = "admin")]
use super::permission::grid_within;
use super::{
    group_rights,
    permission::{Permission, assemble},
};
use crate::schema::pk_type::{Pk, copy_pk};

/// A row belongs to a group or to an account, never both (CHECK).
pub(crate) enum RightsOwner {
    #[cfg(feature = "admin")]
    Group(i32),
    Account(Pk),
}

impl RightsOwner {
    fn rows(&self) -> SimpleExpr {
        match self {
            #[cfg(feature = "admin")]
            Self::Group(id) => group_rights::Column::GroupId.eq(*id),
            Self::Account(id) => group_rights::Column::UserId.eq(copy_pk(id)),
        }
    }

    /// Its grid, as stored.
    pub(crate) async fn grid<C: ConnectionTrait>(&self, db: &C) -> Result<Vec<Permission>, DbErr> {
        let rows = group_rights::Entity::find()
            .filter(self.rows())
            .all(db)
            .await?;
        Ok(assemble(&rows))
    }

    /// Replaces its whole grid by `grid`: a row per table with a table right,
    /// then one per column with a right.
    #[cfg(feature = "admin")]
    pub(crate) async fn replace_grid<C: ConnectionTrait>(
        &self,
        db: &C,
        grid: &[Permission],
    ) -> Result<(), DbErr> {
        group_rights::Entity::delete_many()
            .filter(self.rows())
            .exec(db)
            .await?;
        crate::auth::history::insert_rows(db, self.rows_of(grid)).await
    }

    #[cfg(feature = "admin")]
    pub(super) fn rows_of(&self, grid: &[Permission]) -> Vec<group_rights::ActiveModel> {
        use sea_orm::Set;

        use super::rights::CrudAction;
        let (group_id, user_id) = match self {
            Self::Group(id) => (Some(*id), None),
            Self::Account(id) => (None, Some(copy_pk(id))),
        };
        let row =
            |table: &Permission, column_name: &str, rights: CrudAction| group_rights::ActiveModel {
                group_id: Set(group_id),
                user_id: Set(user_id.as_ref().map(copy_pk)),
                resource_key: Set(table.resource_key.clone()),
                column_name: Set(column_name.to_string()),
                can_create: Set(rights.can_create),
                can_read: Set(rights.can_read),
                can_read_own: Set(rights.can_read_own),
                can_update: Set(rights.can_update),
                can_update_own: Set(rights.can_update_own),
                can_delete: Set(rights.can_delete),
                can_delete_own: Set(rights.can_delete_own),
                ..Default::default()
            };
        let mut rows = Vec::new();
        for table in grid {
            if table.crud.any() {
                rows.push(row(table, "", table.crud));
            }
            for column in table.columns.iter().filter(|c| c.any()) {
                let rights = CrudAction::from_fn(|right| column.has(right));
                rows.push(row(table, &column.column_name, rights));
            }
        }
        rows
    }
}

/// Cuts the stored grids of `groups` to what `holder`, their manager's own
/// grid, covers. One read, one delete and one insert, whatever their number.
#[cfg(feature = "admin")]
pub(crate) async fn cut_groups_to<C: ConnectionTrait>(
    db: &C,
    groups: &[i32],
    holder: &[Permission],
) -> Result<(), DbErr> {
    if groups.is_empty() {
        return Ok(());
    }
    let theirs = group_rights::Column::GroupId.is_in(groups.iter().copied());
    let rows = group_rights::Entity::find()
        .filter(theirs.clone())
        .all(db)
        .await?;
    group_rights::Entity::delete_many()
        .filter(theirs)
        .exec(db)
        .await?;
    let kept = groups
        .iter()
        .flat_map(|id| {
            let own = assemble(rows.iter().filter(|row| row.group_id == Some(*id)));
            RightsOwner::Group(*id).rows_of(&grid_within(&own, holder))
        })
        .collect();
    crate::auth::history::insert_rows(db, kept).await
}

#[cfg(all(test, feature = "admin"))]
#[path = "tests/rights_owner.rs"]
mod tests;
