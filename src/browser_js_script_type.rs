//! Classic-script type classification for inline page scripts.
//!
//! Browsers only execute a `<script>` whose `type` is absent, empty, `module`,
//! or a JavaScript MIME essence (HTML "script type" rules). Data blocks such
//! as `application/ld+json`, `application/json`, or `text/template` are inert
//! and must not reach the JavaScript engine.

use crate::browser::Element;

/// JavaScript MIME essences that HTML treats as classic script types.
const JS_TYPES: [&str; 16] = [
    "application/ecmascript",
    "application/javascript",
    "application/x-ecmascript",
    "application/x-javascript",
    "text/ecmascript",
    "text/javascript",
    "text/javascript1.0",
    "text/javascript1.1",
    "text/javascript1.2",
    "text/javascript1.3",
    "text/javascript1.4",
    "text/javascript1.5",
    "text/jscript",
    "text/livescript",
    "text/x-ecmascript",
    "text/x-javascript",
];

/// Whether an inline `<script>` element should be executed as JavaScript.
///
/// # Arguments
///
/// * `element` — A `script` element.
///
/// # Returns
///
/// `true` for a missing/empty `type`, `module`, or a JavaScript MIME type
/// (parameters ignored); `false` for data blocks such as `application/ld+json`.
pub(super) fn executable(element: &Element) -> bool {
    element
        .attrs
        .get("type")
        .is_none_or(|raw| executable_type(raw.as_str()))
}

/// Whether a raw `type` attribute value names an executable script type.
///
/// # Arguments
///
/// * `raw` — The attribute value as written, e.g. `"text/javascript; charset=utf-8"`.
///
/// # Returns
///
/// `true` when the value is empty, `module`, or a JavaScript MIME essence.
pub(super) fn executable_type(raw: &str) -> bool {
    let raw = raw.trim().to_ascii_lowercase();
    if raw.is_empty() || raw == "module" {
        return true;
    }
    let essence = raw.split(';').next().unwrap_or("").trim();
    JS_TYPES.contains(&essence)
}

#[cfg(test)]
#[path = "browser_js_script_type/tests.rs"]
mod tests;
