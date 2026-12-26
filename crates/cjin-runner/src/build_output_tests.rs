#[cfg(unix)]
use crate::{RunFault::{Failed, Stopped}, StopKind::{Bound, Ended}};

#[cfg(unix)]
#[test]
fn build_output_classifies_the_process_outcome() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::time::Duration;

    let limit = Duration::from_secs(5);
    let bound = "x was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let told = "x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let bound_line = "y was stopped at the bound --within gave this invocation";
    let failure = ExitStatus::from_raw(256);
    let killed = ExitStatus::from_raw(9);
    for (status, bounded, stopped, stdout, stderr, expected) in [
        (Some(ExitStatus::from_raw(0)), false, false, "out", "", Ok("out".into())),
        (Some(failure), false, false, "a\nb", "", Err(Failed(format!("1:x exited with {failure}:\na\nb")))),
        (Some(killed), false, false, "", "", Err(Failed("1:x exited with signal SIGKILL:\n".into()))),
        (Some(failure), true, false, bound, "", Err(Failed(format!("1:x exited with {failure}:\n{bound}")))),
        (Some(failure), false, false, "", bound_line, Err(Failed(format!("1:x exited with {failure}:\n{bound_line}")))),
        (None, true, false, "", "", Err(Stopped(Bound, bound.into()))),
        (None, false, true, "", "", Err(Stopped(Ended, told.into()))),
        (None, true, true, "", "", Err(Stopped(Ended, told.into()))),
        (None, false, false, "", "", Err(Failed("4:x was stopped at the 5 s deadline, with every process it started.\ntool fault: build-timeout; slower path: [limits] build = \"1m\" in jin.toml".into()))),
    ] {
        let ended = crate::Ended {
            status, stdout: stdout.into(), stderr: stderr.into(), limit, bounded,
            cut: false, held: false, stop: stopped.then_some(Ended), fault: None,
        };
        assert_eq!(ended.build_output("x", "build-timeout"), expected, "{status:?} {bounded} {stopped}");
    }
}
