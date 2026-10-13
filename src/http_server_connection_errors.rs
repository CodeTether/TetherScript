//! HTTP error responses for failures during request parsing or handler execution.
//!
//! Both helpers close the response and preserve the originating diagnostic.

use super::super::http_response;
use std::io::Write;

/// Report a parse failure as a closing HTTP 400 response.
///
/// # Returns
/// The original parse diagnostic, even if the response socket is already closed.
/// # Examples
/// The connection loop uses `errors::parse(reader.get_mut(), error)`.
pub(super) fn parse(stream: &mut impl Write, error: String) -> Result<(), String> {
    let _ = http_response::write_simple(
        stream,
        400,
        "text/plain; charset=utf-8",
        error.as_bytes(),
        false,
    );
    Err(format!("parse: {error}"))
}

/// Report a handler failure as a closing HTTP 500 response.
///
/// # Returns
/// The original handler diagnostic, even if the response socket is already closed.
/// # Examples
/// The connection loop uses `errors::handler(reader.get_mut(), error)`.
pub(super) fn handler(stream: &mut impl Write, error: String) -> Result<(), String> {
    let body = format!("handler error: {error}");
    let _ = http_response::write_simple(
        stream,
        500,
        "text/plain; charset=utf-8",
        body.as_bytes(),
        false,
    );
    Err(format!("handler: {error}"))
}
