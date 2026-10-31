//! Parse source-only plugins or link an immutable file graph before initialization.
use super::*;
mod source;
pub(super) use source::parse as source;
impl PluginHost {
    pub(crate) fn load_modules(
        &self,
        name: &str,
        snapshot: &crate::modules::snapshot::ModuleSnapshot,
    ) -> Result<LoadedPlugin, PluginError> {
        let program = snapshot
            .program()
            .map_err(|message| initialization::error(name, message))?;
        crate::ownership::Analyzer::analyze(&program).map_err(|errors| {
            initialization::error(
                name,
                errors
                    .into_iter()
                    .map(|error| error.message)
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
        })?;
        initialization::program(self, name.into(), &program)
    }
}
