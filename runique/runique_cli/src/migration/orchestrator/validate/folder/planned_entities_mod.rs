use std::collections::HashSet;

use crate::migration::builder_data::read::collect_data::EntitiesFolder;

/// The `mod.rs` of the entities folder once every file of the folder and of
/// its sub-folders is declared as a module of the folder, or `None` when
/// there is nothing to write: no `mod.rs` and no file, or a `mod.rs` already
/// as it should be. Works on what the read read, never on the disk.
///
/// A file of the folder is declared `pub mod <name>;` when nothing declares
/// it yet. A file of a sub-folder is declared `#[path = "<path>"]` then
/// `pub mod <name>;`: a sub-folder is no module, its files are modules of the
/// entities folder, so a key from one finds another by `super::<name>`, and
/// a sub-folder may carry the name of a file. These declarations of a
/// sub-folder's files belong to `makemigrations`: they are taken away and
/// written again, after the rest. A `mod <name>;` without `#[path]` whose file
/// is gone (`<name>.rs`, `<name>/mod.rs`) is taken away, with the attributes
/// and doc comments above it: it couldn't be built. The rest of the file is
/// kept as it is.
pub(crate) fn planned_entities_mod(folder: &EntitiesFolder) -> Option<String> {
    let current = folder.declarations.as_deref();
    let modules = folder.modules();
    if current.is_none() && modules.is_empty() {
        return None;
    }

    // What is kept of the current `mod.rs`, and the names it declares.
    let lines: Vec<&str> = current.unwrap_or_default().lines().collect();
    let mut kept: Vec<&str> = Vec::new();
    let mut declared: HashSet<&str> = HashSet::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        if let Some(path) = path_attribute(line) {
            let next = lines.get(index + 1).copied().and_then(mod_name);
            if next.is_some() && in_sub_folder(path) {
                index += 2;
                continue;
            }
        }
        if let Some(name) = mod_name(line) {
            let with_path = kept.last().copied().and_then(path_attribute).is_some();
            let gone =
                !folder.holds(&format!("{name}.rs")) && !folder.holds(&format!("{name}/mod.rs"));
            if !with_path && gone {
                while kept.last().is_some_and(|above| above_item(above)) {
                    kept.pop();
                }
                index += 1;
                continue;
            }
            declared.insert(name);
        }
        kept.push(line);
        index += 1;
    }
    while kept.last().is_some_and(|line| line.trim().is_empty()) {
        kept.pop();
    }

    // The declarations to write after it.
    let mut added: Vec<String> = Vec::new();
    for module in modules.iter().filter(|module| !module.contains('/')) {
        let name = module.trim_end_matches(".rs");
        if !declared.contains(name) {
            added.push(format!("pub mod {};", ident(name)));
        }
    }
    for module in modules.iter().filter(|module| module.contains('/')) {
        let name = module
            .rsplit('/')
            .next()
            .unwrap_or(module)
            .trim_end_matches(".rs");
        added.push(format!("#[path = \"{module}\"]"));
        added.push(format!("pub mod {};", ident(name)));
    }

    let mut planned = kept.join("\n");
    for line in added {
        if !planned.is_empty() {
            planned.push('\n');
        }
        planned.push_str(&line);
    }
    if !planned.is_empty() {
        planned.push('\n');
    }
    (current != Some(planned.as_str())).then_some(planned)
}

/// The name a `mod <name>;` line declares, whatever its visibility, a
/// comment after it aside; `r#` taken off a raw name.
fn mod_name(line: &str) -> Option<&str> {
    let code = line.split("//").next().unwrap_or_default().trim();
    let code = match code.strip_prefix("pub") {
        Some(rest) if rest.starts_with('(') => rest.split_once(')')?.1,
        Some(rest) if rest.starts_with(char::is_whitespace) => rest,
        Some(_) => return None,
        None => code,
    }
    .trim_start();
    let rest = code.strip_prefix("mod")?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let name = rest.trim().strip_suffix(';')?.trim_end();
    let name = name.strip_prefix("r#").unwrap_or(name);
    let valid = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    valid.then_some(name)
}

/// The path of a `#[path = "<path>"]` line.
fn path_attribute(line: &str) -> Option<&str> {
    let rest = line.trim().strip_prefix("#[path")?.trim_start();
    let rest = rest.strip_prefix('=')?.trim();
    let rest = rest.strip_suffix(']')?.trim_end();
    rest.strip_prefix('"')?.strip_suffix('"')
}

/// A path to a `.rs` file of a sub-folder of the entities folder: relative,
/// under a folder, never out of it.
fn in_sub_folder(path: &str) -> bool {
    let path = path.replace('\\', "/");
    let parts: Vec<&str> = path.split('/').collect();
    path.ends_with(".rs")
        && parts.len() > 1
        && parts
            .iter()
            .all(|part| !part.is_empty() && *part != "." && *part != "..")
}

/// An attribute or a doc comment, which belongs to the item under it.
fn above_item(line: &str) -> bool {
    let line = line.trim();
    (line.starts_with("#[") && !line.starts_with("#![")) || line.starts_with("///")
}

