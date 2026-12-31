//! Tables read from the entity alone: a row's key as text, its fields by name.
//! Freed memory given back to the system, huge pages refused.
mod by_field_name;
pub(crate) mod freed_memory;
pub(crate) mod huge_pages;
mod row_key;
#[cfg(feature = "admin")]
mod with_primary_key;

use sea_orm::{EntityTrait, PrimaryKeyTrait};

#[cfg(feature = "admin")]
pub(crate) use by_field_name::by_field_name;
pub(crate) use by_field_name::field_name;
pub(crate) use row_key::{has_several_keys, join_key, key_fields};
#[cfg(feature = "admin")]
pub(crate) use row_key::{key_in_row, key_values, split_key};
#[cfg(feature = "admin")]
pub(crate) use with_primary_key::with_primary_key;

/// Value type of an entity's primary key.
pub type PkOf<E> = <<E as EntityTrait>::PrimaryKey as PrimaryKeyTrait>::ValueType;
