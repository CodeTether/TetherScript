//! Run with `cargo run --example browser_optional_resources`.
//! This uses fixture HTML and the native engine, with no network access.
use tetherscript::browser_agent::{BrowserPage, PageEventKind};
use tetherscript::js::JsValue;

fn main() -> Result<(), String> {
    let mut page = BrowserPage::from_html(
        "https://app.test/",
        "<link rel='stylesheet' href='https://fonts.googleapis.com/css?family=Roboto'><main id='out'></main><script src='/app.js'></script>",
    );
    page.register_script_resource(
        "/app.js",
        "document.getElementById('out').textContent='application ran';",
    );
    page.run_scripts()?;
    let text = page.eval_js("document.getElementById('out').textContent")?;
    assert_eq!(text, JsValue::String("application ran".into()));
    println!("Application JavaScript executed: {text:?}");
    for event in page
        .event_log()
        .iter()
        .filter(|event| event.kind == PageEventKind::Network && event.action == "resource.error")
    {
        println!("Non-fatal asset error: {}", event.message);
    }
    assert!(page.page_errors().is_empty());
    assert!(page.validate_external_resources().is_err());
    println!("Explicit resource validation still reports the unavailable stylesheet.");
    Ok(())
}

// A missing or denied executable script is still a startup error. This example
// does not assert full web-platform compatibility or live site execution.
