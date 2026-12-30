//! Where a `changed_from` is written in the text of a macro.
use std::ops::Range;

use proc_macro2::{Delimiter, TokenStream, TokenTree};

use crate::migration::up::apply::{directive_at, with_its_blanks};

/// A piece of text to put in place of `at`; without text, what is there is
/// taken out, with its blanks.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Edit {
    pub(super) at: Range<usize>,
    pub(super) text: String,
}

/// `source` once every edit is made.
pub(super) fn edited(source: &str, edits: &[Edit]) -> Option<String> {
    let mut edits: Vec<&Edit> = edits.iter().collect();
    edits.sort_by_key(|edit| edit.at.start);
    let mut out = String::with_capacity(source.len());
    let mut kept_from = 0;
    for edit in edits {
        source.get(edit.at.clone())?;
        let at = match edit.text.is_empty() {
            true => with_its_blanks(source, &edit.at),
            false => edit.at.clone(),
        };
        out.push_str(source.get(kept_from..at.start)?);
        out.push_str(&edit.text);
        kept_from = at.end;
    }
    out.push_str(source.get(kept_from..)?);
    Some(out)
}

/// The trees that follow the name written at the byte `start`, wherever it is
/// in `tokens`.
fn after_the_name(tokens: TokenStream, start: usize) -> Option<Vec<TokenTree>> {
    let mut trees = tokens.into_iter();
    while let Some(tree) = trees.next() {
        match tree {
            TokenTree::Ident(name) if name.span().byte_range().start == start => {
                return Some(trees.collect());
            }
            TokenTree::Group(group) => {
                if let Some(found) = after_the_name(group.stream(), start) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

/// Says that the field, or the value of an enum, named at the byte `start`
/// had the name `before`; without one, it says nothing any more.
pub(super) fn on_name(
    tokens: &TokenStream,
    start: usize,
    name: &str,
    before: Option<&str>,
) -> Option<Edit> {
    let after = after_the_name(tokens.clone(), start)?;
    let Some(before) = before else {
        let end = after
            .iter()
            .position(|tree| matches!(tree, TokenTree::Punct(comma) if comma.as_char() == ','))
            .unwrap_or(after.len());
        return after[..end].iter().find_map(|tree| match tree {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Bracket => {
                taken_out(&group.stream().into_iter().collect::<Vec<_>>())
            }
            _ => None,
        });
    };
    let directive = format!("changed_from: {before:?}");
    // What is said of the name ends at its comma, or in its brackets.
    let mut end = start.checked_add(name.len())?;
    for tree in &after {
        match tree {
            TokenTree::Punct(comma) if comma.as_char() == ',' => break,
            TokenTree::Group(group) if group.delimiter() == Delimiter::Bracket => {
                return Some(in_brackets(group, before, &directive));
            }
            // Without a comma, the next name follows.
            TokenTree::Ident(_) if ends_a_value(&after, tree) => break,
            tree => end = tree.span().byte_range().end,
        }
    }
    Some(Edit {
        at: end..end,
        text: format!(" [{directive}]"),
    })
}

/// Whether `tree` is the name after one that is not followed by a comma:
/// it comes neither first after `:` nor after `=`.
fn ends_a_value(after: &[TokenTree], tree: &TokenTree) -> bool {
    let start = tree.span().byte_range().start;
    let position = after
        .iter()
        .position(|other| other.span().byte_range().start == start);
    match position {
        Some(0) => true,
        Some(index) => !matches!(&after[index - 1], TokenTree::Punct(_)),
        None => false,
    }
}

fn in_brackets(group: &proc_macro2::Group, before: &str, directive: &str) -> Edit {
    let trees: Vec<TokenTree> = group.stream().into_iter().collect();
    if let Some(value) = given(&trees) {
        return Edit {
            at: value,
            text: format!("{before:?}"),
        };
    }
    let (at, text) = match trees.last() {
        None => (group.span_open().byte_range().end, directive.to_string()),
        Some(TokenTree::Punct(comma)) if comma.as_char() == ',' => {
            (comma.span().byte_range().end, format!(" {directive}"))
        }
        Some(last) => (last.span().byte_range().end, format!(", {directive}")),
    };
    Edit { at: at..at, text }
}

/// Where the name a `changed_from` of `trees` gives is.
fn given(trees: &[TokenTree]) -> Option<Range<usize>> {
    trees.windows(3).find_map(|window| match window {
        [
            TokenTree::Ident(word),
            TokenTree::Punct(_),
            TokenTree::Literal(old),
        ] if word == "changed_from" => Some(old.span().byte_range()),
        _ => None,
    })
}

/// Takes out the `changed_from` of `trees`.
fn taken_out(trees: &[TokenTree]) -> Option<Edit> {
    (0..trees.len())
        .find_map(|at| directive_at(trees, at))
        .map(|at| Edit {
            at,
            text: String::new(),
        })
}

/// Says that the table of a `model!{}` had the name `before`; without one,
/// it says nothing any more.
pub(super) fn on_table(tokens: &TokenStream, before: Option<&str>) -> Option<Edit> {
    let trees: Vec<TokenTree> = tokens.clone().into_iter().collect();
    let Some(before) = before else {
        return taken_out(&trees);
    };
    if let Some(value) = given(&trees) {
        return Some(Edit {
            at: value,
            text: format!("{before:?}"),
        });
    }
    let end = trees.windows(4).find_map(|window| match window {
        [
            TokenTree::Ident(word),
            TokenTree::Punct(_),
            TokenTree::Literal(_),
            TokenTree::Punct(comma),
        ] if word == "table" => Some(comma.span().byte_range().end),
        _ => None,
    })?;
    Some(Edit {
        at: end..end,
        text: format!(" changed_from: {before:?},"),
    })
}
