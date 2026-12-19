use crate::unwritten::Unwritten;
use std::io::{self, ErrorKind, Write};
use std::time::{Duration, Instant};

pub(crate) fn write_whole<W: Write>(
    out: &mut W,
    bytes: &[u8],
    deadline: Instant,
    stopped: &dyn Fn() -> bool,
) -> Result<(), Unwritten> {
    let mut done = 0;
    while done < bytes.len() {
        match retry(deadline, stopped, || out.write(&bytes[done..]))? {
            0 => return Err(Unwritten::Failed(ErrorKind::WriteZero.into())),
            n => done += n,
        }
    }
    retry(deadline, stopped, || out.flush())
}

fn retry<T>(
    deadline: Instant,
    stopped: &dyn Fn() -> bool,
    mut operation: impl FnMut() -> io::Result<T>,
) -> Result<T, Unwritten> {
    loop {
        match operation() {
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                if stopped() {
                    return Err(Unwritten::Stopped);
                }
                if Instant::now() >= deadline {
                    return Err(Unwritten::Blocked);
                }
                std::thread::sleep(Duration::from_millis(1));
            }
            Err(e) if e.kind() == ErrorKind::BrokenPipe => return Err(Unwritten::Closed),
            result => return result.map_err(Unwritten::Failed),
        }
    }
}
