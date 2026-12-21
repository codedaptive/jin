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
fn stale_syncs_with_the_top_then_becomes_ready() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
if [ "$1" = sync ]; then
    printf '%s\n' "$@" > "$DIR/sync-args"
    touch "$DIR/synced"
    exit 0
fi
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
if [ -f "$DIR/synced" ]; then
    echo '{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
else
    echo '{"initialized":true,"index":{"state":"complete"},"pendingChanges":{"added":1,"modified":0,"removed":0}}'
fi
"#);
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(20)), Ok(()));
    assert_eq!(
        std::fs::read_to_string(dir.path().join("sync-args")).unwrap(),
        format!("sync\n{}\n", dir.path().display())
    );
}

#[test]
fn reindex_recommendation_indexes_the_top_then_becomes_ready() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
if [ "$1" = index ]; then
    printf '%s\n' "$@" >> "$DIR/index-args"
    touch "$DIR/indexed"
    exit 0
fi
if [ "$1" = sync ]; then touch "$DIR/synced"; exit 0; fi
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
if [ -f "$DIR/indexed" ]; then
    echo '{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
else
    echo '{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}'
fi
"#);
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(20)), Ok(()));
    assert_eq!(
        std::fs::read_to_string(dir.path().join("index-args")).ok(),
        Some(format!("index\n{}\n", dir.path().display()))
    );
    assert!(!dir.path().join("synced").exists());
}

#[test]
fn persistent_reindex_recommendation_indexes_only_once_per_wait() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
if [ "$1" = index ]; then
    printf '%s\n' "$@" >> "$DIR/index-args"
    exit 0
fi
if [ "$1" = sync ]; then touch "$DIR/synced"; exit 0; fi
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
echo '{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}'
"#);
    let until = Instant::now() + Duration::from_secs(3);
    assert_eq!(ting.await_ready(until), Err(NotReady::Stale("reindex recommended".into())));
    assert_eq!(
        std::fs::read_to_string(dir.path().join("index-args")).ok(),
        Some(format!("index\n{}\n", dir.path().display()))
    );
    assert!(!dir.path().join("synced").exists());
}

#[test]
fn unfinished_reindex_returns_stale_by_the_deadline() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
if [ "$1" = index ]; then
    printf '%s\n' "$@" >> "$DIR/index-args"
    exec sleep 30
fi
if [ "$1" = sync ]; then touch "$DIR/synced"; exit 0; fi
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
echo '{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}'
"#);
    let until = Instant::now() + Duration::from_secs(2);
    let answer = ting.await_ready(until);
    let returned = Instant::now();
    assert_eq!(answer, Err(NotReady::Stale("reindex recommended".into())));
    assert!(returned <= until + Duration::from_millis(1500));
    assert_eq!(
        std::fs::read_to_string(dir.path().join("index-args")).ok(),
        Some(format!("index\n{}\n", dir.path().display()))
    );
    assert!(!dir.path().join("synced").exists());
}

#[test]
fn persistent_staleness_returns_the_last_state_by_the_deadline() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
if [ "$1" = sync ]; then exit 0; fi
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
echo '{"initialized":true,"index":{"state":"complete"},"pendingChanges":{"added":1,"modified":0,"removed":0}}'
"#);
    let until = Instant::now() + Duration::from_secs(2);
    let answer = ting.await_ready(until);
    let returned = Instant::now();
    assert!(matches!(answer, Err(NotReady::Stale(_))), "{answer:?}");
    assert!(returned <= until + Duration::from_secs(3));
}

#[test]
fn a_queued_layer_build_is_waited_out_then_ready() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
[ "$1" = status ] || exit 9
if [ ! -f "$DIR/asked" ]; then
    touch "$DIR/asked"
    echo '{"initialized":true,"version":"1.1.4","projectPath":"/w/a","indexPath":"/w/a/.ccting","layerBuild":{"state":"queued","queuePlace":163}}'
    exit 0
fi
echo '{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
"#);
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(20)), Ok(()));
}

#[test]
fn late_status_waits_within_the_bound() {
    let cases = [
        ("late then full", "late", true, Ok(()), 2, Some(2)),
        ("late through bound", "late", false, Err(NotReady::Incomplete("ccting status did not read in time: pendingChanges, reindexRecommended, filesNeedingReindex".into())), 2, None),
        ("missing field", "missing", false, Err(NotReady::Incomplete("ccting status left out: filesNeedingReindex".into())), 1, Some(1)),
    ];
    let mut failures = Vec::new();
    for (name, kind, becomes_full, expected, minimum, exact) in cases {
        let dir = tempfile::tempdir().unwrap();
        let ting = scripted_ting(dir.path(), &format!(r#"
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
echo x >> "$DIR/calls"
if [ "{becomes_full}" = true ] && [ "$(wc -l < "$DIR/calls")" -ge 2 ]; then
    echo '{{"initialized":true,"version":"1.1.6","projectPath":"/work","indexPath":"/work/.ccting","pendingChanges":{{"added":0,"modified":0,"removed":0}},"rebuildInProgress":false,"index":{{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}},"layerBuild":{{"state":"built"}}}}'
elif [ "{kind}" = late ]; then
    echo '{{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"index":{{"state":"complete"}},"notReadInTime":["pendingChanges","reindexRecommended","filesNeedingReindex"]}}'
else
    echo '{{"initialized":true,"version":"1.1.6","pendingChanges":{{"added":0,"modified":0,"removed":0}},"rebuildInProgress":false,"index":{{"state":"complete","reindexRecommended":false}}}}'
fi
"#)).with_ready_bound(Duration::from_secs(1));
        let actual = ting.await_ready(Instant::now() + Duration::from_secs(1));
        let count = std::fs::read_to_string(dir.path().join("calls")).unwrap().lines().count();
        if actual != expected || count < minimum || exact.is_some_and(|n| count != n) {
            failures.push(format!("{name}: expected {expected:?}, calls >= {minimum} and exact {exact:?}; got {actual:?}, calls {count}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn missing_program_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let ting = CliTing::new(dir.path().join("no-such-ccting"), dir.path());
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(5)), Err(NotReady::Missing));
}

#[test]
fn a_silent_first_ask_is_retried_then_ready() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
[ "$1" = status ] || exit 9
if [ ! -f "$DIR/asked" ]; then
    touch "$DIR/asked"
    exec sleep 5
fi
echo '{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
"#).with_ready_bound(Duration::from_secs(1));
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(15)), Ok(()));
}

#[test]
fn an_ask_never_runs_past_until() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
[ "$1" = status ] || exit 9
exec sleep 30
"#).with_ready_bound(Duration::from_secs(30));
    let until = Instant::now() + Duration::from_secs(2);
    let answer = ting.await_ready(until);
    let returned = Instant::now();
    assert_eq!(answer, Err(NotReady::Silent(2)));
    assert!(returned <= until + Duration::from_millis(1500), "returned {:?} after deadline", returned.duration_since(until));
}
