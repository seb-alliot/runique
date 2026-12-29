//! The templates of the development mode: loaded again when a file changed,
//! so that an edit shows on the next page without a restart.
use std::{
    error::Error,
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
    time::SystemTime,
};

use tera::Tera;

use super::loader::{TemplateLoader, project_templates};
use crate::{aliases::ARlockmap, config::RuniqueConfig};

/// The project's template files as they were when read: their paths, dates
/// and sizes. A file added, removed or renamed changes it like an edit does.
type Files = Vec<(PathBuf, Option<SystemTime>, u64)>;

/// What the last page of the development mode was rendered with. Empty until
/// the first one.
#[derive(Default)]
pub struct DevTemplates(Mutex<Option<(Files, Arc<Tera>)>>);

impl std::fmt::Debug for DevTemplates {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DevTemplates").finish_non_exhaustive()
    }
}

impl DevTemplates {
    /// The templates as they are on disk. The files are looked at before they
    /// are read: one saved meanwhile is seen by the next call. A failed load
    /// isn't kept, so each call tries again until the template is fixed.
    pub(crate) fn current(
        &self,
        config: &RuniqueConfig,
        url_registry: ARlockmap,
    ) -> Result<Arc<Tera>, Box<dyn Error>> {
        let files = files_of(config);
        let mut loaded = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((known, tera)) = loaded.as_ref()
            && *known == files
        {
            return Ok(tera.clone());
        }
        let tera = Arc::new(TemplateLoader::init(config, url_registry)?);
        *loaded = Some((files, tera.clone()));
        Ok(tera)
    }
}

fn files_of(config: &RuniqueConfig) -> Files {
    project_templates(config)
        .into_iter()
        .map(|(_, path)| {
            let metadata = std::fs::metadata(&path).ok();
            let modified = metadata.as_ref().and_then(|m| m.modified().ok());
            let size = metadata.map_or(0, |m| m.len());
            (path, modified, size)
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/dev_templates.rs"]
mod tests;
