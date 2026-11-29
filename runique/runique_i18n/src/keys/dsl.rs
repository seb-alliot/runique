//! Keys of `dsl`.
pub mod error {
    pub const ATTRIBUTE_INVALID_FOR_TYPE: &str = "dsl.error.attribute_invalid_for_type";
    pub const AUTO_NOW_NULLABLE: &str = "dsl.error.auto_now_nullable";
    pub const BELONGS_TO_NEEDS_ON_DELETE: &str = "dsl.error.belongs_to_needs_on_delete";
    pub const BELONGS_TO_SET_NULL_NOT_NULLABLE: &str = "dsl.error.belongs_to_set_null_not_nullable";
    pub const BELONGS_TO_TOO_MANY_ACTIONS: &str = "dsl.error.belongs_to_too_many_actions";
    pub const BELONGS_TO_UNKNOWN_FIELD: &str = "dsl.error.belongs_to_unknown_field";
    pub const BOOL_REQUIRED_DEFAULT_TRUE: &str = "dsl.error.bool_required_default_true";
    pub const DECIMAL_NEEDS_DIGITS: &str = "dsl.error.decimal_needs_digits";
    pub const DECIMAL_PLACES_EXCEED_DIGITS: &str = "dsl.error.decimal_places_exceed_digits";
    pub const DECIMAL_PLACES_TOO_MANY: &str = "dsl.error.decimal_places_too_many";
    pub const DEFAULT_TYPE_MISMATCH: &str = "dsl.error.default_type_mismatch";
    pub const ENUM_ALIAS_CLASH: &str = "dsl.error.enum_alias_clash";
    pub const ENUM_DUPLICATE: &str = "dsl.error.enum_duplicate";
    pub const ENUM_INT_VALUE_MISSING: &str = "dsl.error.enum_int_value_missing";
    pub const ENUM_NO_VARIANTS: &str = "dsl.error.enum_no_variants";
    pub const ENUM_STRING_DEPRECATED: &str = "dsl.error.enum_string_deprecated";
    pub const ENUM_VALUE_REUSED: &str = "dsl.error.enum_value_reused";
    pub const ENUM_VARIANT_DUPLICATE: &str = "dsl.error.enum_variant_duplicate";
    pub const EXPECTED_PK_KEYWORD: &str = "dsl.error.expected_pk_keyword";
    pub const EXPECTED_TABLE_KEYWORD: &str = "dsl.error.expected_table_keyword";
    pub const EXPECTED_THROUGH: &str = "dsl.error.expected_through";
    pub const EXPECTED_VIA: &str = "dsl.error.expected_via";
    pub const EXTEND_EXPECTED_FIELDS: &str = "dsl.error.extend_expected_fields";
    pub const EXTEND_EXPECTED_TABLE: &str = "dsl.error.extend_expected_table";
    pub const EXTEND_LIST_FIELD: &str = "dsl.error.extend_list_field";
    pub const EXTEND_TABLE_NOT_EXTENDABLE: &str = "dsl.error.extend_table_not_extendable";
    pub const FIELD_DUPLICATE: &str = "dsl.error.field_duplicate";
    pub const FK_REMOVED: &str = "dsl.error.fk_removed";
    pub const FRAMEWORK_TABLE_NAME: &str = "dsl.error.framework_table_name";
    pub const FRAMEWORK_TABLE_RENAME: &str = "dsl.error.framework_table_rename";
    pub const INVALID_RENAMED_FROM: &str = "dsl.error.invalid_renamed_from";
    pub const INVALID_TABLE_NAME: &str = "dsl.error.invalid_table_name";
    pub const LIST_ATTRIBUTE_INVALID: &str = "dsl.error.list_attribute_invalid";
    pub const LIST_FIELD_RESERVED_NAME: &str = "dsl.error.list_field_reserved_name";
    pub const LIST_NEEDS_ENUM: &str = "dsl.error.list_needs_enum";
    pub const MAX_DIGITS_OUT_OF_RANGE: &str = "dsl.error.max_digits_out_of_range";
    pub const MAX_LENGTH_ZERO: &str = "dsl.error.max_length_zero";
    pub const META_UNKNOWN_FIELD: &str = "dsl.error.meta_unknown_field";
    pub const MIN_NOT_LESS_THAN_MAX: &str = "dsl.error.min_not_less_than_max";
    pub const NOT_NULL_WITHOUT_VALUE: &str = "dsl.error.not_null_without_value";
    pub const OWNER_NOT_LINKED: &str = "dsl.error.owner_not_linked";
    pub const RELATION_DUPLICATE: &str = "dsl.error.relation_duplicate";
    pub const REQUIRED_AND_NULLABLE: &str = "dsl.error.required_and_nullable";
    pub const SIZE_TOO_LARGE: &str = "dsl.error.size_too_large";
    pub const UNKNOWN_ATTRIBUTE: &str = "dsl.error.unknown_attribute";
    pub const UNKNOWN_FIELD_TYPE: &str = "dsl.error.unknown_field_type";
    pub const UNKNOWN_FK_ACTION: &str = "dsl.error.unknown_fk_action";
    pub const UNKNOWN_META_KEY: &str = "dsl.error.unknown_meta_key";
    pub const UNKNOWN_PK_TYPE: &str = "dsl.error.unknown_pk_type";
    pub const UNKNOWN_RELATION: &str = "dsl.error.unknown_relation";
    pub const UNKNOWN_SIZE_UNIT: &str = "dsl.error.unknown_size_unit";
    pub const UPLOAD_TO_REQUIRED: &str = "dsl.error.upload_to_required";
}
pub mod hint {
    pub const DID_YOU_MEAN: &str = "dsl.hint.did_you_mean";
}
