//! Resource inlining must not manufacture closing tags for HTML void elements.
use super::*;

#[test]
fn void_elements_do_not_truncate_later_siblings_when_reparsed() {
    for tag in ["link", "meta", "img", "input", "br", "hr", "source"] {
        let html = format!("<{tag}><script>window.ready=true;</script><main>after</main>");
        let document = crate::browser::parse_html(&html);
        let serialized = document_html(&document);
        assert!(!serialized.contains(&format!("</{tag}>")), "{serialized}");
        let reparsed = crate::browser::parse_html(&serialized);
        assert_eq!(
            reparsed.children.len(),
            document.children.len(),
            "{serialized}"
        );
    }
}

#[test]
fn script_text_and_attribute_escaping_are_preserved() {
    let document = crate::browser::parse_html(
        "<main title='a&amp;b'>x&amp;y</main><script>window.x = 1 < 2;</script>",
    );
    let serialized = document_html(&document);
    assert!(serialized.contains("window.x = 1 < 2;"));
    assert!(serialized.contains("&amp;"));
}
