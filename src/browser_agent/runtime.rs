//! Persistent JavaScript runtime bridge for browser pages.

#[path = "runtime_init.rs"]
mod runtime_init;
#[path = "runtime_routes.rs"]
mod runtime_routes;

use crate::browser_agent::{page::BrowserPage, PageLoadState};

impl BrowserPage {
    /// Execute inline scripts in the page's persistent JavaScript context.
    ///
    /// Unavailable stylesheets, images, preload hints, and source maps are
    /// non-fatal asset failures, recorded as `resource.error` network events.
    /// Explicit resource validation remains strict. Required external scripts
    /// and their module dependencies still return errors when unavailable;
    /// origin policy and response CORS checks are not bypassed.
    pub fn run_scripts(&mut self) -> Result<(), String> {
        self.enforce_resource_limits("page.run_scripts")?;
        let from = self.session.url.clone();
        self.sync_context_state_into_session();
        self.prepare_external_resources()?;
        self.install_agent_bridges()?;
        let checkpoint = self.event_checkpoint();
        let routes = self.active_route_handler();
        let result = {
            let runtime = self.runtime_mut();
            runtime.and_then(|runtime| {
                runtime.set_route_handler(routes);
                runtime.run_scripts()
            })
        };
        self.apply_runtime_result(checkpoint, "page.run_scripts", result)?;
        self.collect_agent_bridges()?;
        self.sync_context_state_from_session();
        super::navigation::commit_script_url(self.session.html.clone(), self, &from)?;
        self.mark_load_state(PageLoadState::NetworkIdle);
        Ok(())
    }

    /// Evaluate JavaScript in the page's persistent JavaScript context.
    pub fn eval_js(&mut self, script: &str) -> Result<crate::js::JsValue, String> {
        self.enforce_resource_limits("page.eval_js")?;
        let from = self.session.url.clone();
        self.sync_context_state_into_session();
        self.install_agent_bridges()?;
        let checkpoint = self.event_checkpoint();
        let routes = self.active_route_handler();
        let result = {
            let runtime = self.runtime_mut();
            runtime.and_then(|runtime| {
                runtime.set_route_handler(routes);
                runtime.eval(script)
            })
        };
        let value = self.apply_runtime_result(checkpoint, "page.eval_js", result)?;
        self.collect_agent_bridges()?;
        self.sync_context_state_from_session();
        super::navigation::commit_script_url(script.to_string(), self, &from)?;
        self.mark_load_state(PageLoadState::NetworkIdle);
        Ok(value)
    }
}
