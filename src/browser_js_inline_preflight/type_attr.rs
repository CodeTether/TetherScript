//! Raw `type` attribute extraction from a lowercase `<script ...>` open tag.
//!
//! The inline syntax preflight scans source text before any DOM exists, so it
//! reads the attribute directly from the tag text.

/// Returns the `type` attribute value of a lowercase script open tag, if any.
///
/// # Arguments
///
/// * `open_tag` — Lowercased text from `<script` through the closing `>`.
///
/// # Returns
///
/// The quoted or unquoted value, or `None` when no `type` attribute exists.
pub(super) fn type_value(open_tag: &str) -> Option<&str> {
    let start = ["\ttype=", "\ntype=", "\rtype=", " type="]
        .iter()
        .filter_map(|needle| open_tag.find(needle).map(|at| at + needle.len()))
        .min()?;
    let rest = &open_tag[start..];
    match rest.chars().next()? {
        quote @ ('"' | '\'') => rest[1..].split(quote).next(),
        _ => rest.split([' ', '\t', '\n', '\r', '>']).next(),
    }
}

#[cfg(test)]
mod tests {
    use super::type_value;

    #[test]
    fn reads_quoted_unquoted_and_missing_types() {
        assert_eq!(
            type_value("<script type=\"application/ld+json\">"),
            Some("application/ld+json")
        );
        assert_eq!(type_value("<script type='module'>"), Some("module"));
        assert_eq!(
            type_value("<script type=text/template id=t>"),
            Some("text/template")
        );
        assert_eq!(type_value("<script data-type=\"x\">"), None);
        assert_eq!(type_value("<script>"), None);
    }
}
