// codechi:test zit
//! Trial 5 item 3 and Dan trial 1 (rulings 27 and 92): `CliTing::check_fresh` reports Ting's staleness from `ccting
//! checkpoint --json` only once Ting is still behind after being asked to catch up, passes when fresh or unsupported
//! (exit 2), and surfaces an uninitialized index.
use cjin_ting::{Ting, TingError};
use cjin_ting_cli::CliTing;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

/// A stand-in Ting at `name` answering `checkpoint --json` with `body`; `sync` writes the file `synced` beside it.
fn ting(dir: &std::path::Path, name: &str, body: &str) -> CliTing {
    let path = dir.join(name);
    let synced = dir.join(format!("{name}.synced"));
    std::fs::write(&path, format!(
        "#!/bin/sh\nif [ \"$1\" = sync ]; then touch {synced:?}; exit 0; fi\n[ \"$1 $2\" = \"checkpoint --json\" ] || exit 9\nSYNCED={synced:?}\n{body}\n"
    )).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    CliTing::new(path, dir).with_catch_up(Duration::from_secs(2))
}

#[test]
fn trial5_check_fresh_reports_stale_passes_when_fresh_or_unsupported_and_surfaces_no_index() {
    let dir = tempfile::tempdir().unwrap();
    let stale = ting(dir.path(), "stale", r#"echo '{"pending":1,"fresh":false}'; exit 3"#);
    assert!(matches!(stale.check_fresh(), Err(TingError::Other(ref why)) if why.starts_with("stale:") && why.contains("1 file pending")),
        "{:?}", stale.check_fresh());
    let stale0 = ting(dir.path(), "stale0", r#"echo '{"pending":0,"fresh":false}'; exit 3"#);
    assert!(matches!(stale0.check_fresh(), Err(TingError::Other(ref why)) if why.starts_with("stale:") && why.contains("not caught up")),
        "{:?}", stale0.check_fresh());
    assert!(ting(dir.path(), "fresh", r#"echo '{"pending":0,"fresh":true}'"#).check_fresh().is_ok());
    assert!(ting(dir.path(), "old", "exit 2").check_fresh().is_ok());
    assert!(ting(dir.path(), "other", r#"echo '{"affectedTests":[]}'"#).check_fresh().is_ok());
    let no_index = ting(dir.path(), "no_index", "echo 'Ting not initialized in /tmp' >&2; exit 1");
    assert!(matches!(no_index.check_fresh(), Err(TingError::NoIndex(_))));
}

/// Ruling 92: a Ting with a file pending right after an edit is asked to catch up (`ccting sync`) and asked again, and
/// its answer is used once it has; one still behind is refused only after the catch-up time, saying it was asked.
#[test]
fn r92_jin_waits_for_ting_to_catch_up_before_refusing() {
    let dir = tempfile::tempdir().unwrap();
    let late = ting(dir.path(), "late", r#"if [ -f "$SYNCED" ]; then echo '{"pending":0,"fresh":true}'; else echo '{"pending":1,"fresh":false}'; exit 3; fi"#);
    assert!(late.check_fresh().is_ok(), "{:?}", late.check_fresh());
    assert!(dir.path().join("late.synced").is_file(), "Jin did not ask Ting to catch up");
    let behind = ting(dir.path(), "behind", r#"echo '{"pending":2,"fresh":false}'; exit 3"#);
    let started = Instant::now();
    let refused = behind.check_fresh();
    assert!(started.elapsed() >= Duration::from_secs(2), "refused after {:?}, before the catch-up time", started.elapsed());
    assert!(matches!(refused, Err(TingError::Other(ref why)) if why.contains("2 files pending") && why.contains("ccting sync")), "{refused:?}");
}
