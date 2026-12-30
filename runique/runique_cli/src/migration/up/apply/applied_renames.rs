//! Once `migration up` applied a rename, the `changed_from` that asked for it
//! is taken out of the entity file: left there, it would only say what the
//! table or the field used to be called.
//!
//! The file is the developer's: only the directive goes, with the comma that
//! set it apart, and what is left is checked token for token before it is
//! written.
use std::{
    fs,
    ops::Range,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use runique_dsl::{ast::ModelInput, extend::ExtendDsl};
use runique_i18n::tf;
use syn::visit::Visit;

use crate::{
    migration::builder_data::read::collect_data::models::{MacroCollector, rust_tree::rust_tree},
    utils::Refusal,
};

/// The tokens of a macro call, as they are written.
struct Raw(TokenStream);

impl syn::parse::Parse for Raw {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        Ok(Self(input.parse()?))
    }
}

/// The entity files that lose their `changed_from`, with their new content.
/// `targets` are the tables the applied migrations changed, as (`extend!{}`
/// or not, table): a model loses the directives of its table and fields when
/// its table, or the table of one of its list fields, is among them.
/// `enum_targets` are the enums whose values they changed: a model or a
/// block that declares one loses the directives of its values. Each kind
/// only touches its own: a rename set aside keeps its directive.
pub(crate) fn cleared_files(
    entities_path: &str,
    targets: &[(bool, String)],
    enum_targets: &[String],
) -> Result<Vec<(PathBuf, String)>> {
    let mut files = Vec::new();
    for path in rust_tree(Path::new(entities_path))? {
        let source = fs::read_to_string(&path).with_context(|| {
            Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::CANNOT_READ_FILE,
                [path.display()],
            )
        })?;
        let ranges = applied_ranges(&source, targets, enum_targets);
        if ranges.is_empty() {
            continue;
        }
        let cleared = cut(&source, &ranges);
        if same_except(&source, &cleared, &ranges) {
            files.push((path, cleared));
        } else {
            println!(
                "{}",
                tf(
                    runique_i18n::keys::cli::migrate::error::CHANGED_FROM_KEPT,
                    &[path.display()]
                )
            );
        }
    }
    Ok(files)
}

/// Where the `changed_from` to take out of `source` are, in bytes, sorted.
/// Nothing when the file can't be read as Rust, or when a place found isn't
/// one the text can be cut at.
fn applied_ranges(
    source: &str,
    targets: &[(bool, String)],
    enum_targets: &[String],
) -> Vec<Range<usize>> {
    let Ok(file) = syn::parse_str::<syn::File>(source) else {
        return Vec::new();
    };
    let mut ranges = Vec::new();

    let mut models = MacroCollector::<Raw>::new("model");
    models.visit_file(&file);
    for Raw(tokens) in models.found.into_iter().flatten() {
        let Ok(model) = syn::parse2::<ModelInput>(tokens.clone()) else {
            continue;
        };
        if targets.iter().any(|(extend, table)| {
            !extend
                && (*table == model.table
                    || model
                        .lists
                        .iter()
                        .any(|list| *table == format!("{}_{}", model.table, list.name)))
        }) {
            collect(tokens.clone(), &mut ranges);
        }
        collect_values(tokens, enum_targets, &mut ranges);
    }

    let mut extends = MacroCollector::<Raw>::new("extend");
    extends.visit_file(&file);
    for Raw(tokens) in extends.found.into_iter().flatten() {
        let Ok(block) = syn::parse2::<ExtendDsl>(tokens.clone()) else {
            continue;
        };
        if targets
            .iter()
            .any(|(extend, table)| *extend && *table == block.table)
        {
            collect(tokens.clone(), &mut ranges);
        }
        collect_values(tokens, enum_targets, &mut ranges);
    }

    ranges.sort_by_key(|range| range.start);
    let cuttable = ranges
        .iter()
        .all(|range| source.get(range.clone()).is_some());
    if cuttable { ranges } else { Vec::new() }
}

