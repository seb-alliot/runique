use crate::migration::types::{ColumnType, ParsedColumn};

/// `given`: a foreign key goes through it, so it is the key of a row of the
/// target, and the database counts none.
pub(crate) fn write(pk: &ParsedColumn, given: bool) -> String {
    let ty = pk.col_type.method();

    // auto_increment only makes sense for integer-ish PK.
    let autoinc_ok = matches!(
        pk.col_type,
        ColumnType::Integer
            | ColumnType::BigInteger
            | ColumnType::SmallInteger
            | ColumnType::TinyInteger
            | ColumnType::Unsigned
            | ColumnType::BigUnsigned
    );

    let mut s = format!(
        "                    .col(ColumnDef::new(Alias::new(\"{name}\")).{ty}.not_null()",
        name = pk.name,
        ty = ty
    );

    if autoinc_ok && !given {
        s.push_str(".auto_increment()");
    }

    s.push_str(".primary_key())");
    s
}