/// `name` as it is written after `mod`: a keyword is written raw.
fn ident(name: &str) -> String {
    match syn::parse_str::<syn::Ident>(name) {
        Ok(_) => name.to_string(),
        Err(_) => format!("r#{name}"),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn folder(declarations: Option<&str>, files: &[&str]) -> EntitiesFolder {
        EntitiesFolder {
            path: "src/entities".into(),
            declarations: declarations.map(str::to_string),
            files: files
                .iter()
                .map(|file| PathBuf::from("src/entities").join(file))
                .collect(),
        }
    }

    #[test]
    fn nothing_is_planned_without_a_mod_and_without_a_file() {
        assert!(planned_entities_mod(&folder(None, &[])).is_none());
    }

    // Without a `mod.rs`, every file is declared: those of the folder by
    // their name, those of the sub-folders by their path, at any depth.
    #[test]
    fn without_a_mod_every_file_is_declared() {
        let planned = planned_entities_mod(&folder(
            None,
            &[
                "post.rs",
                "users/admin/role.rs",
                "users/author.rs",
                "users/mod.rs",
            ],
        ))
        .unwrap();

        assert_eq!(
            planned,
            "pub mod post;\n\
             #[path = \"users/admin/role.rs\"]\n\
             pub mod role;\n\
             #[path = \"users/author.rs\"]\n\
             pub mod author;\n"
        );
    }

    // What the developer wrote is kept; a file already declared, whatever
    // its visibility or a comment after it, is not declared again.
    #[test]
    fn what_is_written_is_kept_and_a_declared_file_not_declared_again() {
        let current = "//! The entities.\n\
                       pub mod post; // the posts\n\
                       pub(crate) mod tag;\n\
                       \n\
                       pub use post::Entity as Post;\n";
        let planned =
            planned_entities_mod(&folder(Some(current), &["post.rs", "tag.rs", "note.rs"]))
                .unwrap();

        assert_eq!(planned, format!("{current}pub mod note;\n"));
    }

    // A `mod.rs` already as it should be is left alone: a run that changes
    // nothing writes nothing, and the declarations of the sub-folders don't
    // move from one run to the next.
    #[test]
    fn a_mod_already_as_it_should_be_is_left_alone() {
        let files = ["post.rs", "users/author.rs"];
        let planned = planned_entities_mod(&folder(None, &files)).unwrap();

        assert!(planned_entities_mod(&folder(Some(&planned), &files)).is_none());
    }

    // A file moved to a sub-folder is declared by its new path; its former
    // `mod`, whose file is gone, is taken away with its attribute and its
    // doc comment. A file of a sub-folder taken away loses its declaration.
    #[test]
    fn a_moved_or_removed_file_loses_its_former_declaration() {
        let current = "pub mod post;\n\
                       /// The authors.\n\
                       #[allow(dead_code)]\n\
                       pub mod author;\n\
                       #[path = \"blog/draft.rs\"]\n\
                       pub mod draft;\n";
        let planned =
            planned_entities_mod(&folder(Some(current), &["post.rs", "users/author.rs"])).unwrap();

        assert_eq!(
            planned,
            "pub mod post;\n\
             #[path = \"users/author.rs\"]\n\
             pub mod author;\n"
        );
    }

    // A sub-folder may carry the name of a file of the folder: it is no
    // module, so `users.rs` and `users/author.rs` stand side by side.
    #[test]
    fn a_sub_folder_may_carry_the_name_of_a_file() {
        let planned =
            planned_entities_mod(&folder(None, &["users.rs", "users/author.rs"])).unwrap();

        assert_eq!(
            planned,
            "pub mod users;\n\
             #[path = \"users/author.rs\"]\n\
             pub mod author;\n"
        );
    }

    // A `mod` of a folder that has its own `mod.rs`, and a `#[path]` out of
    // the sub-folders, are the developer's: kept as they are.
    #[test]
    fn a_folder_module_and_a_path_out_of_the_sub_folders_are_kept() {
        let current = "pub mod shared;\n\
                       #[path = \"../common.rs\"]\n\
                       mod common;\n";
        assert!(planned_entities_mod(&folder(Some(current), &["shared/mod.rs"])).is_none());
    }

    // A file named like a keyword is declared raw, and found declared raw.
    #[test]
    fn a_file_named_like_a_keyword_is_declared_raw() {
        let planned = planned_entities_mod(&folder(None, &["type.rs"])).unwrap();
        assert_eq!(planned, "pub mod r#type;\n");
        assert!(planned_entities_mod(&folder(Some(&planned), &["type.rs"])).is_none());
    }

    #[test]
    fn a_mod_line_is_read_whatever_its_visibility() {
        assert_eq!(mod_name("pub mod post;"), Some("post"));
        assert_eq!(mod_name("  mod post ;"), Some("post"));
        assert_eq!(mod_name("pub(in crate::x) mod post; // c"), Some("post"));
        assert_eq!(mod_name("pub mod r#type;"), Some("type"));
        assert_eq!(mod_name("pub mod post { }"), None);
        assert_eq!(mod_name("pub use post;"), None);
        assert_eq!(mod_name("module;"), None);
    }

    #[test]
    fn a_path_line_is_read_and_placed() {
        assert_eq!(path_attribute("#[path = \"a/b.rs\"]"), Some("a/b.rs"));
        assert_eq!(path_attribute("  #[path=\"b.rs\"]"), Some("b.rs"));
        assert_eq!(path_attribute("#[cfg(test)]"), None);
        assert!(in_sub_folder("a/b.rs"));
        assert!(in_sub_folder("a\\b\\c.rs"));
        assert!(!in_sub_folder("b.rs"));
        assert!(!in_sub_folder("../b.rs"));
        assert!(!in_sub_folder("/a/b.rs"));
        assert!(!in_sub_folder("a/b.txt"));
    }
}
