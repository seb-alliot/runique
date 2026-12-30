use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use proc_macro2::TokenStream;
use runique_dsl::{
    ast::{EnumBackingType, EnumDef, FormFieldAttr, FormFieldDecl, ModelInput},
    extend::ExtendDsl,
};
use syn::visit::Visit;

use super::edits::{Edit, edited, on_name, on_table};
use crate::{
    migration::{
        builder_data::read::{
            collect_data::models::{MacroCollector, rust_tree::rust_tree},
            treat::decl_to_column,
        },
        builder_rollback::snapshots::{EnumValueBefore, NameBefore, NamesBefore},
        data::enum_type::written_name,
    },
    utils::Refusal,
};

/// The entity files with their `changed_from`, and what no model has any
/// more.
#[derive(Debug, Default)]
pub(crate) struct PutBack {
    pub(crate) files: Vec<(PathBuf, String)>,
    /// The names nothing was found for, or that would not read back.
    pub(crate) left_out: NamesBefore,
}

/// The tokens of a macro call, as they are written.
struct Raw(TokenStream);

impl syn::parse::Parse for Raw {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        Ok(Self(input.parse()?))
    }
}

/// Puts back in the files of `entities_path` the names of `names`.
pub(crate) fn put_back(entities_path: &str, names: &NamesBefore) -> Result<PutBack> {
    let mut left_out = names.clone();
    let mut files = Vec::new();
    if names.is_empty() {
        return Ok(PutBack::default());
    }
    for path in rust_tree(Path::new(entities_path))? {
        let source = fs::read_to_string(&path).with_context(|| {
            Refusal::new(
                runique_i18n::keys::cli::makemigrations::error::CANNOT_READ_FILE,
                [path.display()],
            )
        })?;
        let (content, placed) = given_back(&source, edits_of(&source, names));
        for name in &placed {
            left_out.remove(name);
        }
        if content != source {
            files.push((path, content));
        }
    }
    Ok(PutBack { files, left_out })
}

/// The calls of the macro `name` in `source`.
fn macros(source: &str, name: &'static str) -> Vec<TokenStream> {
    let Ok(file) = syn::parse_str::<syn::File>(source) else {
        return Vec::new();
    };
    let mut collector = MacroCollector::<Raw>::new(name);
    collector.visit_file(&file);
    collector
        .found
        .into_iter()
        .flatten()
        .map(|Raw(tokens)| tokens)
        .collect()
}

/// Whether every model and every block of `source` is still one.
fn reads_back(source: &str) -> bool {
    syn::parse_str::<syn::File>(source).is_ok()
        && macros(source, "model")
            .into_iter()
            .all(|tokens| syn::parse2::<ModelInput>(tokens).is_ok())
        && macros(source, "extend")
            .into_iter()
            .all(|tokens| syn::parse2::<ExtendDsl>(tokens).is_ok())
}

/// `source` with the names of `found`, and those it could take. All of them
/// are tried first: two names that swapped only read back together.
fn given_back(source: &str, found: Vec<(Option<Edit>, Found)>) -> (String, Vec<Found>) {
    let with = |edits: &[Edit]| edited(source, edits).filter(|content| reads_back(content));
    let edits: Vec<Edit> = found.iter().filter_map(|(edit, _)| edit.clone()).collect();
    if let Some(content) = with(&edits) {
        return (content, found.into_iter().map(|(_, name)| name).collect());
    }
    let (mut content, mut kept, mut placed) = (source.to_string(), Vec::new(), Vec::new());
    for (edit, name) in found {
        if let Some(edit) = edit {
            kept.push(edit);
            match with(&kept) {
                Some(next) => content = next,
                None => {
                    kept.pop();
                    continue;
                }
            }
        }
        placed.push(name);
    }
    (content, placed)
}

/// What to write in `source` for each name found there.
fn edits_of(source: &str, names: &NamesBefore) -> Vec<(Option<Edit>, Found)> {
    let mut edits = Edits {
        names,
        found: Vec::new(),
    };
    for tokens in macros(source, "model") {
        if let Ok(model) = syn::parse2::<ModelInput>(tokens.clone()) {
            edits.of_model(&tokens, &model);
        }
    }
    for tokens in macros(source, "extend") {
        if let Ok(block) = syn::parse2::<ExtendDsl>(tokens.clone()) {
            edits.of_fields(&tokens, &block.table, &block.fields, &block.enums);
            edits.of_enums(&tokens, &block.enums);
        }
    }
    edits.found
}

/// A name a model has.
enum Found {
    Table(NameBefore),
    Column(String, NameBefore),
    Value(EnumValueBefore),
}

impl NamesBefore {
    fn remove(&mut self, found: &Found) {
        match found {
            Found::Table(name) => self.tables.retain(|held| held != name),
            Found::Column(table, name) => self
                .columns
                .retain(|(of, held)| of != table || held != name),
            Found::Value(value) => self.values.retain(|held| held != value),
        }
    }
}

struct Edits<'a> {
    names: &'a NamesBefore,
    /// Without an edit, the model already says the name.
    found: Vec<(Option<Edit>, Found)>,
}

