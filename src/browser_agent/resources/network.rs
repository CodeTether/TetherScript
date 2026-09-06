//! Routed loading for missing page subresources.

#[path = "network_fetch.rs"]
mod fetch;
#[path = "network_headers.rs"]
mod headers;
#[path = "network_kind.rs"]
mod kind;
#[path = "network_load.rs"]
mod load;
#[path = "network_modules.rs"]
mod modules;
#[path = "network_request.rs"]
mod request;
#[path = "network_request_build.rs"]
mod request_build;
#[path = "network_request_event.rs"]
mod request_event;
#[path = "network_source_maps.rs"]
mod source_maps;
#[path = "network_store.rs"]
mod store;

use crate::browser_agent::page::BrowserPage;

use super::{discover, preload};

pub(crate) fn load_missing(
    page: &mut BrowserPage,
    refs: &[discover::ResourceReference],
) -> Result<(), String> {
    for reference in refs {
        load::one(
            page,
            reference,
            reference.kind == super::ResourceKind::Script,
        )?;
    }
    for reference in preload::collect(&page.session.document) {
        load::one(page, &reference, false)?;
    }
    modules::load_missing(page)?;
    source_maps::load_missing(page)
}
