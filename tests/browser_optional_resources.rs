//! A denied optional asset must not prevent unrelated native page JavaScript.
use tetherscript::browser_agent::{BrowserPage, PageEventKind};
use tetherscript::js::JsValue;

#[test]
fn blocked_images_do_not_abort_page_scripts() {
    let mut page = BrowserPage::from_html(
        "https://app.test/",
        "<img src='https://images.test/logo.png'><script>window.ready=true;</script>",
    );
    page.run_scripts().unwrap();
    assert_eq!(page.eval_js("window.ready").unwrap(), JsValue::Bool(true));
    assert!(page.validate_external_resources().is_err());
}

#[test]
fn executable_cross_origin_scripts_remain_denied() {
    let mut page = BrowserPage::from_html(
        "https://app.test/",
        "<script src='https://scripts.test/app.js'></script>",
    );
    let error = page.run_scripts().unwrap_err();
    assert!(error.contains("CORS blocked cross-origin request"));
    assert!(error.contains("scripts.test"));
}

#[path = "browser_optional_resources/preloads.rs"]
mod preloads;
#[path = "browser_optional_resources/routes.rs"]
mod routes;

#[path = "browser_optional_resources/fonts.rs"]
mod fonts;

#[path = "browser_optional_resources/cors.rs"]
mod cors;

#[test]
fn missing_same_origin_stylesheet_is_nonfatal_but_not_faked_as_loaded() {
    let mut page = BrowserPage::from_html(
        "https://app.test/",
        "<link rel='stylesheet' href='/missing.css'><script>window.ready=true;</script>",
    );
    page.run_scripts().unwrap();
    eprintln!("prepared: {}", page.session.html);
    assert_eq!(page.eval_js("window.ready").unwrap(), JsValue::Bool(true));
    assert!(page.resources().is_empty());
    assert!(page.validate_external_resources().is_err());
}
