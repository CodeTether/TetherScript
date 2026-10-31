//! A worker rebuilds only from validated text, never from subsequently changed files.
use crate::{
    modules::snapshot::ModuleSnapshot,
    plugin::{LoadedPlugin, PluginError, PluginHost},
};
use std::sync::Arc;

#[derive(PartialEq, Eq)]
pub(in crate::actix_web) enum ScriptSource {
    Static(Arc<str>),
    Modules(ModuleSnapshot),
}
impl ScriptSource {
    pub(in crate::actix_web) fn load(
        &self,
        host: &PluginHost,
        name: &str,
    ) -> Result<LoadedPlugin, PluginError> {
        match self {
            Self::Static(source) => host.load_source(name, source),
            Self::Modules(snapshot) => host.load_modules(name, snapshot),
        }
    }
}
