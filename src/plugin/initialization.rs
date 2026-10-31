//! Execute a prepared program with unchanged host grants, output and step budgets.
use super::*;
pub(super) fn program(
    host: &PluginHost,
    name: String,
    program: &crate::ast::Program,
) -> Result<LoadedPlugin, PluginError> {
    let mut interp = Interpreter::new_sandboxed();
    for (grant_name, authority) in &host.grants {
        interp.grant(grant_name, authority.clone());
    }
    let (stdout, (_audit, result)) = output::with_capture(host.output_limit, || {
        host.with_optional_audit(|| with_step_budget(host.step_budget, || interp.run_repl(program)))
    });
    match result {
        Ok(_) => Ok(LoadedPlugin {
            name,
            interp,
            load_stdout: stdout,
            step_budget: host.step_budget,
            output_limit: host.output_limit,
            audit_capabilities: host.audit_capabilities,
        }),
        Err(message) => Err(PluginError::Load {
            plugin: name,
            message,
            stdout,
        }),
    }
}
pub(super) fn error(name: &str, message: String) -> PluginError {
    PluginError::Load {
        plugin: name.into(),
        message,
        stdout: String::new(),
    }
}
