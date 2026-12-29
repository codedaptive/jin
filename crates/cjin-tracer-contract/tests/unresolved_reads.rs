// codechi:test zit
#![cfg(unix)]
use cjin_tracer::Tracer;
use cjin_tracer_procio::Procio;
use std::ffi::OsStr;
use std::path::Path;
use std::time::Duration;

#[test]
fn a_read_that_cannot_be_resolved_is_marked_and_still_a_read() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    std::os::unix::fs::symlink("loop", dir.join("loop")).unwrap();
    std::fs::write(dir.join("plain"), "value\n").unwrap();
    let (looped, plain) = (dir.join("loop/child"), dir.join("plain"));
    let args = ["-c".into(), "{ read -r v < loop/child; } 2>/dev/null; read -r v < plain; true".into()];
    let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
    let run = Procio.trace(OsStr::new("bash"), &args, &dir, &[], &[], Duration::from_secs(5), tools);
    assert_eq!(run.code, Some(0), "{} {}", run.why, run.output);
    assert!(run.unseen.is_empty(), "{:?}", run.unseen);
    assert!(run.reads.contains(&looped) && run.reads.contains(&plain), "{:?}", run.reads);
    assert!(run.unresolved.contains(&looped) && !run.unresolved.contains(&plain), "{:?}", run.unresolved);
    assert!(run.unresolved.iter().all(|path| run.reads.contains(path) && run.kinds.contains_key(path)));
    let reader = run.processes.values().find(|process| process.paths.contains_key(&looped)).unwrap();
    assert!(reader.unresolved.contains(&looped) && !reader.unresolved.contains(&plain), "{:?}", reader.unresolved);
    for process in run.processes.values() {
        assert!(process.unresolved.iter().all(|path| process.paths.contains_key(path)), "{:?}", process.unresolved);
    }
}
