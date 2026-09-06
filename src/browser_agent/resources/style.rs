//! External stylesheet application for page resources.
#[cfg(test)]
mod tests;

use super::discover::ResourceReference;
use super::{url, ResourceKind, ResourceRegistry};

pub(crate) fn append_stylesheets(
    mut css: String,
    refs: &[ResourceReference],
    registry: &ResourceRegistry,
    base_url: &str,
) -> String {
    for reference in refs
        .iter()
        .filter(|item| item.kind == ResourceKind::Stylesheet)
    {
        let Some(source) = stylesheet(registry, base_url, &reference.url) else {
            continue;
        };
        if !css.contains(source) {
            if !css.trim().is_empty() {
                css.push('\n');
            }
            css.push_str(source);
        }
    }
    css
}

fn stylesheet<'a>(
    registry: &'a ResourceRegistry,
    base_url: &str,
    reference: &str,
) -> Option<&'a str> {
    url::candidates(base_url, reference)
        .into_iter()
        .find_map(|url| registry.text(ResourceKind::Stylesheet, &url))
}
