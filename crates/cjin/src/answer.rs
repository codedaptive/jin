use crate::answered::answered;
use crate::output_deadline::OUTPUT_DEADLINE;
use crate::unwritten::Unwritten;
use crate::wait_written::wait_written;
use crate::write_whole::write_whole;
use std::fs::File;
use std::io::{stderr, stdout, Write};
#[cfg(unix)]
use std::os::fd::AsFd;
#[cfg(windows)]
use std::os::windows::io::AsHandle;
use std::sync::OnceLock;
use std::time::Instant;

pub(crate) fn answer(text: &str, exit: i32) -> i32 {
    static FIRST: OnceLock<Instant> = OnceLock::new();
    let deadline = *FIRST.get_or_init(Instant::now) + OUTPUT_DEADLINE;
    #[cfg(unix)]
    let handle = stdout().as_fd().try_clone_to_owned();
    #[cfg(windows)]
    let handle = stdout().as_handle().try_clone_to_owned();
    let result = handle.map_err(Unwritten::Failed).and_then(|h| {
        let mut file = File::from(h);
        let text = text.to_owned();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .spawn(move || {
                let _ = tx.send(write_whole(&mut file, text.as_bytes(), deadline, &cjin_runner::stop_requested));
            })
            .map_err(Unwritten::Failed)?;
        wait_written(&rx, deadline, &cjin_runner::stop_requested)
    });
    let (code, lines) = answered(result, exit);
    for line in lines {
        let _ = writeln!(stderr(), "{line}");
    }
    code
}
