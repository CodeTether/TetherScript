//! Script keywords must match in full; only MIME types accept parameters.
use super::executable_type;

#[test]
fn executable_types_match_full_keywords_or_javascript_mime() {
    for raw in [
        "",
        "  ",
        "module",
        " MODULE ",
        "text/javascript; charset=utf-8",
    ] {
        assert!(executable_type(raw), "{raw:?}");
    }
}

#[test]
fn malformed_keywords_and_data_types_are_inert() {
    for raw in [
        ";charset=utf-8",
        "module;bogus",
        "application/ld+json",
        "text/template",
    ] {
        assert!(!executable_type(raw), "{raw:?}");
    }
}