/// The `enums: { … }` block of a model or of an `extend!{}`, when `trees`
/// holds one: the group after `enums:`.
fn enums_block(trees: &[TokenTree]) -> Option<&proc_macro2::Group> {
    trees.windows(3).find_map(|window| match window {
        [
            TokenTree::Ident(word),
            TokenTree::Punct(colon),
            TokenTree::Group(group),
        ] if word == "enums" && colon.as_char() == ':' && group.delimiter() == Delimiter::Brace => {
            Some(group)
        }
        _ => None,
    })
}

/// Notes the `changed_from` of the values of the enums of `enum_targets`
/// (the name of its files: the declared one or the one of `as`, in lowercase)
/// that `tokens` declares: the bracket of values after `Name:` or
/// `Name as "Type":` (and what they are stored as, if any).
fn collect_values(tokens: TokenStream, enum_targets: &[String], ranges: &mut Vec<Range<usize>>) {
    if enum_targets.is_empty() {
        return;
    }
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    let Some(block) = enums_block(&trees) else {
        return;
    };
    let entries: Vec<TokenTree> = block.stream().into_iter().collect();
    for (at, tree) in entries.iter().enumerate() {
        let TokenTree::Ident(name) = tree else {
            continue;
        };
        let (type_name, colon) = match (entries.get(at + 1), entries.get(at + 2)) {
            (Some(TokenTree::Ident(word)), Some(TokenTree::Literal(given))) if word == "as" => {
                (given.to_string().trim_matches('"').to_string(), at + 3)
            }
            _ => (name.to_string(), at + 1),
        };
        if !matches!(entries.get(colon), Some(TokenTree::Punct(found)) if found.as_char() == ':')
            || !enum_targets.contains(&type_name.to_lowercase())
        {
            continue;
        }
        let values = entries[colon + 1..]
            .iter()
            .take(2)
            .find_map(|tree| match tree {
                TokenTree::Group(group) if group.delimiter() == Delimiter::Bracket => Some(group),
                _ => None,
            });
        if let Some(values) = values {
            collect(values.stream(), ranges);
        }
    }
}

/// Notes where each `changed_from: "old"` of `tokens` is, with the comma that
/// sets it apart: the one after it, or else the one before. The `enums:`
/// block is left to `collect_values`: a value's directive goes with the
/// migration of its enum, not with the one of its table.
fn collect(tokens: TokenStream, ranges: &mut Vec<Range<usize>>) {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    let skipped = enums_block(&trees).map(proc_macro2::Group::span_open);
    for (at, tree) in trees.iter().enumerate() {
        if let TokenTree::Group(group) = tree {
            let is_enums =
                skipped.is_some_and(|open| open.byte_range() == group.span_open().byte_range());
            if !is_enums {
                collect(group.stream(), ranges);
            }
        } else if let Some(range) = directive_at(&trees, at) {
            ranges.push(range);
        }
    }
}

/// Where the `changed_from: "old"` that starts at the tree `at` is, with the
/// comma that sets it apart.
pub(crate) fn directive_at(trees: &[TokenTree], at: usize) -> Option<Range<usize>> {
    let comma =
        |tree: &TokenTree| matches!(tree, TokenTree::Punct(punct) if punct.as_char() == ',');
    let [
        TokenTree::Ident(word),
        TokenTree::Punct(colon),
        TokenTree::Literal(old),
        after @ ..,
    ] = trees.get(at..)?
    else {
        return None;
    };
    if word != "changed_from" || colon.as_char() != ':' {
        return None;
    }
    let mut range = word.span().byte_range().start..old.span().byte_range().end;
    if let Some(next) = after.first().filter(|tree| comma(tree)) {
        range.end = next.span().byte_range().end;
    } else if let Some(previous) = trees[..at].last().filter(|tree| comma(tree)) {
        range.start = previous.span().byte_range().start;
    }
    Some(range)
}

