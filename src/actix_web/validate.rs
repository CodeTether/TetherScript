//! Controller source and hook validation.

use crate::plugin::PluginError;

use super::error::ActixPluginError;
use super::state::HostFactory;

pub(super) fn source(
    host_factory: &HostFactory,
    plugin_name: &str,
    hook: &str,
    source: &super::source::ScriptSource,
) -> Result<(), ActixPluginError> {
    let plugin = source.load(&host_factory(), plugin_name)?;
    if plugin.has_hook(hook) {
        return Ok(());
    }
    Err(PluginError::MissingHook {
        plugin: plugin_name.into(),
        hook: hook.into(),
    }
    .into())
}
