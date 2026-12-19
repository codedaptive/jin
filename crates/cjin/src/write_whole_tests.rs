// codechi:test zut
use crate::unwritten::Unwritten::{Blocked, Closed, Failed, Stopped};
use crate::write_whole::write_whole;
use std::io::{self, ErrorKind::{self, *}, Write};
use std::time::{Duration, Instant};

struct Script {
    steps: std::vec::IntoIter<Result<usize, ErrorKind>>,
    accepted: Vec<u8>,
}

impl Write for Script {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let n = self.steps.next().unwrap()?;
        self.accepted.extend_from_slice(&bytes[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.steps.next().unwrap_or(Ok(0))?;
        Ok(())
    }
}

macro_rules! rows {
    ($($name:ident: $steps:expr, $seconds:expr, $stop:expr, $result:pat $(if $guard:expr)?, $bytes:expr;)*) => { $(
        #[test]
        fn $name() {
            let mut out = Script { steps: $steps.into_iter(), accepted: Vec::new() };
            let deadline = Instant::now() + Duration::from_secs($seconds);
            let result = write_whole(&mut out, b"abcdef", deadline, &|| $stop);
            assert!(matches!(&result, $result $(if $guard)?), "{result:?}");
            assert_eq!(out.accepted, $bytes);
        }
    )* };
}

rows! {
    whole: vec![Ok(2), Err(WouldBlock), Ok(1), Err(Interrupted), Ok(3)], 60, false, Ok(()), b"abcdef";
    broken: vec![Ok(2), Err(BrokenPipe)], 60, false, Err(Closed), b"ab";
    broken_flush: vec![Ok(6), Err(BrokenPipe)], 60, false, Err(Closed), b"abcdef";
    zero: vec![Ok(0)], 60, false, Err(Failed(e)) if e.kind() == WriteZero, b"";
    expired: vec![Err(WouldBlock)], 0, false, Err(Blocked), b"";
    stopped: vec![Err(WouldBlock), Ok(6)], 60, true, Err(Stopped), b"";
    retry_before_deadline: vec![Err(WouldBlock), Ok(6)], 60, false, Ok(()), b"abcdef";
    denied: vec![Err(PermissionDenied)], 60, false, Err(Failed(e)) if e.kind() == PermissionDenied, b"";
}
