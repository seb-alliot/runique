use super::debug_templates_dirs;
use crate::config::RuniqueConfig;

/// Outside debug no folder is given: no source is read from the disk.
#[test]
fn the_folders_only_in_debug() {
    let mut config = RuniqueConfig::default();
    config.static_files.templates_dir = vec!["templates".to_string()];
    config.debug = false;
    assert!(debug_templates_dirs(&config).is_empty());
    config.debug = true;
    assert_eq!(debug_templates_dirs(&config), ["templates"]);
}
