// codechi:test zit
//! Trial 5 item 3 (ruling 27): `CliTing::check_fresh` reports Ting's staleness from `ccting checkpoint --json`,
//! passes when fresh or unsupported (exit 2), and surfaces an uninitialized index.
use cjin_ting::{Ting, TingError};
use cjin_ting_cli::CliTing;
use std::os::unix::fs::PermissionsExt;

fn ting(dir: &std::path::Path, name: &str, body: &str) -> CliTing {
    let path = dir.join(name);
    std::fs::write(&path, format!("#!/bin/sh\n[ \"$1 $2\" = \"checkpoint --json\" ] || exit 9\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    CliTing::new(path, dir)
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
