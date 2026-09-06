//! Response CORS is still enforced even for non-fatal stylesheet failures.
use tetherscript::browser_agent::{
    BrowserPage, RouteAction, RouteFulfillment, RoutePattern, RouteRule,
};
use tetherscript::js::JsValue;
#[test]
fn allowing_the_origin_does_not_bypass_response_cors_checks() {
    let mut page = BrowserPage::from_html("https://app.test/",
        "<link rel='stylesheet' href='https://cdn.test/style.css'><script>window.ready=true;</script>");
    page.allow_origin("https://cdn.test");
    page.route(
        RouteRule::new(RoutePattern::substring("style.css")),
        RouteAction::Fulfill(RouteFulfillment {
            status: 200,
            headers: vec![],
            body: "body{display:none}".into(),
        }),
    );
    page.run_scripts().unwrap();
    assert_eq!(page.eval_js("window.ready").unwrap(), JsValue::Bool(true));
    assert!(!page.session.css.contains("display:none"));
    assert!(page
        .event_log()
        .iter()
        .any(|event| event.message.contains("CORS blocked external resource")));
}
