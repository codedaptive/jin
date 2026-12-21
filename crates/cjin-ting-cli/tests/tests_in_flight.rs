// codechi:test zit
#![cfg(unix)]

use cjin_ting::{NotReady, NotYetWhy, Ting, TingError};
use cjin_ting_cli::CliTing;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

fn scripted_ting(dir: &Path, body: &str) -> CliTing {
    let script = dir.join("ccting");
    std::fs::write(&script, format!("#!/bin/sh\nDIR={dir:?}\n{body}\n")).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    CliTing::new(script, dir)
}

#[test]
fn incomplete_tests_report_builds_in_flight() {
    let cases = [
        ("layerBuild running", r#"{"layerBuild":{"state":"running"}}"#, NotReady::NotYet(NotYetWhy::Building)),
        ("layerBuild queued", r#"{"layerBuild":{"state":"queued"}}"#, NotReady::NotYet(NotYetWhy::Building)),
        ("layerBuild waiting", r#"{"layerBuild":{"state":"waiting"}}"#, NotReady::NotYet(NotYetWhy::Building)),
        ("indexSync running", r#"{"indexSync":{"state":"running"}}"#, NotReady::NotYet(NotYetWhy::Building)),
        ("indexSync queued", r#"{"indexSync":{"state":"queued"}}"#, NotReady::NotYet(NotYetWhy::Building)),
        ("indexJob rebuildingOrRemoving", r#"{"indexJob":"rebuildingOrRemoving"}"#, NotReady::NotYet(NotYetWhy::Building)),
        ("complete status", r#"{"initialized":true,"index":{"state":"complete"}}"#, NotReady::Incomplete("incomplete-index: indexing files".into())),
        ("layerBuild built", r#"{"initialized":true,"index":{"state":"complete"},"layerBuild":{"state":"built"}}"#, NotReady::Incomplete("incomplete-index: indexing files".into())),
    ];
    let mut failures = Vec::new();
    for (name, status, expected) in cases {
        let dir = tempfile::tempdir().unwrap();
        let ting = scripted_ting(dir.path(), &format!(r#"
case "$1" in
  --version) [ "$#" = 1 ] || exit 9; echo '1.1.6 (abc)' ;;
  tests) [ "$#" = 4 ] && [ "$2" = --json ] && [ "$3" = -p ] && [ "$4" = "$DIR" ] || exit 9; echo '{{"tests":[],"completeness":{{"complete":false,"reasons":[{{"kind":"incomplete-index","detail":"indexing files"}}]}}}}' ;;
  status) [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9; echo '{status}' ;;
  *) exit 9 ;;
esac
"#));
        let actual = ting.test_files();
        let expected = Err(TingError::NotReady(expected));
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
