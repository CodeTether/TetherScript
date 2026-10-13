//! Request-boundary timing shared by plain TCP and OpenSSL connections.
//!
//! A short wait applies only before a reused connection sends its next byte;
//! once a request starts, parsing uses the normal request I/O timeout.

use crate::value::Value;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::time::Duration;

const REQUEST_IO_TIMEOUT: Duration = Duration::from_secs(5);
const KEEP_ALIVE_IDLE_TIMEOUT: Duration = Duration::from_millis(2);

/// Read a first or reused request with distinct active/idle I/O timeouts.
///
/// # Arguments
/// `reused` is true only after a response; `set_timeout` adjusts the socket.
/// # Returns
/// A request, or `None` for EOF/an idle reused connection; I/O/parse failures
/// retain their diagnostic. The timeout is per I/O, not an absolute deadline.
/// # Examples
/// Called by the connection loop as `request::next(&mut reader, reused, &set_timeout)`.
pub(super) fn next<S, F>(
    reader: &mut BufReader<S>,
    reused: bool,
    set_timeout: &F,
) -> Result<Option<Value>, String>
where
    S: Read + Write,
    F: Fn(&S, Duration) -> io::Result<()>,
{
    if reused && reader.buffer().is_empty() {
        set_timeout(reader.get_ref(), KEEP_ALIVE_IDLE_TIMEOUT)
            .map_err(|error| format!("set keep-alive idle timeout: {error}"))?;
        match reader.fill_buf() {
            Ok([]) => return Ok(None),
            Ok(_) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                return Ok(None);
            }
            Err(error) => return Err(format!("read keep-alive request: {error}")),
        }
    }
    set_timeout(reader.get_ref(), REQUEST_IO_TIMEOUT)
        .map_err(|error| format!("set request I/O timeout: {error}"))?;
    match super::super::http_server_request::parse(reader) {
        Ok(request) => Ok(Some(request)),
        Err(error) if error == "empty request" => Ok(None),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
#[path = "http_server_connection_request/tests.rs"]
mod tests;
