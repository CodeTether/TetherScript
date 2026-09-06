//! Optional stylesheet application leaves missing resources unregistered.
use super::*;

#[test]
fn unavailable_stylesheet_preserves_existing_css() {
    let registry = ResourceRegistry::default();
    let refs = vec![ResourceReference {
        kind: ResourceKind::Stylesheet,
        url: "/missing.css".into(),
    }];
    assert_eq!(
        append_stylesheets(
            "main{color:red}".into(),
            &refs,
            &registry,
            "https://app.test"
        ),
        "main{color:red}"
    );
    assert!(registry.entries().is_empty());
}

#[test]
fn available_styles_survive_missing_neighbors_and_are_not_duplicated() {
    let mut registry = ResourceRegistry::default();
    registry.register_text("/good.css", ResourceKind::Stylesheet, "p{color:blue}");
    let refs = ["/missing.css", "/good.css", "/good.css"].map(|url| ResourceReference {
        kind: ResourceKind::Stylesheet,
        url: url.into(),
    });
    assert_eq!(
        append_stylesheets(String::new(), &refs, &registry, "https://app.test"),
        "p{color:blue}"
    );
}
