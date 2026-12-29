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
#[path = "tests/template_dirs.rs"]
mod tests;
