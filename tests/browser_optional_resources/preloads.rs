//! Preload hints and source maps are not executable script dependencies.
use tetherscript::browser_agent::{BrowserPage, RouteAction, RoutePattern, RouteRule};
use tetherscript::js::JsValue;

#[test]
fn denied_preload_does_not_abort_a_registered_script() {
    let mut page = BrowserPage::from_html("https://app.test/",
        "<link rel='modulepreload' href='https://cdn.test/later.js'><script src='/app.js'></script>");
    page.register_script_resource("/app.js", "window.ready=true;");
    page.run_scripts().unwrap();
    eprintln!("prepared: {}", page.session.html);
    assert_eq!(page.eval_js("window.ready").unwrap(), JsValue::Bool(true));
    assert!(page
        .event_log()
        .iter()
        .any(|event| event.action == "resource.error" && event.message.contains("later.js")));
    assert!(page.validate_external_resources().is_err());
}

#[test]
fn failed_source_map_does_not_abort_its_executable_script() {
    let mut page = BrowserPage::from_html("https://app.test/", "<script src='/app.js'></script>");
    page.register_script_resource(
        "/app.js",
        "window.ready=true;\n//# sourceMappingURL=/app.js.map",
    );
    page.route(
        RouteRule::new(RoutePattern::substring("app.js.map")),
        RouteAction::abort("map offline"),
    );
    page.run_scripts().unwrap();
    eprintln!("prepared: {}", page.session.html);
    assert_eq!(page.eval_js("window.ready").unwrap(), JsValue::Bool(true));
    assert!(page
        .event_log()
        .iter()
        .any(|event| event.action == "resource.error" && event.message.contains("map offline")));
}

#[test]
fn missing_required_module_dependency_still_stops_startup() {
    let mut page = BrowserPage::from_html(
        "https://app.test/",
        "<script type='module' src='/app.js'></script>",
    );
    page.register_script_resource("/app.js", "import { value } from './required.js';");
    assert!(page.run_scripts().is_err());
}
