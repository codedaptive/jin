use crate::answered::answered;
use crate::call_elapsed::call_elapsed;
use crate::output_deadline::OUTPUT_DEADLINE;
use crate::tool_fault_log::{meet_said, FAULTS_MET};
use crate::unwritten::Unwritten;
use crate::wait_written::wait_written;
use crate::write_whole::write_whole;
use std::fs::File;
use std::io::{stderr, stdout, Write};
#[cfg(unix)]
use std::os::fd::AsFd;
#[cfg(windows)]
use std::os::windows::io::AsHandle;
use std::time::Instant;

pub(crate) fn answer(text: &str, exit: i32) -> i32 {
    let deadline = Instant::now() + OUTPUT_DEADLINE;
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
    let (code, lines) = answered(result, exit, cjin_runner::take_held_open_line);
    meet_said(&FAULTS_MET, &lines.join("\n"), call_elapsed());
    crate::tool_fault_log::log_on_stderr();
    for line in lines {
        let _ = writeln!(stderr(), "{line}");
    }
    code
}
