// codechi:test zit
#![cfg(unix)]

use cjin_tracer::Tracer;
use std::ffi::OsStr;
use std::time::Duration;

#[test]
fn scratch_failure_runs_the_command_untraced() {
    let cwd = tempfile::tempdir_in(std::env::temp_dir()).unwrap();
    let tracer = cjin_tracer_procio::ProcioIn { scratch: "/dev/null".into() };
    let run = Tracer::trace(
        &tracer,
        OsStr::new("sh"),
        &["-c".into(), "echo 1 passed; exit 0".into()],
        cwd.path(),
        &[],
        &[],
        Duration::from_secs(30),
        None,
    );
    assert_eq!(run.code, Some(0));
    assert!(run.output.contains("1 passed"), "{}", run.output);
    assert_eq!(run.unseen.len(), 1, "{:?}", run.unseen);
    let (program, reason) = cjin_tracer::cannot_start_parts(&run.unseen[0]).unwrap();
    assert_eq!(program, "sh");
    assert!(reason.starts_with("could not make the scratch TMPDIR"), "{reason}");
    cwd.close().unwrap();
}
