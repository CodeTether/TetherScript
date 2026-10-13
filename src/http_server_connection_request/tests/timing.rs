//! Mocked streams lock in timeout transitions without wall-clock races.
use super::*;
use std::{cell::RefCell, io::Cursor};
const GET: &[u8] = b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n";

fn read(reused: bool, buffered: bool) -> Vec<Duration> {
    let mut reader = BufReader::new(Cursor::new([GET, GET].concat()));
    if buffered {
        assert!(next(&mut reader, false, &|_, _| Ok(())).unwrap().is_some());
        assert!(!reader.buffer().is_empty());
    }
    let timeouts = RefCell::new(Vec::new());
    assert!(next(&mut reader, reused, &|_, timeout| {
        timeouts.borrow_mut().push(timeout);
        Ok(())
    })
    .unwrap()
    .is_some());
    timeouts.into_inner()
}

#[test]
fn first_request_uses_active_timeout() {
    assert_eq!(read(false, false), [REQUEST_IO_TIMEOUT]);
}

#[test]
fn unbuffered_reused_request_transitions_from_idle_to_active() {
    assert_eq!(
        read(true, false),
        [KEEP_ALIVE_IDLE_TIMEOUT, REQUEST_IO_TIMEOUT]
    );
}

#[test]
fn buffered_pipeline_does_not_apply_idle_timeout() {
    assert_eq!(read(true, true), [REQUEST_IO_TIMEOUT]);
}

#[test]
fn timeout_configuration_failure_preserves_stage() {
    let mut reader = BufReader::new(Cursor::new(GET.to_vec()));
    let error = next(&mut reader, false, &|_, _| {
        Err(io::Error::other("test setting failure"))
    })
    .unwrap_err();
    assert_eq!(error, "set request I/O timeout: test setting failure");
}
