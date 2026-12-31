// codechi:test zut
use cjin_runner::{RunFault::Failed, StopKind::{Bound, Ended}};

#[test]
fn unborn_answer() {
    let mut failures = Vec::new();
    for (name, stop, code, stderr, expected) in [
        ("ended overrides unborn", Some(Ended), Some(1), b"".as_slice(), Err(cjin_runner::stopped_fault(Ended, "git x"))),
        ("bound overrides success", Some(Bound), Some(0), b"".as_slice(), Err(cjin_runner::stopped_fault(Bound, "git x"))),
        ("success", None, Some(0), b"".as_slice(), Ok(false)),
        ("unborn", None, Some(1), b"".as_slice(), Ok(true)),
        ("git failure", None, Some(128), b"fatal: bad\n".as_slice(), Err(Failed("git x: fatal: bad".into()))),
        ("no exit code", None, None, b"no status\n".as_slice(), Err(Failed("git x: no status".into()))),
    ] {
        let actual = crate::unborn_answer::unborn_answer("git x", stop, code, stderr);
        if actual != expected { failures.push((name, actual, expected)); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
