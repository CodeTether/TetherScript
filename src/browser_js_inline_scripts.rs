//! Collection of executable inline `<script>` bodies from a DOM tree.
//!
//! External scripts (`src`) and data blocks such as `application/ld+json`
//! (classified by the sibling `script_type` module) are skipped, matching
//! what a browser would run.

use super::{script_type, text_content_raw, Node};

/// Returns the source of every executable inline script, in document order.
///
/// # Arguments
///
/// * `node` — Root of the tree to scan.
///
/// # Returns
///
/// One concatenated text body per executable inline `<script>`.
pub(super) fn collect(node: &Node) -> Vec<String> {
    let mut out = Vec::new();
    walk(node, &mut out);
    out
}

fn walk(node: &Node, out: &mut Vec<String>) {
    let Node::Element(el) = node else {
        return;
    };
    let script = el.tag.eq_ignore_ascii_case("script") && !el.attrs.contains_key("src");
    if script && script_type::executable(el) {
        out.push(el.children.iter().map(text_content_raw).collect());
    }
    for child in &el.children {
        walk(child, out);
    }
}
