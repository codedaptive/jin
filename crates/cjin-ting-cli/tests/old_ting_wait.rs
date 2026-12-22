// codechi:test zit
#![cfg(unix)]

use cjin_ting::{NotReady, Ting};
use cjin_ting_cli::CliTing;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

fn scripted_ting(dir: &Path, body: &str) -> CliTing {
    let script = dir.join("ccting");
    std::fs::write(&script, format!("#!/bin/sh\nDIR={dir:?}\n{body}\n")).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    CliTing::new(script, dir)
}

#[test]
fn old_ting_wait_answers_too_old() {
    let cases = [
        ("partial rebuilding", r#"{"initialized":true,"version":"1.0.0","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":true,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"partial"}}"#),
        ("unknown layer", r#"{"initialized":true,"version":"1.0.0","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"building"}}"#),
        ("queued layer", r#"{"initialized":true,"version":"1.0.0","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"queued","queuePlace":4}}"#),
    ];
    let mut failures = Vec::new();
    for (name, status) in cases {
        let dir = tempfile::tempdir().unwrap();
        let ting = scripted_ting(dir.path(), &format!(r#"
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
echo '{status}'
"#));
        let actual = ting.await_ready(Instant::now() + Duration::from_secs(5));
        let expected = Err(NotReady::TooOld("1.0.0".into()));
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
