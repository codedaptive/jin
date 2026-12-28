// codechi:test zit
#![cfg(unix)]

use cjin_tracer::Tracer;
use std::ffi::OsStr;
use std::time::Duration;

#[test]
fn scratch_failure_does_not_run_the_command() {
    let cwd = tempfile::tempdir_in(std::env::temp_dir()).unwrap();
    let scratch = cwd.path().join("scratch");
    std::fs::write(&scratch, "not a folder").unwrap();
    let marker = cwd.path().join("marker");
    let tracer = cjin_tracer_procio::ProcioIn { scratch };
    let run = Tracer::trace(
        &tracer,
        OsStr::new("sh"),
        &["-c".into(), ": > marker".into()],
        cwd.path(),
        &[],
        &[],
        Duration::from_secs(30),
        None,
    );
    assert!(!marker.exists());
    assert!(run.unseen.is_empty(), "{:?}", run.unseen);
    assert!(run.fault.is_none());
    assert_eq!(run.code, None);
    assert!(!run.why.is_empty());
    let expected = std::fs::create_dir(tracer.scratch.join("probe")).unwrap_err();
    let failure = run.no_temp_folder.unwrap();
    assert_eq!(failure.folder, tracer.scratch);
    assert_eq!(failure.kind, expected.kind());
    assert_eq!(failure.message, expected.to_string());
    cwd.close().unwrap();
}
