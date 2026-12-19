use std::io::{ErrorKind, Result, Write};
use std::time::{Duration, Instant};

pub(crate) fn write_whole<W: Write>(out: &mut W, bytes: &[u8], deadline: Option<Instant>) -> Result<()> {
    let mut done = 0;
    while done < bytes.len() {
        match retry(deadline, || out.write(&bytes[done..]))? {
            0 => return Err(ErrorKind::WriteZero.into()),
            n => done += n,
        }
    }
    retry(deadline, || out.flush())
}

fn retry<T>(deadline: Option<Instant>, mut operation: impl FnMut() -> Result<T>) -> Result<T> {
    loop {
        match operation() {
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                if deadline.is_some_and(|end| Instant::now() >= end) {
                    return Err(ErrorKind::TimedOut.into());
                }
                std::thread::sleep(Duration::from_millis(1));
            }
            result => return result,
        }
    }
}
