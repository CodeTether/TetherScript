//! Static and file-backed controller source definitions.

use std::path::PathBuf;
use std::sync::Arc;
mod snapshot;
pub(super) use snapshot::ScriptSource;

use super::error::ActixPluginError;

pub(super) enum SourceKind {
    Static(Arc<str>),
    File { path: PathBuf, hot_reload: bool },
}

impl SourceKind {
    pub fn read(&self) -> Result<Arc<ScriptSource>, ActixPluginError> {
        let source = match self {
            Self::Static(source) => ScriptSource::Static(source.clone()),
            Self::File { path, .. } => ScriptSource::Modules(
                crate::modules::snapshot::ModuleSnapshot::capture(path)
                    .map_err(ActixPluginError::Source)?,
            ),
        };
        Ok(Arc::new(source))
    }

    pub fn hot_reload(&mut self, enabled: bool) {
        if let Self::File { hot_reload, .. } = self {
            *hot_reload = enabled;
        }
    }

    pub fn reloads(&self) -> bool {
        matches!(
            self,
            Self::File {
                hot_reload: true,
                ..
            }
        )
    }
}
