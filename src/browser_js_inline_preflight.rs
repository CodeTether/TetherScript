//! Syntax preflight for the same executable inline scripts the DOM host runs.
//!
//! Parse attributes and raw-text bodies with the HTML parser so data blocks,
//! external scripts, comments, and tag casing agree with script execution.
//! A parsed document contains root nodes; scan every root rather than passing
//! the document itself to the node-based script collector.

pub(crate) fn reject(html: &str) -> Result<(), String> {
    let document = crate::browser::parse_html(html);
    for source in sources(&document) {
        crate::js::reject_unsupported_syntax(&source)?;
    }
    Ok(())
}

fn sources(document: &crate::browser::Document) -> impl Iterator<Item = String> + '_ {
    document
        .children
        .iter()
        .flat_map(super::inline_scripts::collect)
}

#[cfg(test)]
mod tests {
    use super::{reject, sources};

    #[test]
    fn inert_script_syntax_is_not_checked() {
        for html in [
            "<SCRIPT TYPE = 'application/ld+json'>const broken = ;</SCRIPT>",
            "<!-- <script>const broken = ;</script> -->",
            "<script src = 'external.js'>const broken = ;</script>",
            "<script type='text/template'><script>const broken = ;</script>",
        ] {
            assert_eq!(
                sources(&crate::browser::parse_html(html)).count(),
                0,
                "{html}"
            );
            assert!(reject(html).is_ok(), "{html}");
        }
    }

    #[test]
    fn uppercase_executable_script_is_selected() {
        let document = crate::browser::parse_html("<SCRIPT>console.log('ran');</SCRIPT>");
        assert_eq!(
            sources(&document).collect::<Vec<_>>(),
            ["console.log('ran');"]
        );
        assert!(reject("<script>console.log('ran');</script>").is_ok());
    }

    #[test]
    fn executable_scripts_in_later_document_roots_are_selected() {
        let html = "<!-- inert root --><div><script type='application/json'>const broken = ;</script></div><section><script>console.log('later');</script></section>";
        let document = crate::browser::parse_html(html);
        assert_eq!(
            sources(&document).collect::<Vec<_>>(),
            ["console.log('later');"]
        );
    }
}
