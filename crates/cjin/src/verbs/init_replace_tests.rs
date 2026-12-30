// codechi:test zit
use super::init_replace::init_replace;
use cjin_runner::{RunFault, StopKind};
use std::fs;

#[test]
fn init_replace_checks_for_stop_before_rename() {
    let mut failed = Vec::new();
    let original = "# keep this comment\n[ting]\n  enabled = false  # keep spacing\n";
    let edited = "# keep this comment\n[ting]\n  enabled = true  # keep spacing\n";
    let concurrent = "# another writer\n[ting]\n  enabled = false  # changed\n";
    for (case, before, text, original_edit, arrived, stopped, after) in [
        ("written over an old file", Some("old"), "new", None, None, false, Some("new")),
        ("stopped over an old file", Some("old"), "new", None, None, true, Some("old")),
        ("stopped with no file", None, "new", None, None, true, None),
        ("created with no file", None, "new", None, None, false, Some("new")),
        ("destination appears after staging", None, "new", None, Some("other writer's bytes\n"), false, Some("other writer's bytes\n")),
        ("unchanged existing edit", Some(original), edited, Some(original), None, false, Some(edited)),
        ("existing edit changed before reread", Some(original), edited, Some(original), Some(concurrent), false, Some(concurrent)),
    ] {
        let row = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("jin.toml");
            if let Some(text) = before { fs::write(&path, text).unwrap(); }
            let result = init_replace(&path, text, before.is_none(), original_edit, &|| {
                let beside = dir.path().join(format!(".jin.toml.cjin-init-{}", std::process::id()));
                assert_eq!(fs::read_to_string(beside).unwrap(), text);
                if let Some(text) = arrived { fs::write(&path, text.as_bytes()).unwrap(); }
                stopped
            });
            if let Some(text) = after { assert_eq!(fs::read(&path).unwrap(), text.as_bytes(), "{case}"); }
            if arrived.is_some() {
                assert!(matches!(&result, Err(RunFault::Failed(message)) if message.contains(&path.display().to_string()) && (before.is_none() || message.contains("changed"))), "{case}: {result:?}");
            } else if stopped {
                assert_eq!(result, Err(RunFault::Stopped(
                    StopKind::Ended,
                    format!("{} was not written, because Jin was told to stop; the same command writes it.", path.display()),
                )));
            } else {
                assert_eq!(result, Ok(()));
            }
            let files = fs::read_dir(dir.path()).unwrap().map(|entry| entry.unwrap().path());
            assert!(files.eq(after.map(|_| path)), "unexpected folder contents in {case}");
        });
        if row.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
