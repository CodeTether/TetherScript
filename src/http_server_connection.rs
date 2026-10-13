//! Per-connection HTTP lifecycle with explicit first-request and idle timing.
//!
//! Callers supply a socket timeout setter for their plain/TLS transport.

use super::{http_headers, http_response, http_stream_response};
use crate::value::{Runtime, Value};
use std::io::{self, BufReader, Read, Write};
use std::time::Duration;

#[path = "http_server_connection_errors.rs"]
mod errors;
#[path = "http_server_connection_request.rs"]
mod request;

/// Serve a connection while keeping active request reads distinct from idle waits.
///
/// # Arguments
/// `set_timeout` updates the underlying socket without exposing its transport type.
/// # Returns
/// Success at normal close, or the owning I/O/parser/handler diagnostic.
/// # Examples
/// TCP callers supply `|socket, timeout| socket.set_read_timeout(Some(timeout))`.
pub(super) fn handle<S, F>(
    runtime: &mut dyn Runtime,
    handler: &Value,
    stream: S,
    set_timeout: F,
) -> Result<(), String>
where
    S: Read + Write,
    F: Fn(&S, Duration) -> io::Result<()>,
{
    let mut reader = BufReader::new(stream);
    let mut reused = false;
    loop {
        let request = match request::next(&mut reader, reused, &set_timeout) {
            Ok(Some(request)) => request,
            Ok(None) => return Ok(()),
            Err(error) => return errors::parse(reader.get_mut(), error),
        };
        let keep_alive = !http_headers::wants_close(&request);
        let response = match runtime.invoke(handler, &[request]) {
            Ok(response) => response,
            Err(error) => return errors::handler(reader.get_mut(), error),
        };
        if http_stream_response::is_streaming(&response) {
            http_stream_response::write_streaming(reader.get_mut(), runtime, &response)?;
            return Ok(());
        }
        http_response::write_response(reader.get_mut(), &response, keep_alive)?;
        if !keep_alive {
            return Ok(());
        }
        reused = true;
    }
}
