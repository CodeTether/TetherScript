//! Failed routed stylesheets stay inspectable without suppressing JavaScript.
use tetherscript::browser_agent::{
    BrowserPage, RouteAction, RouteFulfillment, RoutePattern, RouteRule,
};
use tetherscript::js::JsValue;

#[test]
fn failed_stylesheets_do_not_prevent_a_registered_external_script() {
    for action in [
        RouteAction::abort("stylesheet unavailable"),
        RouteAction::Fulfill(RouteFulfillment {
            status: 404,
            headers: vec![],
            body: "not found".into(),
        }),
    ] {
        let mut page = BrowserPage::from_html(
            "https://app.test/",
            "<link rel='stylesheet' href='/bad.css'><script src='/app.js'></script>",
        );
        page.route(RouteRule::new(RoutePattern::substring("/bad.css")), action);
        page.register_script_resource("/app.js", "window.ready = true;");
        page.run_scripts().unwrap();
        eprintln!("prepared: {}", page.session.html);
        assert_eq!(page.eval_js("window.ready").unwrap(), JsValue::Bool(true));
        assert!(page
            .event_log()
            .iter()
            .any(|event| event.action == "resource.error" && event.message.contains("bad.css")));
        assert!(page
            .validate_external_resources()
            .unwrap_err()
            .contains("bad.css"));
    }
}
