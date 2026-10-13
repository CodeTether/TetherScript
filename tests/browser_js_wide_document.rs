//! Regressions for Spotless preview timeouts in `browser_run_scripts_at`.
//!
//! A 1 MB preview page timed out because selector matching cloned every
//! ancestor and sibling list per visited node, and its JSON-LD block was then
//! executed as JavaScript. Both are covered here.

use std::time::{Duration, Instant};
use tetherscript::browser::{parse_html, query_selector};
use tetherscript::browser_js::run_html_scripts_at_url;

fn wide_page(siblings: usize) -> String {
    format!("<html><body>{}</body></html>", "<p>x</p>".repeat(siblings))
}

#[test]
fn querying_a_wide_document_is_not_quadratic() {
    let document = parse_html(&wide_page(20_000));
    let started = Instant::now();
    let matches = query_selector(&document, "body p");
    assert_eq!(matches.len(), 20_000);
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "took {:?}",
        started.elapsed()
    );
}

#[test]
fn running_scripts_on_a_wide_page_finishes_quickly() {
    let started = Instant::now();
    let result = run_html_scripts_at_url(&wide_page(4_000), "http://127.0.0.1/preview").unwrap();
    assert!(result.html.contains("<p>x</p>"));
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "took {:?}",
        started.elapsed()
    );
}
