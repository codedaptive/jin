// codechi:test zit
use super::init_replace::init_replace;
use cjin_runner::{RunFault, StopKind};
use std::fs;

#[test]
fn init_replace_checks_for_stop_before_rename() {
    let mut failed = Vec::new();
    for (case, before, stopped, after) in [
        ("written over an old file", Some("old"), false, Some("new")),
        ("stopped over an old file", Some("old"), true, Some("old")),
        ("stopped with no file", None, true, None),
    ] {
        let row = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("jin.toml");
            if let Some(text) = before { fs::write(&path, text).unwrap(); }
            let result = init_replace(&path, "new", &|| {
                let beside = dir.path().join(format!(".jin.toml.cjin-init-{}", std::process::id()));
                assert_eq!(fs::read_to_string(beside).unwrap(), "new");
                stopped
            });
            if stopped {
                assert_eq!(result, Err(RunFault::Stopped(
                    StopKind::Ended,
                    format!("{} was not written, because Jin was told to stop; the same command writes it.", path.display()),
                )));
            } else {
                assert_eq!(result, Ok(()));
            }
            if let Some(text) = after { assert_eq!(fs::read_to_string(&path).unwrap(), text); }
            let files = fs::read_dir(dir.path()).unwrap().map(|entry| entry.unwrap().path());
            assert!(files.eq(after.map(|_| path)), "unexpected folder contents in {case}");
        });
        if row.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
