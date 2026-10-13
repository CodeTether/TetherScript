//! Syntax preflight for the same executable inline scripts the DOM host runs.
//!
//! Parse attributes and raw-text bodies with the HTML parser so data blocks,
//! external scripts, comments, and tag casing agree with script execution.
//! A parsed document contains root nodes; scan every root rather than passing
//! the document itself to the node-based script collector.

pub(crate) fn reject(html: &str) -> Result<(), String> {
    let document = crate::browser::parse_html(html);
    for node in &document.children {
        for source in super::inline_scripts::collect(node) {
            crate::js::reject_unsupported_syntax(&source)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::reject;

    #[test]
    fn inert_script_syntax_is_not_checked() {
        for html in [
            "<SCRIPT TYPE = 'application/ld+json'>export default {}</SCRIPT>",
            "<!-- <script>export default {}</script> -->",
            "<script src = 'external.js'>export default {}</script>",
            "<script type='text/template'><script>export default {}</script>",
        ] {
            assert!(reject(html).is_ok(), "{html}");
        }
    }

    #[test]
    fn executable_script_syntax_is_checked() {
        assert!(reject("<SCRIPT>export default {}</SCRIPT>").is_err());
        assert!(reject("<script>console.log('ran');</script>").is_ok());
    }

    #[test]
    fn executable_scripts_in_later_document_roots_are_checked() {
        let html = "<!-- inert root --><div><script type='application/json'>export default {}</script></div><section><script>export default {}</script></section>";
        assert!(reject(html).is_err());
    }
}
