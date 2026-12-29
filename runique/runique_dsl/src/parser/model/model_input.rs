//! `model! { Name, table: "...", pk: id => i32, enums: {...}, { fields }, relations: {...}, meta: {...} }`
//! The top-level DSL invocation. `Parse` is split into one function per
//! concern (header, `enums:` block, fields block, `relations:`/`meta:`
//! trailing blocks) so a parsing failure in one area points at a small,
//! independently readable/testable function instead of a single ~170-line
//! `parse`.
use syn::{
    Result, Token,
    parse::{Parse, ParseStream},
};

use super::{
    check_indexes::validate_indexes,
    check_references::{validate_belongs_to, validate_meta_field_refs, validate_owner},
    model_blocks::{
        parse_fields_block, parse_optional_enums_block, parse_optional_meta_block,
        parse_optional_relations_block,
    },
    model_header::parse_header,
};
use crate::{
    ast::ModelInput,
    parser::{
        enums::enum_default::{validate_enum_arrays, validate_enum_defaults},
        keys::several_fields::validate_key,
    },
};

impl Parse for ModelInput {
    fn parse(input: ParseStream) -> Result<Self> {
        let header = parse_header(input)?;
        let enums = parse_optional_enums_block(input)?;
        let (fields, form_fields, lists, column_names) =
            parse_fields_block(input, &header.pk, header.columns)?;
        let relations = parse_optional_relations_block(input)?;
        let meta = parse_optional_meta_block(input)?;
        let _ = input.parse::<Token![,]>();
        validate_meta_field_refs(&meta, &column_names)?;
        validate_indexes(&meta, &fields, &enums)?;
        validate_enum_arrays(&enums, &form_fields)?;
        validate_enum_defaults(&enums, &form_fields)?;
        validate_enum_defaults(&enums, &lists)?;
        validate_key(&header.pk, &form_fields, &lists, &relations)?;
        validate_belongs_to(&relations, &header.pk, &fields)?;
        validate_owner(&meta, &relations)?;

        Ok(ModelInput {
            name: header.name,
            table: header.table.value(),
            changed_from: header.changed_from,
            pk: header.pk,
            enums,
            fields,
            relations,
            meta,
            form_fields,
            lists,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ast::FormFieldDecl, message::say};
    use runique_i18n::keys::crates::dsl::error;

    /// Parses a full `model! { ... }` body from a DSL string.
    fn parse_model(src: &str) -> syn::Result<ModelInput> {
        syn::parse_str::<ModelInput>(src)
    }

    const BASE_FIELDS: &str = r#"{ name: text, }"#;

    #[test]
    fn table_name_plain_identifier_accepted() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS},"#),
            true,
        );
    }

    // `changed_from` after `table:`: optional, a plain identifier, never a
    // table of the framework. The macro only carries it.
    #[test]
    fn a_table_can_say_what_it_was_changed_from() {
        let with = parse_model(&format!(
            r#"Test, table: "bakery", changed_from: "shop", pk: id => i32, {BASE_FIELDS},"#
        ))
        .unwrap();
        assert_eq!(with.table, "bakery");
        assert_eq!(with.changed_from.as_deref(), Some("shop"));

        let without = parse_model(&format!(
            r#"Test, table: "bakery", pk: id => i32, {BASE_FIELDS},"#
        ))
        .unwrap();
        assert_eq!(without.changed_from, None);
    }

    #[test]
    fn a_table_changed_from_anything_but_a_name_is_rejected() {
        for old in [
            "../shop",
            "shop\"); //",
            "1shop",
            "",
            "sh op",
            "eihwaz_users",
        ] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(
                    r#"Test, table: "bakery", changed_from: {old:?}, pk: id => i32, {BASE_FIELDS},"#
                ),
                false,
            );
        }
        // Without its comma, or not a string.
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "bakery", changed_from: "shop" pk: id => i32, {BASE_FIELDS},"#
            ),
            false,
        );
        crate::utils::assert_parses::<ModelInput>(
            &format!(r#"Test, table: "bakery", changed_from: shop, pk: id => i32, {BASE_FIELDS},"#),
            false,
        );
    }

    // A list field has no column, but a table named after it: it can say
    // what it was called. Column attributes are still refused on it.
    #[test]
    fn a_list_field_can_say_what_it_was_changed_from() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { styles: checkbox [enum(Tag), changed_from: "tags"] },"#,
            true,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { styles: multichoice [enum(Tag), changed_from: "tags"] },"#,
            true,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { styles: checkbox [enum(Tag), changed_from: "../tags"] },"#,
            false,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { styles: checkbox [enum(Tag), unique] },"#,
            false,
        );
    }

    // On a field too the former name becomes a file name and generated code.
    #[test]
    fn a_field_changed_from_anything_but_a_name_is_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { name: text [changed_from: "label"], },"#,
            true,
        );
        for old in ["../label", "la\"bel", "1label", ""] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(
                    r#"Test, table: "tests", pk: id => i32, {{ name: text [changed_from: {old:?}], }},"#
                ),
                false,
            );
        }
    }

    #[test]
    fn table_name_with_quote_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(r#"Test, table: "tests\"); //", pk: id => i32, {BASE_FIELDS},"#),
            false,
        );
    }

    #[test]
    fn table_name_starting_with_digit_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(r#"Test, table: "1tests", pk: id => i32, {BASE_FIELDS},"#),
            false,
        );
    }

    #[test]
    fn a_framework_table_name_is_rejected() {
        for table in ["eihwaz_rights", "eihwaz_users", "eihwaz_x"] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(r#"Test, table: "{table}", pk: id => i32, {BASE_FIELDS},"#),
                false,
            );
        }
        crate::utils::assert_parses::<ModelInput>(
            &format!(r#"Test, table: "my_eihwaz_notes", pk: id => i32, {BASE_FIELDS},"#),
            true,
        );
    }

    #[test]
    fn table_name_empty_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(r#"Test, table: "", pk: id => i32, {BASE_FIELDS},"#),
            false,
        );
    }

    #[test]
    fn table_keyword_typo_gives_clean_error() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(r#"Test, tabel: "tests", pk: id => i32, {BASE_FIELDS},"#),
            false,
        );
    }

    #[test]
    fn pk_keyword_typo_gives_clean_error() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", primary: id => i32, { name: text, },"#,
            false,
        );
    }

    #[test]
    fn duplicate_field_names_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { name: text, name: text, },"#,
            false,
        );
    }

    #[test]
    fn field_named_like_pk_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { id: text, },"#,
            false,
        );
    }

    #[test]
    fn duplicate_enum_names_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, enums: {{ Status: [Active], Status: [Inactive], }}, {BASE_FIELDS},"#
            ),
            false,
        );
    }

    #[test]
    fn empty_enum_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, enums: {{ Status: [], }}, {BASE_FIELDS},"#
            ),
            false,
        );
    }

    #[test]
    fn duplicate_enum_variant_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, enums: {{ Status: [Active, Active], }}, {BASE_FIELDS},"#
            ),
            false,
        );
    }

    #[test]
    fn has_many_with_via_and_as_parses() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, relations: {{ has_many: comment via test_id as user_comments, }},"#
            ),
            true,
        );
    }

    #[test]
    fn has_one_with_via_and_as_parses() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, relations: {{ has_one: profile via test_id as user_profile, }},"#
            ),
            true,
        );
    }

    #[test]
    fn has_many_without_via_and_as_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, relations: {{ has_many: comment, }},"#
            ),
            false,
        );
    }

    #[test]
    fn duplicate_relation_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, relations: {{ has_many: comment via test_id as first, has_many: comment via test_id as second, }},"#
            ),
            false,
        );
    }

    // Two paths through one junction, toward two columns: two relations.
    #[test]
    fn many_to_many_through_one_junction_toward_two_columns_accepted() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, relations: {{ many_to_many: tag through test_tag linked tag_id, many_to_many: label through test_tag linked label_id, }},"#
            ),
            true,
        );
    }

    // The same path written twice is refused, the junction named either way.
    #[test]
    fn many_to_many_same_path_twice_rejected() {
        for second in ["test_tag", "TestTag"] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(
                    r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, relations: {{ many_to_many: tag through test_tag linked tag_id, many_to_many: tag through {second} linked tag_id, }},"#
                ),
                false,
            );
        }
    }

    // A `many_to_many` has no variant in `Relation`: its `linked` column may
    // bear the name of a `belongs_to` of the model.
    #[test]
    fn many_to_many_does_not_take_a_variant_name() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { tag_id: int [nullable] }, relations: { belongs_to: tag via tag_id [set_null], many_to_many: tag through test_tag linked tag_id, },"#,
            true,
        );
    }

    #[test]
    fn distinct_belongs_to_same_model_different_via_accepted() {
        // two FKs toward the same target model, through different columns —
        // must NOT be flagged as a duplicate relation.
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { created_by: int [required], updated_by: int [required], }, relations: { belongs_to: users via created_by [no_action], belongs_to: users via updated_by [no_action], },"#,
            true,
        );
    }

    #[test]
    fn list_fields_are_kept_apart_from_the_columns() {
        let model = parse_model(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A, B] }, { title: text, tags: checkbox [enum(Tag)], genres: multichoice [enum(Tag)] },"#,
        )
        .unwrap();
        let names = |v: &[FormFieldDecl]| v.iter().map(|f| f.name.to_string()).collect::<Vec<_>>();
        assert_eq!(names(&model.form_fields), ["title"]);
        assert_eq!(model.fields.len(), 1);
        assert_eq!(names(&model.lists), ["tags", "genres"]);
    }

    #[test]
    fn a_list_field_is_not_a_column_for_meta_or_belongs_to() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { tags: checkbox [enum(Tag)] }, meta: { ordering: [tags] },"#,
            false,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { tags: checkbox [enum(Tag)], title: text [required] }, meta: { indexes: [(tags)] },"#,
            false,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { tags: checkbox [enum(Tag)] }, relations: { belongs_to: tag via tags [no_action] },"#,
            false,
        );
    }

    #[test]
    fn a_list_field_cannot_hide_a_seaorm_method() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { delete: checkbox [enum(Tag)] },"#,
            false,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { tags: checkbox [enum(Tag)] },"#,
            true,
        );
    }

    #[test]
    fn a_list_field_name_is_still_unique() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Book, table: "books", pk: id => i32, enums: { Tag: [A] }, { tags: text, tags: checkbox [enum(Tag)] },"#,
            false,
        );
    }

    #[test]
    fn belongs_to_via_must_be_a_declared_field() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { name: text }, relations: { belongs_to: users via user_id [no_action] },"#,
            false,
        );
    }

    // A row that shares the key of the one it belongs to: one per target.
    #[test]
    fn belongs_to_via_may_be_the_primary_key() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: user_id => Pk, { name: text }, relations: { belongs_to: users via user_id [cascade, cascade] },"#,
            true,
        );
        for actions in ["set_null", "cascade, set_null"] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(
                    r#"Test, table: "tests", pk: user_id => Pk, {{ name: text }}, relations: {{ belongs_to: users via user_id [{actions}] }},"#
                ),
                false,
            );
        }
    }

    // Only a `belongs_to` through the key makes it the key of another row.
    #[test]
    fn a_key_is_given_when_a_belongs_to_goes_through_it() {
        for (relation, given) in [
            ("belongs_to: users via user_id [cascade]", true),
            ("belongs_to: users via author_id [cascade]", false),
            ("has_many: posts via user_id as posts", false),
        ] {
            let model: ModelInput = syn::parse_str(&format!(
                r#"Test, table: "tests", pk: user_id => i32, {{ author_id: int [required] }}, relations: {{ {relation} }},"#
            ))
            .unwrap();
            assert_eq!(model.key_is_given(), given, "{relation}");
        }
    }

    // Each column of a `belongs_to` of several is checked like the one of a
    // plain one.
    #[test]
    fn every_column_of_a_belongs_to_is_checked() {
        let parsed = |b: &str, relation: &str| {
            parse_model(&format!(
                r#"Test, table: "tests", pk: id => i32, {{ a: int [nullable], b: int [{b}] }}, relations: {{ {relation} }},"#
            ))
        };
        let refused = |b: &str, relation: &str| parsed(b, relation).err().unwrap().to_string();
        assert_eq!(
            refused("nullable", "belongs_to: t via (a, c) to (x, y) [cascade]"),
            say(error::BELONGS_TO_UNKNOWN_FIELD, &[&"c"])
        );
        let set_null = "belongs_to: t via (a, b) to (x, y) [set_null]";
        assert_eq!(
            refused("required", set_null),
            say(error::BELONGS_TO_SET_NULL_NOT_NULLABLE, &[&"b"])
        );
        assert!(parsed("nullable", set_null).is_ok());
        assert_eq!(
            refused(
                "nullable",
                "belongs_to: t via (a, b) to (x, y) [cascade], has_many: u via t_id as a_b"
            ),
            say(error::RELATION_NAME_TWICE, &[&"a_b"])
        );
        let one_beside =
            "belongs_to: t via (a, b) to (x, y) [cascade], belongs_to: t via a [cascade]";
        assert!(parsed("nullable", one_beside).is_ok());
        for (via, given) in [("(id, a)", true), ("(a, b)", false)] {
            let model = parsed(
                "nullable",
                &format!("belongs_to: t via {via} to (x, y) [cascade]"),
            );
            assert_eq!(model.unwrap().key_is_given(), given, "{via}");
        }
    }

    #[test]
    fn belongs_to_set_null_needs_a_nullable_column() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { user_id: int [required] }, relations: { belongs_to: users via user_id [set_null] },"#,
            false,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { user_id: int [required] }, relations: { belongs_to: users via user_id [cascade, set_null] },"#,
            false,
        );
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { user_id: int [nullable] }, relations: { belongs_to: users via user_id [set_null] },"#,
            true,
        );
    }

    #[test]
    fn meta_ordering_unknown_field_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, meta: {{ ordering: [does_not_exist], }}"#
            ),
            false,
        );
    }

    #[test]
    fn meta_ordering_known_field_accepted() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, meta: {{ ordering: [name], }}"#
            ),
            true,
        );
    }

    #[test]
    fn meta_ordering_on_pk_accepted() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, meta: {{ ordering: [id], }}"#
            ),
            true,
        );
    }

    #[test]
    fn meta_unique_together_unknown_field_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { name: text, }, meta: { unique_together: [(name, ghost)], }"#,
            false,
        );
    }

    #[test]
    fn enums_block_is_read() {
        let m = parse_model(
            r#"Test, table: "tests", pk: id => i32, enums: { A: [X], B: [Y, Z] }, { name: text, },"#,
        )
        .expect("parses");
        assert_eq!(m.enums.len(), 2);
        assert_eq!(m.enums[1].variants.len(), 2);
    }

    #[test]
    fn meta_owner_on_an_unknown_field_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { user_id: int, }, meta: { owner: ghost }"#,
            false,
        );
    }

    #[test]
    fn a_trailing_comma_after_meta_is_accepted() {
        crate::utils::assert_parses::<ModelInput>(
            &format!(
                r#"Test, table: "tests", pk: id => i32, {BASE_FIELDS}, meta: {{ ordering: [id] }},"#
            ),
            true,
        );
    }

    #[test]
    fn meta_owner_not_linked_to_the_users_table_rejected() {
        crate::utils::assert_parses::<ModelInput>(
            r#"Test, table: "tests", pk: id => i32, { user_id: int [required], },
               meta: { owner: user_id }"#,
            false,
        );
    }

    #[test]
    fn meta_owner_on_a_declared_field_accepted() {
        let m = parse_model(
            r#"Test, table: "tests", pk: id => i32, { user_id: int [required], },
               relations: { belongs_to: eihwaz_users via user_id [no_action], },
               meta: { owner: user_id }"#,
        )
        .expect("owner linked to the users table parses");
        let owner = m.meta.and_then(|meta| meta.owner).map(|o| o.to_string());
        assert_eq!(owner.as_deref(), Some("user_id"));
    }

    /// The column of the primary key, then those of the fields.
    fn columns(src: &str) -> Vec<String> {
        let model = parse_model(src).unwrap();
        let mut columns = vec![model.pk.one().unwrap().column.clone()];
        for (decl, field) in model.form_fields.iter().zip(&model.fields) {
            assert_eq!(decl.column(), field.column);
            assert_eq!(model.column_of(&decl.name), field.column);
            columns.push(field.column.clone());
        }
        columns
    }

    #[test]
    fn a_column_has_the_name_of_its_field_unless_told_otherwise() {
        let model = |columns: &str, attr: &str| {
            format!(
                r#"Guild, table: "guilds", {columns} pk: guild_id => i32, {{ access_type: text, kind: text {attr} }}"#
            )
        };
        assert_eq!(columns(&model("", "")), ["guild_id", "access_type", "kind"]);
        assert_eq!(
            columns(&model("columns: snake_case,", "")),
            ["guild_id", "access_type", "kind"]
        );
        assert_eq!(
            columns(&model("columns: camelCase,", "")),
            ["guildId", "accessType", "kind"]
        );
        // The field's own name wins, with or without `columns:`.
        assert_eq!(
            columns(&model("columns: camelCase,", r#"[column: "a_type"]"#)),
            ["guildId", "accessType", "a_type"]
        );
        assert_eq!(
            columns(&model("", r#"[column: "type"]"#)),
            ["guild_id", "access_type", "type"]
        );
        // After `changed_from:`.
        assert_eq!(
            columns(&model(r#"changed_from: "old", columns: camelCase,"#, "")),
            ["guildId", "accessType", "kind"]
        );
    }

    #[test]
    fn columns_takes_two_cases_only() {
        for case in ["PascalCase", "camel_case", "\"camelCase\""] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(r#"T, table: "t", columns: {case}, pk: id => i32, {BASE_FIELDS}"#),
                false,
            );
        }
    }

    #[test]
    fn two_fields_never_share_a_column() {
        for (columns, fields) in [
            ("", r#"a: text [column: "b"], b: text"#),
            ("", r#"a: text [column: "id"]"#),
            ("columns: camelCase,", "a_b: text, aB: text"),
        ] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(r#"T, table: "t", {columns} pk: id => i32, {{ {fields} }}"#),
                false,
            );
        }
        // Each other's name: two columns still.
        assert_eq!(
            columns(
                r#"T, table: "t", pk: id => i32, { a: text [column: "b"], b: text [column: "a"] }"#
            ),
            ["id", "b", "a"]
        );
    }

    #[test]
    fn a_column_name_is_a_plain_identifier() {
        for name in ["", "1a", "a b", "a\"); //", "../a"] {
            crate::utils::assert_parses::<ModelInput>(
                &format!(r#"T, table: "t", pk: id => i32, {{ a: text [column: {name:?}] }}"#),
                false,
            );
        }
    }

    // A list field has no column: `columns:` leaves it alone, `column:` is refused.
    #[test]
    fn a_list_field_has_no_column_to_name() {
        let model = |attr: &str| {
            format!(
                r#"T, table: "t", columns: camelCase, pk: id => i32, enums: {{ E: [A] }}, {{ my_tags: checkbox [enum(E) {attr}] }}"#
            )
        };
        assert_eq!(columns(&model("")), ["id"]);
        assert!(parse_model(&model(r#", column: "tags""#)).is_err());
    }
}