impl Edits<'_> {
    fn of_model(&mut self, tokens: &TokenStream, model: &ModelInput) {
        // Under a `changed_from` no migration applied yet, the snapshots
        // still have the name it gives.
        let table = model.changed_from.as_deref().unwrap_or(&model.table);
        let renamed = self.names.tables.iter().find(|name| name.now == table);
        if let Some(name) = renamed
            && let Some(edit) = on_table(tokens, unless(&name.before, &model.table))
        {
            self.found.push((Some(edit), Found::Table(name.clone())));
        }
        let table_before = renamed.map_or(table, |name| &name.before);
        for list in &model.lists {
            self.of_list(tokens, list, table, table_before);
        }
        self.of_fields(tokens, table, &model.form_fields, &model.enums);
        self.of_enums(tokens, &model.enums);
    }

    /// A list field has its own table, named after its model and itself.
    fn of_list(
        &mut self,
        tokens: &TokenStream,
        list: &FormFieldDecl,
        table: &str,
        table_before: &str,
    ) {
        let written = list.name.to_string();
        let field = changed_from(list).unwrap_or(&written);
        let own = format!("{table}_{field}");
        let Some(name) = self.names.tables.iter().find(|name| name.now == own) else {
            return;
        };
        let before = name
            .before
            .strip_prefix(table_before)
            .and_then(|rest| rest.strip_prefix('_'));
        let Some(before) = before else {
            return;
        };
        let name = Found::Table(name.clone());
        match before == field {
            true => self.found.push((None, name)),
            false => self.on_field(tokens, list, unless(before, &written), name),
        }
    }

    fn of_fields(
        &mut self,
        tokens: &TokenStream,
        table: &str,
        fields: &[FormFieldDecl],
        enums: &[EnumDef],
    ) {
        for field in fields {
            let written = decl_to_column(field, enums).name;
            let column = changed_from(field).unwrap_or(&written);
            let renamed = self
                .names
                .columns
                .iter()
                .find(|(of, name)| of == table && name.now == *column);
            if let Some((of, name)) = renamed {
                let found = Found::Column(of.clone(), name.clone());
                self.on_field(tokens, field, unless(&name.before, &written), found);
            }
        }
    }

    fn on_field(
        &mut self,
        tokens: &TokenStream,
        field: &FormFieldDecl,
        before: Option<&str>,
        name: Found,
    ) {
        let written = field.name.to_string();
        let start = field.name.span().byte_range().start;
        if let Some(edit) = on_name(tokens, start, &written, before) {
            self.found.push((Some(edit), name));
        }
    }

    fn of_enums(&mut self, tokens: &TokenStream, enums: &[EnumDef]) {
        for declared in enums {
            if !matches!(declared.backing_type, EnumBackingType::Auto) {
                continue;
            }
            let name = written_name(&match &declared.given_name {
                Some(given) => format!("\"{given}\""),
                None => declared.name.to_string(),
            });
            for variant in &declared.variants {
                let written = variant.db_str();
                let value = variant.changed_from.as_ref().unwrap_or(&written);
                let renamed = self
                    .names
                    .values
                    .iter()
                    .find(|held| held.name == name && held.value.now == *value);
                if let Some(held) = renamed {
                    let start = variant.name.span().byte_range().start;
                    let identifier = variant.name.to_string();
                    if let Some(edit) = on_name(
                        tokens,
                        start,
                        &identifier,
                        unless(&held.value.before, &written),
                    ) {
                        self.found.push((Some(edit), Found::Value(held.clone())));
                    }
                }
            }
        }
    }
}

/// `before`, unless the model has that name already.
fn unless<'a>(before: &'a str, written: &str) -> Option<&'a str> {
    (before != written).then_some(before)
}

fn changed_from(field: &FormFieldDecl) -> Option<&String> {
    field.attrs.iter().find_map(|attribute| match attribute {
        FormFieldAttr::ChangedFrom(old) => Some(old),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atomic::tests::TempDir;

    fn name(now: &str, before: &str) -> NameBefore {
        NameBefore {
            now: now.into(),
            before: before.into(),
        }
    }

    fn given(source: &str, names: &NamesBefore) -> (Option<String>, NamesBefore) {
        let dir = TempDir::new();
        fs::write(dir.path().join("book.rs"), source).unwrap();
        let mut put = put_back(dir.path().to_str().unwrap(), names).unwrap();
        assert!(put.files.len() <= 1);
        (put.files.pop().map(|(_, content)| content), put.left_out)
    }

    // The model asks for the name the rollback gives back: nothing is left
    // to rename.
    #[test]
    fn a_name_that_is_back_already_loses_its_directive() {
        let names = NamesBefore {
            tables: vec![name("novels", "books")],
            columns: vec![("novels".into(), name("name", "title"))],
            values: Vec::new(),
        };
        let (content, left_out) = given(
            r#"model! { Book, table: "books", changed_from: "novels", pk: id => i32, { title: text [required, changed_from: "name"], } }"#,
            &names,
        );
        assert_eq!(
            content.as_deref(),
            Some(r#"model! { Book, table: "books", pk: id => i32, { title: text [required], } }"#)
        );
        assert!(left_out.is_empty());
    }

    // A value can't come from one the enum still has: that name is told, and
    // the others are written.
    #[test]
    fn a_name_that_can_not_be_written_leaves_the_others() {
        let value = EnumValueBefore {
            name: "genre".into(),
            value: name("Tale", "Roman"),
        };
        let names = NamesBefore {
            tables: Vec::new(),
            columns: vec![
                ("books".into(), name("title", "name")),
                ("books".into(), name("gone", "lost")),
            ],
            values: vec![value.clone()],
        };
        let (content, left_out) = given(
            r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Tale, Roman] }, { title: text [required], genre: choice [enum(Genre), required], } }"#,
            &names,
        );
        assert_eq!(
            content.as_deref(),
            Some(
                r#"model! { Book, table: "books", pk: id => i32, enums: { Genre: [Tale, Roman] }, { title: text [required, changed_from: "name"], genre: choice [enum(Genre), required], } }"#
            )
        );
        assert_eq!(
            left_out,
            NamesBefore {
                tables: Vec::new(),
                columns: vec![("books".into(), name("gone", "lost"))],
                values: vec![value],
            }
        );
    }
}