/// `range` with the blanks that go with it: its whole line when it had it to
/// itself; when it ends with its comma, the blanks that followed, or those
/// before it at the end of a line or of a list.
pub(crate) fn with_its_blanks(source: &str, range: &Range<usize>) -> Range<usize> {
    let (mut start, mut end) = (range.start, range.end);
    // What the line holds before the directive, and after it once the
    // blanks are passed.
    let before = source[..start].rsplit('\n').next().unwrap_or_default();
    let line_start = start.saturating_sub(before.len());
    let after = &source[end..];
    let rest = after.trim_start_matches([' ', '\t']);
    let blanks = after.len().saturating_sub(rest.len());
    let line_end = if rest.starts_with("\r\n") {
        Some(2)
    } else if rest.starts_with('\n') {
        Some(1)
    } else {
        None
    };
    if let Some(line_break) = line_end
        && before.trim().is_empty()
    {
        start = line_start;
        end = end.saturating_add(blanks).saturating_add(line_break);
    } else if source[..end].ends_with(',') {
        if line_end.is_some() || rest.starts_with([']', '}']) {
            start = start.saturating_sub(blanks_at_the_end(before));
        }
        end = end.saturating_add(blanks);
    }
    start..end
}

fn blanks_at_the_end(text: &str) -> usize {
    text.len()
        .saturating_sub(text.trim_end_matches([' ', '\t']).len())
}

/// `source` without `ranges`. A directive that had its line to itself takes
/// the line with it; one cut with the comma after it takes the blanks of one
/// side ([`with_its_blanks`]). Everything else is kept byte for byte.
fn cut(source: &str, ranges: &[Range<usize>]) -> String {
    let mut out = String::with_capacity(source.len());
    let mut kept_from = 0;
    for range in ranges {
        let Range { start, end } = with_its_blanks(source, range);
        // Two directives that share a comma: what is already gone stays gone.
        let start = start.max(kept_from);
        out.push_str(&source[kept_from..start]);
        kept_from = end.max(start);
    }
    out.push_str(&source[kept_from..]);
    out
}

/// Whether `cleared` is `source` less the tokens of `ranges` and nothing
/// else: the last check before a developer's file is rewritten.
fn same_except(source: &str, cleared: &str, ranges: &[Range<usize>]) -> bool {
    let (Ok(before), Ok(after)) = (
        source.parse::<TokenStream>(),
        cleared.parse::<TokenStream>(),
    ) else {
        return false;
    };
    let (mut was, mut is) = (Vec::new(), Vec::new());
    flat_tokens(before, &mut was);
    flat_tokens(after, &mut is);
    let expected = was.iter().filter(|(_, at)| {
        !ranges
            .iter()
            .any(|range| range.start <= at.start && at.end <= range.end)
    });
    expected
        .map(|(text, _)| text)
        .eq(is.iter().map(|(text, _)| text))
}

