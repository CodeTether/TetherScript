//! Conversion of the optional `tera_render` template map into named sources.
//!
//! The fourth argument is a map of `{ "name.html": "source" }` entries. Names
//! are what `{% include %}`, `{% extends %}`, and `{% import %}` resolve
//! against, so they are passed through untouched.

use crate::value::Value;

/// Turn the optional template map into `(name, source)` pairs.
///
/// Returns an error naming the offending key when a value is not a string, so
/// a misplaced entry is reported against its template name rather than as an
/// opaque Tera parse failure.
pub(super) fn collect(templates: Option<&Value>) -> Result<Vec<(String, String)>, String> {
    let Some(templates) = templates else {
        return Ok(Vec::new());
    };
    let Value::Map(entries) = templates else {
        return Err(format!(
            "tera_render: templates must be map, got {}",
            templates.type_name()
        ));
    };
    let entries = entries.borrow();
    let mut out = Vec::with_capacity(entries.len());
    for (name, source) in entries.iter() {
        let Value::Str(source) = source else {
            return Err(format!(
                "tera_render: template {name:?} must be str, got {}",
                source.type_name()
            ));
        };
        out.push((name.clone(), source.to_string()));
    }
    out.sort();
    Ok(out)
}

/// Select an internal name without shadowing caller-provided templates.
pub(super) fn main_name(templates: &[(String, String)]) -> String {
    let mut name = "__tera_render".to_string();
    while templates.iter().any(|(key, _)| key == &name) {
        name.push('_');
    }
    name
}
