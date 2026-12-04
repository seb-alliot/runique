use sea_orm::{EntityTrait, IdenStatic, Iterable, PrimaryKeyToColumn};

/// `cols`, plus the primary key of `E` when they lack it: what a page reads
/// from the table, the key being what its row links name. Nothing else
/// leaves the table.
pub(crate) fn with_primary_key<E: EntityTrait>(mut cols: Vec<E::Column>) -> Vec<E::Column> {
    for key in E::PrimaryKey::iter() {
        let col = key.into_column();
        if !cols.iter().any(|c| c.as_str() == col.as_str()) {
            cols.push(col);
        }
    }
    cols
}
