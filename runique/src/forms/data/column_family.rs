//! Column types a field takes as a whole: the text ones, the integer ones.
use sea_orm::sea_query::ColumnType;

pub(crate) fn is_text(column: &ColumnType) -> bool {
    matches!(
        column,
        ColumnType::String(_) | ColumnType::Text | ColumnType::Char(_)
    )
}

pub(crate) fn is_integer(column: &ColumnType) -> bool {
    matches!(
        column,
        ColumnType::TinyInteger
            | ColumnType::SmallInteger
            | ColumnType::Integer
            | ColumnType::BigInteger
            | ColumnType::TinyUnsigned
            | ColumnType::SmallUnsigned
            | ColumnType::Unsigned
            | ColumnType::BigUnsigned
    )
}
