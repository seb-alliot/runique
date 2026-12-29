//! A row's key read back from its text, each value in the type of its column.
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, Iterable, PrimaryKeyArity, PrimaryKeyToColumn,
    PrimaryKeyTrait, sea_query::FromValueTuple,
};

use super::column_value::column_value;
use crate::utils::PkOf;
#[cfg(feature = "admin")]
use crate::utils::split_key;

/// The key of `E` whose columns hold `values`, each read as its column does.
/// `None` when there isn't one value per column, or one doesn't read.
pub(crate) fn key_of_values<E: EntityTrait>(values: &[String]) -> Option<PkOf<E>> {
    if values.len() != <PkOf<E> as PrimaryKeyArity>::ARITY {
        return None;
    }
    let mut row = <E::ActiveModel as ActiveModelTrait>::default();
    for (key, text) in E::PrimaryKey::iter().zip(values) {
        let column = key.into_column();
        let value = column_value(column.def().get_column_type(), text).ok()?;
        row.try_set(column, value).ok()?;
    }
    // Set above in the types of the entity's own fields: the tuple reads back.
    row.get_primary_key_value()
        .map(<<E::PrimaryKey as PrimaryKeyTrait>::ValueType as FromValueTuple>::from_value_tuple)
}

/// The key [`join_key`](crate::utils::join_key) wrote in `text`.
#[cfg(feature = "admin")]
pub(crate) fn read_key<E: EntityTrait>(text: &str) -> Option<PkOf<E>> {
    key_of_values::<E>(&split_key(text, <PkOf<E> as PrimaryKeyArity>::ARITY)?)
}
