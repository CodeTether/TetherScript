//! Inline `<script>` data blocks are inert, matching browser script-type rules.

use tetherscript::browser_js::run_html_scripts_at_url;

const PAGE: &str = "<html><body><p id='a'>before</p>\
<script type=\"application/ld+json\">{\"@context\": \"https://schema.org\", \"@type\": \"Product\"}</script>\
<script type=\"text/template\"><div>{{ name }}</div></script>\
<script type=\"text/javascript; charset=utf-8\">document.getElementById('a').textContent = 'classic';</script>\
<script>console.log('untyped ran');</script>\
</body></html>";

#[test]
fn uppercase_and_mixed_case_script_end_tags_do_not_become_javascript() {
    for tag in ["SCRIPT", "ScRiPt", "script"] {
        let html = format!("<SCRIPT>console.log('uppercase ran');</{tag}><p>after</p>");
        let result = run_html_scripts_at_url(&html, "http://127.0.0.1/preview")
            .expect("raw-text end tags are ASCII case-insensitive");
        assert_eq!(result.console, ["uppercase ran"]);
        assert!(result.html.contains("<p>after</p>"), "{}", result.html);
    }
}

#[test]
fn json_ld_and_templates_are_not_executed_but_javascript_is() {
    let result = run_html_scripts_at_url(PAGE, "http://127.0.0.1/preview")
        .expect("data blocks must not be parsed as JavaScript");
    assert!(result.html.contains(">classic<"), "html: {}", result.html);
    assert!(
        result.html.contains("\"@context\""),
        "JSON-LD body is preserved"
    );
    assert_eq!(result.console, vec!["untyped ran".to_string()]);
}

#[test]
fn preflight_and_execution_agree_on_html_script_boundaries() {
    for inert in [
        "<SCRIPT TYPE = 'application/ld+json'>export default {}</SCRIPT>",
        "<script data-note=' type=text/javascript' type = text/template>export default {}</script>",
        "<script type='text/template'><script>export default {}</script>",
        "<!-- <script>export default {}</script> -->",
        "<script src = 'external.js'>export default {}</script>",
    ] {
        let page = format!("<html><body>{inert}<script>console.log('ran');</script></body></html>");
        let result = run_html_scripts_at_url(&page, "http://127.0.0.1/preview")
            .unwrap_or_else(|error| panic!("{inert}: {error}"));
        assert_eq!(result.console, ["ran"], "{inert}");
    }
}

#[test]
fn uppercase_executable_script_still_reports_invalid_javascript() {
    assert!(run_html_scripts_at_url(
        "<SCRIPT>const broken = ;</SCRIPT>",
        "http://127.0.0.1/preview"
    )
    .is_err());
}
