use std::io::{self, Read};

use crate::reap::Reap;

pub(crate) fn read_refusal(reader: &mut impl Read, child: &mut impl Reap, run_ended: impl FnOnce()) -> io::Result<bool> {
    let mut byte = [0u8; 1];
    loop {
        match reader.read(&mut byte) {
            Ok(0) => return Ok(false),
            Ok(_) => return Ok(true),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => {
                child.kill();
                child.wait();
                run_ended();
                return Err(error);
            }
        }
    }
}
