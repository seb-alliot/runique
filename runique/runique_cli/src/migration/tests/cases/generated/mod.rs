//! Written by `write_the_migrations_of_every_case`.
use super::Migrations;

#[rustfmt::skip]
mod unique_column_dropped;
#[rustfmt::skip]
mod unique_column_added;
#[rustfmt::skip]
mod column_renamed_in_its_indexes;
#[rustfmt::skip]
mod named_index_redefined;
#[rustfmt::skip]
mod column_renamed_in_its_named_index;
#[rustfmt::skip]
mod column_renamed_and_redefined;
#[rustfmt::skip]
mod column_dropped_with_its_index;
#[rustfmt::skip]
mod columns_redefined;
#[rustfmt::skip]
mod required_columns_added;
#[rustfmt::skip]
mod columns_swapped;
#[rustfmt::skip]
mod columns_shifted;
#[rustfmt::skip]
mod unique_columns_swapped;
#[rustfmt::skip]
mod columns_rotated;
#[rustfmt::skip]
mod key_columns_swapped;
#[rustfmt::skip]
mod tables_swapped;
#[rustfmt::skip]
mod tables_shifted;
#[rustfmt::skip]
mod tables_renamed;
#[rustfmt::skip]
mod tables_rotated;
#[rustfmt::skip]
mod tables_swapped_under_the_keys_of_another;
#[rustfmt::skip]
mod tables_swapped_and_changed;
#[rustfmt::skip]
mod table_renamed_with_a_key_to_a_new_table;
#[rustfmt::skip]
mod key_dropped_as_its_target_is_renamed;
#[rustfmt::skip]
mod table_dropped_as_its_target_is_renamed;
#[rustfmt::skip]
mod key_added;
#[rustfmt::skip]
mod key_dropped;
#[rustfmt::skip]
mod key_action_changed;
#[rustfmt::skip]
mod key_column_added;
#[rustfmt::skip]
mod key_column_dropped;
#[rustfmt::skip]
mod key_column_renamed;
#[rustfmt::skip]
mod key_column_made_unique;
#[rustfmt::skip]
mod column_retyped_as_it_takes_a_key;
#[rustfmt::skip]
mod key_column_made_required;
#[rustfmt::skip]
mod target_dropped;
#[rustfmt::skip]
mod index_on_a_key_added;
#[rustfmt::skip]
mod index_on_a_key_dropped;
#[rustfmt::skip]
mod index_dropped_with_its_key;
#[rustfmt::skip]
mod cycle_of_keys_created;
#[rustfmt::skip]
mod cycle_of_keys_dropped;
#[rustfmt::skip]
mod enum_default_renamed;
#[rustfmt::skip]
mod enum_value_renamed_then_used;
#[rustfmt::skip]
mod enum_value_merged;
#[rustfmt::skip]
mod enum_value_added;
#[rustfmt::skip]
mod required_columns_dropped;
#[rustfmt::skip]
mod required_enum_column_dropped;
#[rustfmt::skip]
mod columns_made_nullable;
#[rustfmt::skip]
mod column_renamed_and_made_nullable;
#[rustfmt::skip]
mod enum_renamed;
#[rustfmt::skip]
mod enum_column_dropped;
#[rustfmt::skip]
mod enum_column_left;
#[rustfmt::skip]
mod enum_column_entered;
#[rustfmt::skip]
mod enum_table_dropped;
#[rustfmt::skip]
mod enum_column_moved_to_another;
#[rustfmt::skip]
mod enum_column_moved_to_the_one_left;
#[rustfmt::skip]
mod list_field_added;
#[rustfmt::skip]
mod list_field_dropped;
#[rustfmt::skip]
mod list_field_renamed;
#[rustfmt::skip]
mod long_text_with_a_default;
#[rustfmt::skip]
mod long_text_default_dropped;
#[rustfmt::skip]
mod partial_index_added;
#[rustfmt::skip]
mod partial_index_condition_changed;
#[rustfmt::skip]
mod partial_index_column_renamed;
#[rustfmt::skip]
mod partial_index_column_made_enum;
#[rustfmt::skip]
mod partial_index_enum_value_added;
#[rustfmt::skip]
mod partial_index_enum_value_renamed;
#[rustfmt::skip]
mod partial_index_enum_value_merged;
#[rustfmt::skip]
mod search_indexes_added;
#[rustfmt::skip]
mod renamed_table_pointed_to_by_several_columns;

