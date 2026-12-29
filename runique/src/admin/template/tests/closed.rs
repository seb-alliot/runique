use super::*;
use crate::templates::constants::ADMIN_TEMPLATES;

#[test]
fn every_template_of_the_admin_says_what_replaces_it() {
    let replaced = replaced();
    for (name, _) in ADMIN_TEMPLATES {
        assert!(replaced.iter().any(|(known, _)| known == name), "{name}");
    }
}

#[test]
fn a_file_with_the_name_of_a_template_is_refused_with_its_key() {
    let folder = std::env::temp_dir().join(format!("rq_closed_{}", uuid::Uuid::new_v4()));
    let mut config = RuniqueConfig::default();
    config.static_files.templates_dir = vec![folder.to_string_lossy().into_owned()];
    let write = |name: &str| {
        let path = folder.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "x").unwrap();
        path
    };
    write("admin/blocks/list/mine.html");
    write("admin/my_page.html");
    assert_eq!(check_files(&config), Ok(()));
    for (name, key) in [
        ("admin/list.html", "Block::ListTable"),
        ("admin_base.html", "Block::Navbar"),
        ("admin/blocks/common/kebab.html", "Component::RowMenu"),
    ] {
        let path = write(name);
        let refusal = check_files(&config).unwrap_err();
        std::fs::remove_file(path).unwrap();
        assert!(refusal.contains(name) && refusal.contains(key), "{refusal}");
    }
    let _ = std::fs::remove_dir_all(&folder);
}
