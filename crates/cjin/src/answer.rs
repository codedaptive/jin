use crate::write_whole::write_whole;
use std::fs::File;
use std::io::{stderr, stdout, Write};
#[cfg(unix)]
use std::os::fd::AsFd;
#[cfg(windows)]
use std::os::windows::io::AsHandle;

pub(crate) fn answer(text: &str, exit: i32) -> i32 {
    #[cfg(unix)]
    let handle = stdout().as_fd().try_clone_to_owned();
    #[cfg(windows)]
    let handle = stdout().as_handle().try_clone_to_owned();
    match handle.and_then(|h| write_whole(&mut File::from(h), text.as_bytes(), cjin_runner::deadline())) {
        Ok(()) => exit,
        Err(error) => {
            let _ = writeln!(stderr(), "cjin: stdout: {error}");
            let _ = writeln!(stderr(), "tool fault: internal; slower path: the tests run by their own tool, without Jin");
            if exit == 1 { 1 } else { 4 }
        }
    }
}