#[rustfmt::skip]
pub(super) fn migrations(case: &str, database: bool) -> Option<Migrations> {
    Some(match (case, database) {
        ("unique_column_dropped", true) => Migrations { before: unique_column_dropped::database::before::migrations(), after: unique_column_dropped::database::after::migrations(), expected: unique_column_dropped::database::expected::migrations() },
        ("unique_column_dropped", false) => Migrations { before: unique_column_dropped::text::before::migrations(), after: unique_column_dropped::text::after::migrations(), expected: unique_column_dropped::text::expected::migrations() },
        ("unique_column_added", true) => Migrations { before: unique_column_added::database::before::migrations(), after: unique_column_added::database::after::migrations(), expected: unique_column_added::database::expected::migrations() },
        ("unique_column_added", false) => Migrations { before: unique_column_added::text::before::migrations(), after: unique_column_added::text::after::migrations(), expected: unique_column_added::text::expected::migrations() },
        ("column_renamed_in_its_indexes", true) => Migrations { before: column_renamed_in_its_indexes::database::before::migrations(), after: column_renamed_in_its_indexes::database::after::migrations(), expected: column_renamed_in_its_indexes::database::expected::migrations() },
        ("column_renamed_in_its_indexes", false) => Migrations { before: column_renamed_in_its_indexes::text::before::migrations(), after: column_renamed_in_its_indexes::text::after::migrations(), expected: column_renamed_in_its_indexes::text::expected::migrations() },
        ("named_index_redefined", true) => Migrations { before: named_index_redefined::database::before::migrations(), after: named_index_redefined::database::after::migrations(), expected: named_index_redefined::database::expected::migrations() },
        ("named_index_redefined", false) => Migrations { before: named_index_redefined::text::before::migrations(), after: named_index_redefined::text::after::migrations(), expected: named_index_redefined::text::expected::migrations() },
        ("column_renamed_in_its_named_index", true) => Migrations { before: column_renamed_in_its_named_index::database::before::migrations(), after: column_renamed_in_its_named_index::database::after::migrations(), expected: column_renamed_in_its_named_index::database::expected::migrations() },
        ("column_renamed_in_its_named_index", false) => Migrations { before: column_renamed_in_its_named_index::text::before::migrations(), after: column_renamed_in_its_named_index::text::after::migrations(), expected: column_renamed_in_its_named_index::text::expected::migrations() },
        ("column_renamed_and_redefined", true) => Migrations { before: column_renamed_and_redefined::database::before::migrations(), after: column_renamed_and_redefined::database::after::migrations(), expected: column_renamed_and_redefined::database::expected::migrations() },
        ("column_renamed_and_redefined", false) => Migrations { before: column_renamed_and_redefined::text::before::migrations(), after: column_renamed_and_redefined::text::after::migrations(), expected: column_renamed_and_redefined::text::expected::migrations() },
        ("column_dropped_with_its_index", true) => Migrations { before: column_dropped_with_its_index::database::before::migrations(), after: column_dropped_with_its_index::database::after::migrations(), expected: column_dropped_with_its_index::database::expected::migrations() },
        ("column_dropped_with_its_index", false) => Migrations { before: column_dropped_with_its_index::text::before::migrations(), after: column_dropped_with_its_index::text::after::migrations(), expected: column_dropped_with_its_index::text::expected::migrations() },
        ("columns_redefined", true) => Migrations { before: columns_redefined::database::before::migrations(), after: columns_redefined::database::after::migrations(), expected: columns_redefined::database::expected::migrations() },
        ("columns_redefined", false) => Migrations { before: columns_redefined::text::before::migrations(), after: columns_redefined::text::after::migrations(), expected: columns_redefined::text::expected::migrations() },
        ("required_columns_added", true) => Migrations { before: required_columns_added::database::before::migrations(), after: required_columns_added::database::after::migrations(), expected: required_columns_added::database::expected::migrations() },
        ("required_columns_added", false) => Migrations { before: required_columns_added::text::before::migrations(), after: required_columns_added::text::after::migrations(), expected: required_columns_added::text::expected::migrations() },
        ("columns_swapped", true) => Migrations { before: columns_swapped::database::before::migrations(), after: columns_swapped::database::after::migrations(), expected: columns_swapped::database::expected::migrations() },
        ("columns_swapped", false) => Migrations { before: columns_swapped::text::before::migrations(), after: columns_swapped::text::after::migrations(), expected: columns_swapped::text::expected::migrations() },
        ("columns_shifted", true) => Migrations { before: columns_shifted::database::before::migrations(), after: columns_shifted::database::after::migrations(), expected: columns_shifted::database::expected::migrations() },
        ("columns_shifted", false) => Migrations { before: columns_shifted::text::before::migrations(), after: columns_shifted::text::after::migrations(), expected: columns_shifted::text::expected::migrations() },
        ("unique_columns_swapped", true) => Migrations { before: unique_columns_swapped::database::before::migrations(), after: unique_columns_swapped::database::after::migrations(), expected: unique_columns_swapped::database::expected::migrations() },
        ("unique_columns_swapped", false) => Migrations { before: unique_columns_swapped::text::before::migrations(), after: unique_columns_swapped::text::after::migrations(), expected: unique_columns_swapped::text::expected::migrations() },
        ("columns_rotated", true) => Migrations { before: columns_rotated::database::before::migrations(), after: columns_rotated::database::after::migrations(), expected: columns_rotated::database::expected::migrations() },
        ("columns_rotated", false) => Migrations { before: columns_rotated::text::before::migrations(), after: columns_rotated::text::after::migrations(), expected: columns_rotated::text::expected::migrations() },
        ("key_columns_swapped", true) => Migrations { before: key_columns_swapped::database::before::migrations(), after: key_columns_swapped::database::after::migrations(), expected: key_columns_swapped::database::expected::migrations() },
        ("key_columns_swapped", false) => Migrations { before: key_columns_swapped::text::before::migrations(), after: key_columns_swapped::text::after::migrations(), expected: key_columns_swapped::text::expected::migrations() },
        ("tables_swapped", true) => Migrations { before: tables_swapped::database::before::migrations(), after: tables_swapped::database::after::migrations(), expected: tables_swapped::database::expected::migrations() },
        ("tables_swapped", false) => Migrations { before: tables_swapped::text::before::migrations(), after: tables_swapped::text::after::migrations(), expected: tables_swapped::text::expected::migrations() },
        ("tables_shifted", true) => Migrations { before: tables_shifted::database::before::migrations(), after: tables_shifted::database::after::migrations(), expected: tables_shifted::database::expected::migrations() },
        ("tables_shifted", false) => Migrations { before: tables_shifted::text::before::migrations(), after: tables_shifted::text::after::migrations(), expected: tables_shifted::text::expected::migrations() },
        ("tables_renamed", true) => Migrations { before: tables_renamed::database::before::migrations(), after: tables_renamed::database::after::migrations(), expected: tables_renamed::database::expected::migrations() },
        ("tables_renamed", false) => Migrations { before: tables_renamed::text::before::migrations(), after: tables_renamed::text::after::migrations(), expected: tables_renamed::text::expected::migrations() },
        ("tables_rotated", true) => Migrations { before: tables_rotated::database::before::migrations(), after: tables_rotated::database::after::migrations(), expected: tables_rotated::database::expected::migrations() },
        ("tables_rotated", false) => Migrations { before: tables_rotated::text::before::migrations(), after: tables_rotated::text::after::migrations(), expected: tables_rotated::text::expected::migrations() },
        ("tables_swapped_under_the_keys_of_another", true) => Migrations { before: tables_swapped_under_the_keys_of_another::database::before::migrations(), after: tables_swapped_under_the_keys_of_another::database::after::migrations(), expected: tables_swapped_under_the_keys_of_another::database::expected::migrations() },
        ("tables_swapped_under_the_keys_of_another", false) => Migrations { before: tables_swapped_under_the_keys_of_another::text::before::migrations(), after: tables_swapped_under_the_keys_of_another::text::after::migrations(), expected: tables_swapped_under_the_keys_of_another::text::expected::migrations() },
        ("tables_swapped_and_changed", true) => Migrations { before: tables_swapped_and_changed::database::before::migrations(), after: tables_swapped_and_changed::database::after::migrations(), expected: tables_swapped_and_changed::database::expected::migrations() },
        ("tables_swapped_and_changed", false) => Migrations { before: tables_swapped_and_changed::text::before::migrations(), after: tables_swapped_and_changed::text::after::migrations(), expected: tables_swapped_and_changed::text::expected::migrations() },
        ("table_renamed_with_a_key_to_a_new_table", true) => Migrations { before: table_renamed_with_a_key_to_a_new_table::database::before::migrations(), after: table_renamed_with_a_key_to_a_new_table::database::after::migrations(), expected: table_renamed_with_a_key_to_a_new_table::database::expected::migrations() },
        ("table_renamed_with_a_key_to_a_new_table", false) => Migrations { before: table_renamed_with_a_key_to_a_new_table::text::before::migrations(), after: table_renamed_with_a_key_to_a_new_table::text::after::migrations(), expected: table_renamed_with_a_key_to_a_new_table::text::expected::migrations() },
        ("key_dropped_as_its_target_is_renamed", true) => Migrations { before: key_dropped_as_its_target_is_renamed::database::before::migrations(), after: key_dropped_as_its_target_is_renamed::database::after::migrations(), expected: key_dropped_as_its_target_is_renamed::database::expected::migrations() },
        ("key_dropped_as_its_target_is_renamed", false) => Migrations { before: key_dropped_as_its_target_is_renamed::text::before::migrations(), after: key_dropped_as_its_target_is_renamed::text::after::migrations(), expected: key_dropped_as_its_target_is_renamed::text::expected::migrations() },
        ("table_dropped_as_its_target_is_renamed", true) => Migrations { before: table_dropped_as_its_target_is_renamed::database::before::migrations(), after: table_dropped_as_its_target_is_renamed::database::after::migrations(), expected: table_dropped_as_its_target_is_renamed::database::expected::migrations() },
        ("table_dropped_as_its_target_is_renamed", false) => Migrations { before: table_dropped_as_its_target_is_renamed::text::before::migrations(), after: table_dropped_as_its_target_is_renamed::text::after::migrations(), expected: table_dropped_as_its_target_is_renamed::text::expected::migrations() },
        ("key_added", true) => Migrations { before: key_added::database::before::migrations(), after: key_added::database::after::migrations(), expected: key_added::database::expected::migrations() },
        ("key_added", false) => Migrations { before: key_added::text::before::migrations(), after: key_added::text::after::migrations(), expected: key_added::text::expected::migrations() },
        ("key_dropped", true) => Migrations { before: key_dropped::database::before::migrations(), after: key_dropped::database::after::migrations(), expected: key_dropped::database::expected::migrations() },
        ("key_dropped", false) => Migrations { before: key_dropped::text::before::migrations(), after: key_dropped::text::after::migrations(), expected: key_dropped::text::expected::migrations() },
        ("key_action_changed", true) => Migrations { before: key_action_changed::database::before::migrations(), after: key_action_changed::database::after::migrations(), expected: key_action_changed::database::expected::migrations() },
        ("key_action_changed", false) => Migrations { before: key_action_changed::text::before::migrations(), after: key_action_changed::text::after::migrations(), expected: key_action_changed::text::expected::migrations() },
        ("key_column_added", true) => Migrations { before: key_column_added::database::before::migrations(), after: key_column_added::database::after::migrations(), expected: key_column_added::database::expected::migrations() },
        ("key_column_added", false) => Migrations { before: key_column_added::text::before::migrations(), after: key_column_added::text::after::migrations(), expected: key_column_added::text::expected::migrations() },
        ("key_column_dropped", true) => Migrations { before: key_column_dropped::database::before::migrations(), after: key_column_dropped::database::after::migrations(), expected: key_column_dropped::database::expected::migrations() },
        ("key_column_dropped", false) => Migrations { before: key_column_dropped::text::before::migrations(), after: key_column_dropped::text::after::migrations(), expected: key_column_dropped::text::expected::migrations() },
        ("key_column_renamed", true) => Migrations { before: key_column_renamed::database::before::migrations(), after: key_column_renamed::database::after::migrations(), expected: key_column_renamed::database::expected::migrations() },
        ("key_column_renamed", false) => Migrations { before: key_column_renamed::text::before::migrations(), after: key_column_renamed::text::after::migrations(), expected: key_column_renamed::text::expected::migrations() },
        ("key_column_made_unique", true) => Migrations { before: key_column_made_unique::database::before::migrations(), after: key_column_made_unique::database::after::migrations(), expected: key_column_made_unique::database::expected::migrations() },
        ("key_column_made_unique", false) => Migrations { before: key_column_made_unique::text::before::migrations(), after: key_column_made_unique::text::after::migrations(), expected: key_column_made_unique::text::expected::migrations() },
        ("column_retyped_as_it_takes_a_key", true) => Migrations { before: column_retyped_as_it_takes_a_key::database::before::migrations(), after: column_retyped_as_it_takes_a_key::database::after::migrations(), expected: column_retyped_as_it_takes_a_key::database::expected::migrations() },
        ("column_retyped_as_it_takes_a_key", false) => Migrations { before: column_retyped_as_it_takes_a_key::text::before::migrations(), after: column_retyped_as_it_takes_a_key::text::after::migrations(), expected: column_retyped_as_it_takes_a_key::text::expected::migrations() },
        ("key_column_made_required", true) => Migrations { before: key_column_made_required::database::before::migrations(), after: key_column_made_required::database::after::migrations(), expected: key_column_made_required::database::expected::migrations() },
        ("key_column_made_required", false) => Migrations { before: key_column_made_required::text::before::migrations(), after: key_column_made_required::text::after::migrations(), expected: key_column_made_required::text::expected::migrations() },
        ("target_dropped", true) => Migrations { before: target_dropped::database::before::migrations(), after: target_dropped::database::after::migrations(), expected: target_dropped::database::expected::migrations() },
        ("target_dropped", false) => Migrations { before: target_dropped::text::before::migrations(), after: target_dropped::text::after::migrations(), expected: target_dropped::text::expected::migrations() },
        ("index_on_a_key_added", true) => Migrations { before: index_on_a_key_added::database::before::migrations(), after: index_on_a_key_added::database::after::migrations(), expected: index_on_a_key_added::database::expected::migrations() },
        ("index_on_a_key_added", false) => Migrations { before: index_on_a_key_added::text::before::migrations(), after: index_on_a_key_added::text::after::migrations(), expected: index_on_a_key_added::text::expected::migrations() },
        ("index_on_a_key_dropped", true) => Migrations { before: index_on_a_key_dropped::database::before::migrations(), after: index_on_a_key_dropped::database::after::migrations(), expected: index_on_a_key_dropped::database::expected::migrations() },
        ("index_on_a_key_dropped", false) => Migrations { before: index_on_a_key_dropped::text::before::migrations(), after: index_on_a_key_dropped::text::after::migrations(), expected: index_on_a_key_dropped::text::expected::migrations() },
        ("index_dropped_with_its_key", true) => Migrations { before: index_dropped_with_its_key::database::before::migrations(), after: index_dropped_with_its_key::database::after::migrations(), expected: index_dropped_with_its_key::database::expected::migrations() },
        ("index_dropped_with_its_key", false) => Migrations { before: index_dropped_with_its_key::text::before::migrations(), after: index_dropped_with_its_key::text::after::migrations(), expected: index_dropped_with_its_key::text::expected::migrations() },
        ("cycle_of_keys_created", true) => Migrations { before: cycle_of_keys_created::database::before::migrations(), after: cycle_of_keys_created::database::after::migrations(), expected: cycle_of_keys_created::database::expected::migrations() },
        ("cycle_of_keys_created", false) => Migrations { before: cycle_of_keys_created::text::before::migrations(), after: cycle_of_keys_created::text::after::migrations(), expected: cycle_of_keys_created::text::expected::migrations() },
        ("cycle_of_keys_dropped", true) => Migrations { before: cycle_of_keys_dropped::database::before::migrations(), after: cycle_of_keys_dropped::database::after::migrations(), expected: cycle_of_keys_dropped::database::expected::migrations() },
        ("cycle_of_keys_dropped", false) => Migrations { before: cycle_of_keys_dropped::text::before::migrations(), after: cycle_of_keys_dropped::text::after::migrations(), expected: cycle_of_keys_dropped::text::expected::migrations() },
        ("enum_default_renamed", true) => Migrations { before: enum_default_renamed::database::before::migrations(), after: enum_default_renamed::database::after::migrations(), expected: enum_default_renamed::database::expected::migrations() },
        ("enum_default_renamed", false) => Migrations { before: enum_default_renamed::text::before::migrations(), after: enum_default_renamed::text::after::migrations(), expected: enum_default_renamed::text::expected::migrations() },
        ("enum_value_renamed_then_used", true) => Migrations { before: enum_value_renamed_then_used::database::before::migrations(), after: enum_value_renamed_then_used::database::after::migrations(), expected: enum_value_renamed_then_used::database::expected::migrations() },
        ("enum_value_renamed_then_used", false) => Migrations { before: enum_value_renamed_then_used::text::before::migrations(), after: enum_value_renamed_then_used::text::after::migrations(), expected: enum_value_renamed_then_used::text::expected::migrations() },
        ("enum_value_merged", true) => Migrations { before: enum_value_merged::database::before::migrations(), after: enum_value_merged::database::after::migrations(), expected: enum_value_merged::database::expected::migrations() },
        ("enum_value_merged", false) => Migrations { before: enum_value_merged::text::before::migrations(), after: enum_value_merged::text::after::migrations(), expected: enum_value_merged::text::expected::migrations() },
        ("enum_value_added", true) => Migrations { before: enum_value_added::database::before::migrations(), after: enum_value_added::database::after::migrations(), expected: enum_value_added::database::expected::migrations() },
        ("enum_value_added", false) => Migrations { before: enum_value_added::text::before::migrations(), after: enum_value_added::text::after::migrations(), expected: enum_value_added::text::expected::migrations() },
        ("required_columns_dropped", true) => Migrations { before: required_columns_dropped::database::before::migrations(), after: required_columns_dropped::database::after::migrations(), expected: required_columns_dropped::database::expected::migrations() },
        ("required_columns_dropped", false) => Migrations { before: required_columns_dropped::text::before::migrations(), after: required_columns_dropped::text::after::migrations(), expected: required_columns_dropped::text::expected::migrations() },
        ("required_enum_column_dropped", true) => Migrations { before: required_enum_column_dropped::database::before::migrations(), after: required_enum_column_dropped::database::after::migrations(), expected: required_enum_column_dropped::database::expected::migrations() },
        ("required_enum_column_dropped", false) => Migrations { before: required_enum_column_dropped::text::before::migrations(), after: required_enum_column_dropped::text::after::migrations(), expected: required_enum_column_dropped::text::expected::migrations() },
        ("columns_made_nullable", true) => Migrations { before: columns_made_nullable::database::before::migrations(), after: columns_made_nullable::database::after::migrations(), expected: columns_made_nullable::database::expected::migrations() },
        ("columns_made_nullable", false) => Migrations { before: columns_made_nullable::text::before::migrations(), after: columns_made_nullable::text::after::migrations(), expected: columns_made_nullable::text::expected::migrations() },
        ("column_renamed_and_made_nullable", true) => Migrations { before: column_renamed_and_made_nullable::database::before::migrations(), after: column_renamed_and_made_nullable::database::after::migrations(), expected: column_renamed_and_made_nullable::database::expected::migrations() },
        ("column_renamed_and_made_nullable", false) => Migrations { before: column_renamed_and_made_nullable::text::before::migrations(), after: column_renamed_and_made_nullable::text::after::migrations(), expected: column_renamed_and_made_nullable::text::expected::migrations() },
        ("enum_renamed", true) => Migrations { before: enum_renamed::database::before::migrations(), after: enum_renamed::database::after::migrations(), expected: enum_renamed::database::expected::migrations() },
        ("enum_renamed", false) => Migrations { before: enum_renamed::text::before::migrations(), after: enum_renamed::text::after::migrations(), expected: enum_renamed::text::expected::migrations() },
        ("enum_column_dropped", true) => Migrations { before: enum_column_dropped::database::before::migrations(), after: enum_column_dropped::database::after::migrations(), expected: enum_column_dropped::database::expected::migrations() },
        ("enum_column_dropped", false) => Migrations { before: enum_column_dropped::text::before::migrations(), after: enum_column_dropped::text::after::migrations(), expected: enum_column_dropped::text::expected::migrations() },
        ("enum_column_left", true) => Migrations { before: enum_column_left::database::before::migrations(), after: enum_column_left::database::after::migrations(), expected: enum_column_left::database::expected::migrations() },
        ("enum_column_left", false) => Migrations { before: enum_column_left::text::before::migrations(), after: enum_column_left::text::after::migrations(), expected: enum_column_left::text::expected::migrations() },
        ("enum_column_entered", true) => Migrations { before: enum_column_entered::database::before::migrations(), after: enum_column_entered::database::after::migrations(), expected: enum_column_entered::database::expected::migrations() },
        ("enum_column_entered", false) => Migrations { before: enum_column_entered::text::before::migrations(), after: enum_column_entered::text::after::migrations(), expected: enum_column_entered::text::expected::migrations() },
        ("enum_table_dropped", true) => Migrations { before: enum_table_dropped::database::before::migrations(), after: enum_table_dropped::database::after::migrations(), expected: enum_table_dropped::database::expected::migrations() },
        ("enum_table_dropped", false) => Migrations { before: enum_table_dropped::text::before::migrations(), after: enum_table_dropped::text::after::migrations(), expected: enum_table_dropped::text::expected::migrations() },
        ("enum_column_moved_to_another", true) => Migrations { before: enum_column_moved_to_another::database::before::migrations(), after: enum_column_moved_to_another::database::after::migrations(), expected: enum_column_moved_to_another::database::expected::migrations() },
        ("enum_column_moved_to_another", false) => Migrations { before: enum_column_moved_to_another::text::before::migrations(), after: enum_column_moved_to_another::text::after::migrations(), expected: enum_column_moved_to_another::text::expected::migrations() },
        ("enum_column_moved_to_the_one_left", true) => Migrations { before: enum_column_moved_to_the_one_left::database::before::migrations(), after: enum_column_moved_to_the_one_left::database::after::migrations(), expected: enum_column_moved_to_the_one_left::database::expected::migrations() },
        ("enum_column_moved_to_the_one_left", false) => Migrations { before: enum_column_moved_to_the_one_left::text::before::migrations(), after: enum_column_moved_to_the_one_left::text::after::migrations(), expected: enum_column_moved_to_the_one_left::text::expected::migrations() },
        ("list_field_added", true) => Migrations { before: list_field_added::database::before::migrations(), after: list_field_added::database::after::migrations(), expected: list_field_added::database::expected::migrations() },
        ("list_field_added", false) => Migrations { before: list_field_added::text::before::migrations(), after: list_field_added::text::after::migrations(), expected: list_field_added::text::expected::migrations() },
        ("list_field_dropped", true) => Migrations { before: list_field_dropped::database::before::migrations(), after: list_field_dropped::database::after::migrations(), expected: list_field_dropped::database::expected::migrations() },
        ("list_field_dropped", false) => Migrations { before: list_field_dropped::text::before::migrations(), after: list_field_dropped::text::after::migrations(), expected: list_field_dropped::text::expected::migrations() },
        ("list_field_renamed", true) => Migrations { before: list_field_renamed::database::before::migrations(), after: list_field_renamed::database::after::migrations(), expected: list_field_renamed::database::expected::migrations() },
        ("list_field_renamed", false) => Migrations { before: list_field_renamed::text::before::migrations(), after: list_field_renamed::text::after::migrations(), expected: list_field_renamed::text::expected::migrations() },
        ("long_text_with_a_default", true) => Migrations { before: long_text_with_a_default::database::before::migrations(), after: long_text_with_a_default::database::after::migrations(), expected: long_text_with_a_default::database::expected::migrations() },
        ("long_text_with_a_default", false) => Migrations { before: long_text_with_a_default::text::before::migrations(), after: long_text_with_a_default::text::after::migrations(), expected: long_text_with_a_default::text::expected::migrations() },
        ("long_text_default_dropped", true) => Migrations { before: long_text_default_dropped::database::before::migrations(), after: long_text_default_dropped::database::after::migrations(), expected: long_text_default_dropped::database::expected::migrations() },
        ("long_text_default_dropped", false) => Migrations { before: long_text_default_dropped::text::before::migrations(), after: long_text_default_dropped::text::after::migrations(), expected: long_text_default_dropped::text::expected::migrations() },
        ("partial_index_added", true) => Migrations { before: partial_index_added::database::before::migrations(), after: partial_index_added::database::after::migrations(), expected: partial_index_added::database::expected::migrations() },
        ("partial_index_added", false) => Migrations { before: partial_index_added::text::before::migrations(), after: partial_index_added::text::after::migrations(), expected: partial_index_added::text::expected::migrations() },
        ("partial_index_condition_changed", true) => Migrations { before: partial_index_condition_changed::database::before::migrations(), after: partial_index_condition_changed::database::after::migrations(), expected: partial_index_condition_changed::database::expected::migrations() },
        ("partial_index_condition_changed", false) => Migrations { before: partial_index_condition_changed::text::before::migrations(), after: partial_index_condition_changed::text::after::migrations(), expected: partial_index_condition_changed::text::expected::migrations() },
        ("partial_index_column_renamed", true) => Migrations { before: partial_index_column_renamed::database::before::migrations(), after: partial_index_column_renamed::database::after::migrations(), expected: partial_index_column_renamed::database::expected::migrations() },
        ("partial_index_column_renamed", false) => Migrations { before: partial_index_column_renamed::text::before::migrations(), after: partial_index_column_renamed::text::after::migrations(), expected: partial_index_column_renamed::text::expected::migrations() },
        ("partial_index_column_made_enum", true) => Migrations { before: partial_index_column_made_enum::database::before::migrations(), after: partial_index_column_made_enum::database::after::migrations(), expected: partial_index_column_made_enum::database::expected::migrations() },
        ("partial_index_column_made_enum", false) => Migrations { before: partial_index_column_made_enum::text::before::migrations(), after: partial_index_column_made_enum::text::after::migrations(), expected: partial_index_column_made_enum::text::expected::migrations() },
        ("partial_index_enum_value_added", true) => Migrations { before: partial_index_enum_value_added::database::before::migrations(), after: partial_index_enum_value_added::database::after::migrations(), expected: partial_index_enum_value_added::database::expected::migrations() },
        ("partial_index_enum_value_added", false) => Migrations { before: partial_index_enum_value_added::text::before::migrations(), after: partial_index_enum_value_added::text::after::migrations(), expected: partial_index_enum_value_added::text::expected::migrations() },
        ("partial_index_enum_value_renamed", true) => Migrations { before: partial_index_enum_value_renamed::database::before::migrations(), after: partial_index_enum_value_renamed::database::after::migrations(), expected: partial_index_enum_value_renamed::database::expected::migrations() },
        ("partial_index_enum_value_renamed", false) => Migrations { before: partial_index_enum_value_renamed::text::before::migrations(), after: partial_index_enum_value_renamed::text::after::migrations(), expected: partial_index_enum_value_renamed::text::expected::migrations() },
        ("partial_index_enum_value_merged", true) => Migrations { before: partial_index_enum_value_merged::database::before::migrations(), after: partial_index_enum_value_merged::database::after::migrations(), expected: partial_index_enum_value_merged::database::expected::migrations() },
        ("partial_index_enum_value_merged", false) => Migrations { before: partial_index_enum_value_merged::text::before::migrations(), after: partial_index_enum_value_merged::text::after::migrations(), expected: partial_index_enum_value_merged::text::expected::migrations() },
        ("search_indexes_added", true) => Migrations { before: search_indexes_added::database::before::migrations(), after: search_indexes_added::database::after::migrations(), expected: search_indexes_added::database::expected::migrations() },
        ("search_indexes_added", false) => Migrations { before: search_indexes_added::text::before::migrations(), after: search_indexes_added::text::after::migrations(), expected: search_indexes_added::text::expected::migrations() },
        ("renamed_table_pointed_to_by_several_columns", true) => Migrations { before: renamed_table_pointed_to_by_several_columns::database::before::migrations(), after: renamed_table_pointed_to_by_several_columns::database::after::migrations(), expected: renamed_table_pointed_to_by_several_columns::database::expected::migrations() },
        ("renamed_table_pointed_to_by_several_columns", false) => Migrations { before: renamed_table_pointed_to_by_several_columns::text::before::migrations(), after: renamed_table_pointed_to_by_several_columns::text::after::migrations(), expected: renamed_table_pointed_to_by_several_columns::text::expected::migrations() },
        _ => return None,
    })
}
