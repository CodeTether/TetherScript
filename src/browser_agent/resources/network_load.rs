//! Load one resource without promoting optional asset failures to script errors.
use super::super::discover::ResourceReference;
use crate::browser_agent::{page::BrowserPage, PageEventKind};

pub(super) fn one(
    page: &mut BrowserPage,
    reference: &ResourceReference,
    required: bool,
) -> Result<(), String> {
    if super::store::has(page, reference) {
        return Ok(());
    }
    match super::fetch::resource(page, reference) {
        Ok(Some(resource)) => super::store::save(page, reference, resource),
        Ok(None) if !required => report(
            page,
            reference,
            "resource was not provided by a route or registry",
        ),
        Ok(None) => {}
        Err(error) if required => return Err(error),
        Err(error) => report(page, reference, &error),
    }
    Ok(())
}

fn report(page: &mut BrowserPage, reference: &ResourceReference, reason: &str) {
    let resolved = super::super::url::resolve(&page.session.url, &reference.url);
    page.push_event(
        PageEventKind::Network,
        "resource.error",
        &format!(
            "external {} resource {} (resolved {}): {}",
            super::kind::name(reference.kind),
            reference.url,
            resolved,
            reason
        ),
    );
}

// Origin policy, redirects, and response CORS checks still run in fetch/request.
// Only the effect on script startup differs for optional resources. Failed
// assets remain absent from the registry, so explicit validation stays strict.