/// Every token of `tokens`, groups opened up, with where it is.
fn flat_tokens(tokens: TokenStream, out: &mut Vec<(String, Range<usize>)>) {
    for tree in tokens {
        match tree {
            TokenTree::Group(group) => {
                let (open, close) = match group.delimiter() {
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::Brace => ("{", "}"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::None => ("", ""),
                };
                out.push((open.to_string(), group.span_open().byte_range()));
                flat_tokens(group.stream(), out);
                out.push((close.to_string(), group.span_close().byte_range()));
            }
            other => {
                let at = other.span().byte_range();
                out.push((other.to_string(), at));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atomic::tests::TempDir;

    fn model(table: &str) -> Vec<(bool, String)> {
        vec![(false, table.to_string())]
    }

    /// `source` once the migrations of `targets` were applied; `None` when
    /// nothing is to take out.
    fn cleared(source: &str, targets: &[(bool, String)]) -> Option<String> {
        cleared_with(source, targets, &[])
    }

    /// [`cleared`], once the migrations of the enums `enum_targets` were
    /// applied too.
    fn cleared_with(
        source: &str,
        targets: &[(bool, String)],
        enum_targets: &[String],
    ) -> Option<String> {
        let ranges = applied_ranges(source, targets, enum_targets);
        if ranges.is_empty() {
            return None;
        }
        let out = cut(source, &ranges);
        assert!(same_except(source, &out, &ranges), "{out}");
        Some(out)
    }

    // On its own line, the directive goes with its line; the lines around it
    // are the same, byte for byte, comments and odd spacing included.
    #[test]
    fn a_table_directive_on_its_own_line_goes_with_the_line() {
        let source = "// é: kept\nmodel! {\n    Shop,\n    table: \"bakery\",\n    changed_from: \"shop\",\n    pk: id => i32,\n    {\n        title:   text [required],  // odd   spacing\n    }\n}\n";
        let expected = "// é: kept\nmodel! {\n    Shop,\n    table: \"bakery\",\n    pk: id => i32,\n    {\n        title:   text [required],  // odd   spacing\n    }\n}\n";
        assert_eq!(cleared(source, &model("bakery")).as_deref(), Some(expected));
    }

    #[test]
    fn a_table_directive_on_its_own_line_goes_with_a_windows_line_break() {
        let source = "model! {\r\n    Shop,\r\n    table: \"bakery\",\r\n    changed_from: \"shop\",\r\n    pk: id => i32,\r\n    { title: text }\r\n}\r\n";
        let expected = "model! {\r\n    Shop,\r\n    table: \"bakery\",\r\n    pk: id => i32,\r\n    { title: text }\r\n}\r\n";
        assert_eq!(cleared(source, &model("bakery")).as_deref(), Some(expected));
    }

    // Sharing its line: it goes with its comma and the blanks after it.
    #[test]
    fn a_table_directive_in_a_line_goes_with_its_comma() {
        let source = r#"model! { Shop, table: "bakery", changed_from: "shop", pk: id => i32, { title: text } }"#;
        let expected = r#"model! { Shop, table: "bakery", pk: id => i32, { title: text } }"#;
        assert_eq!(cleared(source, &model("bakery")).as_deref(), Some(expected));
    }

    // Last on its line, after `table:`: no blank is left at the end.
    #[test]
    fn a_table_directive_at_the_end_of_a_line_leaves_no_blank() {
        for line_break in ["\n", "\r\n", "  \n"] {
            let file = |directive: &str, line_break: &str| {
                format!(
                    "model! {{\n    Shop,\n    table: \"bakery\",{directive}{line_break}    pk: id => i32,\n    {{ title: text }}\n}}\n"
                )
            };
            assert_eq!(
                cleared(
                    &file(" changed_from: \"shop\",", line_break),
                    &model("bakery")
                ),
                Some(file("", line_break.trim_start_matches(' '))),
                "{line_break:?}"
            );
        }
    }

    // Among the attributes of a field: first, last, alone, before a trailing
    // comma.
    #[test]
    fn a_field_directive_goes_wherever_it_is_among_the_attributes() {
        let cases = [
            (r#"[changed_from: "label", required]"#, "[required]"),
            (r#"[required, changed_from: "label"]"#, "[required]"),
            (
                r#"[required, changed_from: "label", unique]"#,
                "[required, unique]",
            ),
            (r#"[changed_from: "label"]"#, "[]"),
            (r#"[required, changed_from: "label",]"#, "[required,]"),
            (r#"[required , changed_from : "label"]"#, "[required ]"),
        ];
        for (attrs, left) in cases {
            let file = |attrs: &str| {
                format!(
                    r#"model! {{ Shop, table: "shops", pk: id => i32, {{ name: text {attrs}, }} }}"#
                )
            };
            assert_eq!(
                cleared(&file(attrs), &model("shops")),
                Some(file(left)),
                "{attrs}"
            );
        }
    }

    // Two directives in a row: the second has no comma after it and finds
    // before it the one the first already took. Nothing is cut twice.
    #[test]
    fn two_directives_that_share_a_comma_are_each_cut_once() {
        let source = r#"[required, changed_from: "a", changed_from: "b"]"#;
        let mut ranges = Vec::new();
        collect(source.parse().unwrap(), &mut ranges);

        assert_eq!(ranges.len(), 2);
        assert!(ranges[1].start < ranges[0].end, "{ranges:?}");
        let out = cut(source, &ranges);
        assert_eq!(out, "[required, ]");
        assert!(same_except(source, &out, &ranges));
    }

    /// The places `collect` finds in `tokens`, as the text they cover.
    fn found(tokens: &str) -> Vec<&str> {
        let mut ranges = Vec::new();
        collect(tokens.parse().unwrap(), &mut ranges);
        ranges.into_iter().map(|range| &tokens[range]).collect()
    }

    // At either end of the tokens there is nothing before, or nothing after:
    // the directive is still found, with the comma it has.
    #[test]
    fn a_directive_at_either_end_is_found_with_the_comma_it_has() {
        assert_eq!(found(r#"changed_from: "a""#), [r#"changed_from: "a""#]);
        assert_eq!(found(r#"changed_from: "a", x"#), [r#"changed_from: "a","#]);
        assert_eq!(found(r#"x, changed_from: "a""#), [r#", changed_from: "a""#]);
        // Between two commas: the one after it, never both.
        assert_eq!(
            found(r#"x, changed_from: "a", y"#),
            [r#"changed_from: "a","#]
        );
        // What comes before or after isn't a comma: nothing more is taken.
        assert_eq!(found(r#"x changed_from: "a" y"#), [r#"changed_from: "a""#]);
        // Inside a group, at its very start and at its very end.
        assert_eq!(
            found(r#"[changed_from: "a"] { y, changed_from: "b" }"#),
            [r#"changed_from: "a""#, r#", changed_from: "b""#]
        );
    }

    // The three tokens, in this order, and nothing less.
    #[test]
    fn a_directive_missing_a_part_is_not_one() {
        for tokens in [
            "changed_from",
            "changed_from:",
            r#"changed_from "a""#,
            "changed_from: old",
            r#"changed_from = "a""#,
            r#"renamed: "a""#,
            r#""a": changed_from"#,
            "",
        ] {
            assert!(found(tokens).is_empty(), "{tokens:?}");
        }
    }

    // At the very start and at the very end of a file there is no line
    // before, or no line break after.
    #[test]
    fn a_cut_at_the_edges_of_the_file_keeps_the_rest() {
        let whole = |source: &str, part: &str| {
            let start = source.find(part).unwrap();
            cut(source, std::slice::from_ref(&(start..start + part.len())))
        };
        // First line of the file, alone on it: the line goes.
        assert_eq!(
            whole("changed_from: \"a\",\npk", "changed_from: \"a\","),
            "pk"
        );
        assert_eq!(
            whole("  changed_from: \"a\",  \r\npk", "changed_from: \"a\","),
            "pk"
        );
        // Last thing in the file, no line break after it.
        assert_eq!(
            whole("x, changed_from: \"a\"", ", changed_from: \"a\""),
            "x"
        );
        assert_eq!(whole("changed_from: \"a\"", "changed_from: \"a\""), "");
        // Blanks after its comma, then the end of the file: they go with it.
        assert_eq!(
            whole("x changed_from: \"a\",   ", "changed_from: \"a\","),
            "x "
        );
        // Sharing its line with something before: the line stays.
        assert_eq!(
            whole("x changed_from: \"a\",\npk", "changed_from: \"a\","),
            "x\npk"
        );
        // No comma taken: the blanks after it stay.
        assert_eq!(
            whole("[changed_from: \"a\"  ]", "changed_from: \"a\""),
            "[  ]"
        );
    }

    // A place wholly inside what is already gone changes nothing.
    #[test]
    fn a_range_inside_one_already_cut_changes_nothing() {
        assert_eq!(cut("abcdef", &[1..4, 2..3]), "aef");
        assert_eq!(cut("abcdef", std::slice::from_ref(&(1..4))), "aef");
    }

    // What is left is still a model, the same one less its directives.
    #[test]
    fn every_directive_of_the_model_goes_and_the_model_still_reads() {
        let source = r#"model! {
    Book,
    table: "novels",
    changed_from: "books",
    pk: id => i32,
    enums: { Genre: [A, B] },
    {
        title: text [required, changed_from: "name"],
        styles: checkbox [enum(Genre), changed_from: "genres"],
    }
}
"#;
        let out = cleared(source, &model("novels")).unwrap();
        assert!(!out.contains("changed_from"), "{out}");
        let read = crate::migration::parse_model_from_source(&out)
            .unwrap()
            .unwrap();
        assert_eq!(read.schema.table_name, "novels");
        assert!(read.renames.is_empty());
        assert_eq!(read.lists[0].table_name, "novels_styles");
        assert_eq!(out.lines().count(), source.lines().count() - 1);
    }

    // The migration applied is the one of a list field's table: its
    // directive is in the file of the model that owns it.
    #[test]
    fn a_list_table_clears_the_model_that_owns_it() {
        let source = r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [A] }, { styles: checkbox [enum(Genre), changed_from: "genres"] } }"#;
        let out = cleared(source, &model("books_styles")).unwrap();
        assert!(!out.contains("changed_from"), "{out}");
        assert_eq!(cleared(source, &model("books_genres")), None);
    }

    // Nothing was applied for this table: its file isn't touched. A model is
    // not an extension of the same name, nor the other way round.
    #[test]
    fn only_the_tables_just_migrated_are_cleared() {
        let shop = r#"model! { Shop, table: "bakery", changed_from: "shop", pk: id => i32, { title: text } }"#;
        assert_eq!(cleared(shop, &model("shop")), None);
        assert_eq!(cleared(shop, &model("other")), None);
        assert_eq!(cleared(shop, &[]), None);
        assert_eq!(cleared(shop, &[(true, "bakery".to_string())]), None);

        let extension =
            r#"extend! { table: "eihwaz_users", fields: { bio: text [changed_from: "about"] } }"#;
        assert_eq!(cleared(extension, &model("eihwaz_users")), None);
        assert_eq!(
            cleared(extension, &[(true, "eihwaz_users".to_string())]).as_deref(),
            Some(r#"extend! { table: "eihwaz_users", fields: { bio: text [] } }"#)
        );
    }

    // Two blocks of one file: only the one of the table migrated loses its
    // directive.
    #[test]
    fn one_block_of_a_file_is_cleared_without_the_other() {
        let source = r#"extend! { table: "eihwaz_users", fields: { bio: text [changed_from: "about"] } }
extend! { table: "eihwaz_groups", fields: { note: text [changed_from: "memo"] } }
"#;
        let out = cleared(source, &[(true, "eihwaz_groups".to_string())]).unwrap();
        assert!(out.contains(r#"changed_from: "about""#), "{out}");
        assert!(!out.contains("memo"), "{out}");
    }

    // The words elsewhere than in a directive: a field of that name, a label
    // that quotes it, a comment. None of them goes.
    #[test]
    fn the_words_outside_a_directive_stay() {
        let source = r#"// changed_from: "x",
model! { Shop, table: "shops", pk: id => i32, { changed_from: text [label: "changed_from: \"x\""], } }"#;
        assert_eq!(cleared(source, &model("shops")), None);
    }

    // A file that isn't Rust, or without anything to take out: left alone.
    #[test]
    fn a_file_that_cannot_be_read_is_left_alone() {
        assert_eq!(cleared("model! { Shop, table: ", &model("shops")), None);
        assert_eq!(
            cleared(
                r#"model! { Shop, table: "shops", pk: id => i32, { title: text } }"#,
                &model("shops")
            ),
            None
        );
    }

    // The last check: anything but the directives missing, added or changed
    // is refused.
    #[test]
    fn a_file_that_lost_anything_else_is_refused() {
        let source = r#"model! { Shop, table: "bakery", changed_from: "shop", pk: id => i32, { title: text } }"#;
        let ranges = applied_ranges(source, &model("bakery"), &[]);
        let good = cut(source, &ranges);

        assert!(same_except(source, &good, &ranges));
        assert!(same_except(
            source,
            &good.replace("{ title", "{   title"),
            &ranges
        ));
        assert!(!same_except(source, source, &ranges));
        assert!(!same_except(
            source,
            &good.replace("title", "titre"),
            &ranges
        ));
        assert!(!same_except(
            source,
            &good.replace("pk: id => i32, ", ""),
            &ranges
        ));
        assert!(!same_except(source, &format!("{good} x"), &ranges));
        assert!(!same_except(source, "model! { Shop", &ranges));
        assert!(!same_except(source, &good, &[]));
    }

    // From the folder: the files concerned, in order, and only `.rs` ones.
    #[test]
    fn the_files_of_the_folder_are_read_and_only_the_cleared_ones_returned() {
        let dir = TempDir::new();
        let shop = r#"model! { Shop, table: "bakery", changed_from: "shop", pk: id => i32, { title: text } }"#;
        let plain = r#"model! { Plat, table: "plats", pk: id => i32, { nom: text } }"#;
        let cafe = shop.replace("bakery", "cafe");
        for (name, content) in [
            ("shop.rs", shop),
            ("plat.rs", plain),
            ("notes.txt", shop),
            ("other.rs", cafe.as_str()),
        ] {
            fs::write(dir.join(name), content).unwrap();
        }
        let folder = dir.path().to_str().unwrap();

        let files = cleared_files(folder, &model("bakery"), &[]).unwrap();

        assert_eq!(files.len(), 1);
        assert_eq!(files[0].0, dir.join("shop.rs"));
        assert_eq!(
            files[0].1,
            r#"model! { Shop, table: "bakery", pk: id => i32, { title: text } }"#
        );
        assert!(cleared_files(&format!("{folder}/missing"), &model("bakery"), &[]).is_err());
    }

    fn texts(tokens: TokenStream) -> Vec<String> {
        let mut out = Vec::new();
        flat_tokens(tokens, &mut out);
        out.into_iter().map(|(text, _)| text).collect()
    }

    // Each delimiter is written as itself, opening and closing, and what is
    // inside comes between; `same_except` alone could not tell `(` from `[`,
    // the two sides being read the same way.
    #[test]
    fn a_group_is_opened_with_its_own_delimiters() {
        let source = "f(a) { b } [c, d]";
        assert_eq!(
            texts(source.parse().unwrap()),
            ["f", "(", "a", ")", "{", "b", "}", "[", "c", ",", "d", "]"]
        );
    }

    // The migration of an enum applied: the directives of its values go, the
    // brackets they leave are read as nothing. The table's own directive
    // stays: its rename was not applied (set aside), it is asked again.
    #[test]
    fn an_applied_enum_loses_the_directives_of_its_values_only() {
        let source = "model! { Book, table: \"books\", changed_from: \"novels\", pk: id => i32, enums: { Genre: [Roman [changed_from: \"Poesie\"], Policier], Mood: [Happy [changed_from: \"Glad\"]] }, { genre: choice [enum(Genre), required], mood: choice [enum(Mood), required] } }";
        let expected = "model! { Book, table: \"books\", changed_from: \"novels\", pk: id => i32, enums: { Genre: [Roman [], Policier], Mood: [Happy [changed_from: \"Glad\"]] }, { genre: choice [enum(Genre), required], mood: choice [enum(Mood), required] } }";
        assert_eq!(
            cleared_with(source, &[], &["genre".to_string()]).as_deref(),
            Some(expected)
        );
        let parsed = syn::parse_str::<syn::File>(expected).unwrap();
        let mut models = MacroCollector::<ModelInput>::new("model");
        models.visit_file(&parsed);
        let model = models.found.pop().unwrap().unwrap();
        assert!(
            model.enums[0]
                .variants
                .iter()
                .all(|v| v.changed_from.is_none())
        );
    }

    // The migration of a table applied: its directives go, those of the
    // values of its enums wait for the migration of the enum.
    #[test]
    fn an_applied_table_keeps_the_directives_of_its_enum_values() {
        let source = "model! { Book, table: \"books\", changed_from: \"novels\", pk: id => i32, enums: { Genre: [Roman [changed_from: \"Poesie\"]] }, { genre: choice [enum(Genre), required] } }";
        let expected = "model! { Book, table: \"books\", pk: id => i32, enums: { Genre: [Roman [changed_from: \"Poesie\"]] }, { genre: choice [enum(Genre), required] } }";
        assert_eq!(cleared(source, &model("books")).as_deref(), Some(expected));
        assert_eq!(
            cleared_with(source, &model("books"), &["genre".to_string()]).as_deref(),
            Some(
                "model! { Book, table: \"books\", pk: id => i32, enums: { Genre: [Roman []] }, { genre: choice [enum(Genre), required] } }"
            )
        );
    }

    // An `extend!{}` block declares its enums the same way.
    #[test]
    fn an_applied_enum_of_an_extend_block_loses_its_directives() {
        let source = "extend! { table: \"eihwaz_users\", enums: { Etat: [Actif [changed_from: \"Ouvert\"], Clos] }, fields: { etat: choice [enum(Etat), required] } }";
        let expected = "extend! { table: \"eihwaz_users\", enums: { Etat: [Actif [], Clos] }, fields: { etat: choice [enum(Etat), required] } }";
        assert_eq!(
            cleared_with(source, &[], &["etat".to_string()]).as_deref(),
            Some(expected)
        );
    }

    // A group with no delimiter (what a macro leaves around an expression)
    // opens and closes on empty text.
    #[test]
    fn a_group_without_delimiter_adds_empty_tokens() {
        let inner: TokenStream = "a b".parse().unwrap();
        let tokens: TokenStream = [TokenTree::Group(proc_macro2::Group::new(
            Delimiter::None,
            inner,
        ))]
        .into_iter()
        .collect();
        assert_eq!(texts(tokens), ["", "a", "b", ""]);
    }

    // Where a token is, a group included: from its opening to its closing.
    #[test]
    fn tokens_keep_their_place_in_the_source() {
        let mut out = Vec::new();
        flat_tokens("ab (cd)".parse().unwrap(), &mut out);
        assert_eq!(
            out,
            [
                ("ab".to_string(), 0..2),
                ("(".to_string(), 3..4),
                ("cd".to_string(), 4..6),
                (")".to_string(), 6..7),
            ]
        );
    }

    /// What `collect_values` notes in `tokens` for the enums `targets`.
    fn values_found<'a>(tokens: &'a str, targets: &[&str]) -> Vec<&'a str> {
        let targets: Vec<String> = targets.iter().map(|name| name.to_string()).collect();
        let mut ranges = Vec::new();
        collect_values(tokens.parse().unwrap(), &targets, &mut ranges);
        ranges.into_iter().map(|range| &tokens[range]).collect()
    }

    // The values of an enum are the bracket after its name, its type left
    // aside; any other group there is no list of values, and what it holds
    // is not read as one.
    #[test]
    fn only_a_bracket_after_the_name_of_an_enum_holds_its_values() {
        let directive = r#"changed_from: "Poesie""#;
        let enums = |entry: &str| format!("enums: {{ {entry} }}");

        assert_eq!(
            values_found(&enums(&format!("Genre: [Roman [{directive}]]")), &["genre"]),
            [directive]
        );
        // A type between the name and the bracket: the bracket is still found.
        assert_eq!(
            values_found(
                &enums(&format!("Genre: i32 [Roman [{directive}]]")),
                &["genre"]
            ),
            [directive]
        );
        for opening_group in ["{", "("] {
            let closing = if opening_group == "{" { "}" } else { ")" };
            let entry = format!("Genre: {opening_group} Roman [{directive}] {closing}");
            assert!(
                values_found(&enums(&entry), &["genre"]).is_empty(),
                "{entry}"
            );
        }
        // The other side: not an enum of the targets, and no targets at all.
        let source = enums(&format!("Genre: [Roman [{directive}]]"));
        assert!(values_found(&source, &["mood"]).is_empty());
        assert!(values_found(&source, &[]).is_empty());
    }
}
