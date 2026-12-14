//! Keys of `crates.dsl`.
pub mod error {
    pub const ATTRIBUTE_INVALID_FOR_TYPE: &str = "crates.dsl.error.attribute_invalid_for_type";
    pub const AUTO_NOW_NULLABLE: &str = "crates.dsl.error.auto_now_nullable";
    pub const BELONGS_TO_NEEDS_ON_DELETE: &str = "crates.dsl.error.belongs_to_needs_on_delete";
    pub const BELONGS_TO_SET_NULL_NOT_NULLABLE: &str =
        "crates.dsl.error.belongs_to_set_null_not_nullable";
    pub const BELONGS_TO_TOO_MANY_ACTIONS: &str = "crates.dsl.error.belongs_to_too_many_actions";
    pub const BELONGS_TO_UNKNOWN_FIELD: &str = "crates.dsl.error.belongs_to_unknown_field";
    pub const BOOL_REQUIRED_DEFAULT_TRUE: &str = "crates.dsl.error.bool_required_default_true";
    pub const DECIMAL_NEEDS_DIGITS: &str = "crates.dsl.error.decimal_needs_digits";
    pub const DECIMAL_PLACES_EXCEED_DIGITS: &str = "crates.dsl.error.decimal_places_exceed_digits";
    pub const DECIMAL_PLACES_TOO_MANY: &str = "crates.dsl.error.decimal_places_too_many";
    pub const DEFAULT_NOT_IN_ENUM: &str = "crates.dsl.error.default_not_in_enum";
    pub const DEFAULT_TYPE_MISMATCH: &str = "crates.dsl.error.default_type_mismatch";
    pub const ENUM_ALIAS_CLASH: &str = "crates.dsl.error.enum_alias_clash";
    pub const ENUM_CHANGED_FROM_ALONE: &str = "crates.dsl.error.enum_changed_from_alone";
    pub const ENUM_CHANGED_FROM_INT: &str = "crates.dsl.error.enum_changed_from_int";
    pub const ENUM_CHANGED_FROM_KEPT: &str = "crates.dsl.error.enum_changed_from_kept";
    pub const ENUM_CHANGED_FROM_TWICE: &str = "crates.dsl.error.enum_changed_from_twice";
    pub const ENUM_DUPLICATE: &str = "crates.dsl.error.enum_duplicate";
    pub const ENUM_INT_VALUE_MISSING: &str = "crates.dsl.error.enum_int_value_missing";
    pub const ENUM_NO_VARIANTS: &str = "crates.dsl.error.enum_no_variants";
    pub const ENUM_STRING_DEPRECATED: &str = "crates.dsl.error.enum_string_deprecated";
    pub const ENUM_VALUE_REUSED: &str = "crates.dsl.error.enum_value_reused";
    pub const ENUM_VARIANT_DUPLICATE: &str = "crates.dsl.error.enum_variant_duplicate";
    pub const EXPECTED_AS: &str = "crates.dsl.error.expected_as";
    pub const EXPECTED_LINKED: &str = "crates.dsl.error.expected_linked";
    pub const EXPECTED_PK_KEYWORD: &str = "crates.dsl.error.expected_pk_keyword";
    pub const EXPECTED_TABLE_KEYWORD: &str = "crates.dsl.error.expected_table_keyword";
    pub const EXPECTED_THROUGH: &str = "crates.dsl.error.expected_through";
    pub const EXPECTED_VIA: &str = "crates.dsl.error.expected_via";
    pub const EXTEND_EXPECTED_FIELDS: &str = "crates.dsl.error.extend_expected_fields";
    pub const EXTEND_EXPECTED_TABLE: &str = "crates.dsl.error.extend_expected_table";
    pub const EXTEND_LIST_FIELD: &str = "crates.dsl.error.extend_list_field";
    pub const EXTEND_TABLE_NOT_EXTENDABLE: &str = "crates.dsl.error.extend_table_not_extendable";
    pub const FIELD_DUPLICATE: &str = "crates.dsl.error.field_duplicate";
    pub const FK_REMOVED: &str = "crates.dsl.error.fk_removed";
    pub const FRAMEWORK_TABLE_NAME: &str = "crates.dsl.error.framework_table_name";
    pub const FRAMEWORK_TABLE_RENAME: &str = "crates.dsl.error.framework_table_rename";
    pub const INVALID_CHANGED_FROM: &str = "crates.dsl.error.invalid_changed_from";
    pub const INVALID_TABLE_NAME: &str = "crates.dsl.error.invalid_table_name";
    pub const LIST_ATTRIBUTE_INVALID: &str = "crates.dsl.error.list_attribute_invalid";
    pub const LIST_FIELD_RESERVED_NAME: &str = "crates.dsl.error.list_field_reserved_name";
    pub const LIST_NEEDS_ENUM: &str = "crates.dsl.error.list_needs_enum";
    pub const MAX_DIGITS_OUT_OF_RANGE: &str = "crates.dsl.error.max_digits_out_of_range";
    pub const MAX_LENGTH_ZERO: &str = "crates.dsl.error.max_length_zero";
    pub const META_UNKNOWN_FIELD: &str = "crates.dsl.error.meta_unknown_field";
    pub const MIN_NOT_LESS_THAN_MAX: &str = "crates.dsl.error.min_not_less_than_max";
    pub const NOT_NULL_WITHOUT_VALUE: &str = "crates.dsl.error.not_null_without_value";
    pub const OWNER_NOT_LINKED: &str = "crates.dsl.error.owner_not_linked";
    pub const RELATION_DUPLICATE: &str = "crates.dsl.error.relation_duplicate";
    pub const RELATION_NAME_TWICE: &str = "crates.dsl.error.relation_name_twice";
    pub const RENAMED_FROM_REPLACED: &str = "crates.dsl.error.renamed_from_replaced";
    pub const REQUIRED_AND_NULLABLE: &str = "crates.dsl.error.required_and_nullable";
    pub const SIZE_TOO_LARGE: &str = "crates.dsl.error.size_too_large";
    pub const UNKNOWN_ATTRIBUTE: &str = "crates.dsl.error.unknown_attribute";
    pub const UNKNOWN_FIELD_TYPE: &str = "crates.dsl.error.unknown_field_type";
    pub const UNKNOWN_FK_ACTION: &str = "crates.dsl.error.unknown_fk_action";
    pub const UNKNOWN_META_KEY: &str = "crates.dsl.error.unknown_meta_key";
    pub const UNKNOWN_PK_TYPE: &str = "crates.dsl.error.unknown_pk_type";
    pub const UNKNOWN_RELATION: &str = "crates.dsl.error.unknown_relation";
    pub const UNKNOWN_SIZE_UNIT: &str = "crates.dsl.error.unknown_size_unit";
    pub const UPLOAD_TO_REQUIRED: &str = "crates.dsl.error.upload_to_required";
}
pub mod hint {
    pub const DID_YOU_MEAN: &str = "crates.dsl.hint.did_you_mean";
}
