// codechi:test zut
use crate::write_whole::write_whole;
use std::io::{self, ErrorKind::{self, *}, Write};
use std::time::Instant;

struct Script {
    steps: std::vec::IntoIter<Result<usize, ErrorKind>>,
    accepted: Vec<u8>,
}

impl Write for Script {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let n = self.steps.next().unwrap_or(Err(WouldBlock))?;
        self.accepted.extend_from_slice(&bytes[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

macro_rules! rows {
    ($($name:ident: $steps:expr, $deadline:expr, $result:expr, $bytes:expr;)*) => { $(
        #[test]
        fn $name() {
            let mut out = Script { steps: $steps.into_iter(), accepted: Vec::new() };
            let result = write_whole(&mut out, b"abcdef", $deadline);
            assert_eq!(result.map_err(|e| e.kind()), $result);
            assert_eq!(out.accepted, $bytes);
        }
    )* };
}

rows! {
    whole: vec![Ok(2), Err(WouldBlock), Ok(1), Err(Interrupted), Ok(3)], None, Ok(()), b"abcdef";
    broken: vec![Ok(2), Err(BrokenPipe)], None, Err(BrokenPipe), b"ab";
    zero: vec![Ok(0)], None, Err(WriteZero), b"";
    expired: vec![], Some(Instant::now()), Err(TimedOut), b"";
}
