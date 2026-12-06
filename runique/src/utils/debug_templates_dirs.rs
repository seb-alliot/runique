use crate::config::RuniqueConfig;

/// The template folders the debug page reads a failing template's source
/// from: none outside debug, where no page shows it.
#[must_use]
pub(crate) fn debug_templates_dirs(config: &RuniqueConfig) -> &[String] {
    if config.debug {
        &config.static_files.templates_dir
    } else {
        &[]
    }
}

#[cfg(test)]
mod tests {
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
}
