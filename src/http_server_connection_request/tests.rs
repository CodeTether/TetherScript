//! Mocked I/O tests distinguish active-request errors from idle closure.
use super::*;
#[path = "tests/timing.rs"]
mod timing;

struct Timeout;
impl Read for Timeout {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::new(io::ErrorKind::TimedOut, "test timeout"))
    }
}
impl Write for Timeout {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn first_request_timeout_is_an_error() {
    let mut reader = BufReader::new(Timeout);
    let error = next(&mut reader, false, &|_, timeout| {
        assert_eq!(timeout, REQUEST_IO_TIMEOUT);
        Ok(())
    })
    .unwrap_err();
    assert_eq!(error, "read start-line: request I/O timed out");
}

#[test]
fn idle_reused_connection_timeout_closes_normally() {
    let mut reader = BufReader::new(Timeout);
    let request = next(&mut reader, true, &|_, timeout| {
        assert_eq!(timeout, KEEP_ALIVE_IDLE_TIMEOUT);
        Ok(())
    })
    .unwrap();
    assert!(request.is_none());
}
