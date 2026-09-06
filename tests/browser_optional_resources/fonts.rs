//! Denied font CSS remains a resource failure, not a JavaScript failure.

#[test]
fn application_errors_are_still_reported_after_a_denied_stylesheet() {
    let mut page = BrowserPage::from_html(
        "https://app.test/",
        "<link rel='stylesheet' href='https://fonts.googleapis.com/css'><script>throw 'application failed';</script>",
    );
    assert!(page
        .run_scripts()
        .unwrap_err()
        .contains("application failed"));
    assert!(page
        .page_errors()
        .iter()
        .any(|error| error.message.contains("application failed")));
    assert!(page
        .event_log()
        .iter()
        .any(|event| event.action == "resource.error"));
}

use super::*;
#[test]
fn blocked_font_stylesheet_does_not_abort_page_scripts() {
    let mut page = BrowserPage::from_html(
        "https://www.bidnetdirect.com/",
        "<link rel='stylesheet' href='https://fonts.googleapis.com/css?family=Roboto'><main id='out'></main><script>document.getElementById('out').textContent='ran';</script>",
    );
    page.run_scripts()
        .expect("a denied stylesheet is not a script failure");
    assert_eq!(
        page.eval_js("document.getElementById('out').textContent")
            .unwrap(),
        JsValue::String("ran".into())
    );
    assert!(page.page_errors().is_empty());
    assert!(page
        .network_events()
        .iter()
        .any(|event| event.route_result.as_deref() == Some("blocked")));
    assert!(page
        .event_log()
        .iter()
        .any(|event| event.kind == PageEventKind::Network
            && event.action == "resource.error"
            && event.message.contains("fonts.googleapis.com")));
    assert!(page
        .validate_external_resources()
        .unwrap_err()
        .contains("stylesheet"));
}
