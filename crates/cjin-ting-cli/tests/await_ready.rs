// codechi:test zit
#![cfg(unix)]

mod common;

use cjin_ting::{NotReady, Ting};
use std::time::{Duration, Instant};

#[test]
fn stale_syncs_with_the_top_then_becomes_ready() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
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
fn idle_incomplete_after_catch_up_is_asked_again_until_ready() {
    let cases = [("after sync", false), ("after sync work and index", true)];
    let mut failures = Vec::new();
    for (name, reindex) in cases {
        let dir = tempfile::tempdir().unwrap();
        let script = r#"
if [ "$1" = sync ]; then
    [ "$#" = 2 ] && [ "$2" = "$DIR" ] || exit 9
    echo sync >> "$DIR/sync-calls"; touch "$DIR/synced"; exit 0
fi
if [ "$1" = index ]; then
    [ "$#" = 2 ] && [ "$2" = "$DIR" ] || exit 9
    echo index >> "$DIR/index-calls"; touch "$DIR/indexed"; exit 0
fi
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
if [ ! -f "$DIR/synced" ]; then
    echo '{"initialized":true,"version":"1.1.6","pendingChanges":{"added":3,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
elif [ "REINDEX_CASE" = true ] && [ ! -f "$DIR/indexed" ]; then
    echo status >> "$DIR/status-after-sync"
    if [ "$(wc -l < "$DIR/status-after-sync")" -eq 1 ]; then
        echo '{"layerBuild":{"state":"running"}}'
    else
        echo '{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}'
    fi
else
    echo status >> "$DIR/status-after-catch-up"
    if [ "$(wc -l < "$DIR/status-after-catch-up")" -le 2 ]; then
        echo '{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0}}'
    else
        echo '{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
    fi
fi
"#.replace("REINDEX_CASE", if reindex { "true" } else { "false" });
        let ting = common::scripted_ting(dir.path(), &script);
        let actual = ting.await_ready(Instant::now() + Duration::from_secs(20));
        let syncs = std::fs::read_to_string(dir.path().join("sync-calls")).unwrap_or_default().lines().count();
        let indexes = std::fs::read_to_string(dir.path().join("index-calls")).unwrap_or_default().lines().count();
        let statuses = std::fs::read_to_string(dir.path().join("status-after-catch-up")).unwrap_or_default().lines().count();
        let expected_indexes = usize::from(reindex);
        if actual != Ok(()) || syncs != 1 || indexes != expected_indexes || statuses != 3 {
            failures.push(format!("{name}: expected Ok(()), 1 sync, {expected_indexes} index, 3 later statuses; got {actual:?}, {syncs} sync, {indexes} index, {statuses} later statuses"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn reindex_recommendation_indexes_the_top_then_becomes_ready() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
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
fn stale_syncs_then_a_reindex_recommendation_indexes_once_then_ready() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
if [ "$1" = sync ]; then echo sync >> "$DIR/sync-calls"; touch "$DIR/synced"; exit 0; fi
if [ "$1" = index ]; then echo index >> "$DIR/index-calls"; touch "$DIR/indexed"; exit 0; fi
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
if [ -f "$DIR/indexed" ]; then
    echo '{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
elif [ -f "$DIR/synced" ]; then
    echo '{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}'
else
    echo '{"initialized":true,"index":{"state":"complete"},"pendingChanges":{"added":1,"modified":0,"removed":0}}'
fi
"#);
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(20)), Ok(()));
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap().lines().count(), 1);
    assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap().lines().count(), 1);
}

#[test]
fn persistent_reindex_recommendation_indexes_only_once_per_wait() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
if [ "$1" = index ]; then
    printf '%s\n' "$@" >> "$DIR/index-args"
    exit 0
fi
if [ "$1" = sync ]; then touch "$DIR/synced"; exit 0; fi
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
echo '{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}'
"#);
    let until = Instant::now() + Duration::from_secs(5);
    assert_eq!(ting.await_ready(until), Err(NotReady::Stale("reindex recommended".into())));
    common::settled(dir.path());
    assert_eq!(
        std::fs::read_to_string(dir.path().join("index-args")).ok(),
        Some(format!("index\n{}\n", dir.path().display()))
    );
    assert!(!dir.path().join("synced").exists());
}

#[test]
fn stale_syncs_then_a_reindex_recommendation_outliving_its_index_returns_the_last_state_once_the_deadline_has_passed() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
if [ "$1" = sync ]; then echo sync >> "$DIR/sync-calls"; touch "$DIR/synced"; exit 0; fi
if [ "$1" = index ]; then echo index >> "$DIR/index-calls"; exit 0; fi
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
if [ -f "$DIR/index-calls" ]; then echo ask >> "$DIR/status-after-index"; fi
if [ -f "$DIR/synced" ]; then
    echo '{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}'
else
    echo '{"initialized":true,"index":{"state":"complete"},"pendingChanges":{"added":1,"modified":0,"removed":0}}'
fi
"#);
    let until = Instant::now() + Duration::from_secs(10);
    assert_eq!(ting.await_ready(until), Err(NotReady::Stale("reindex recommended".into())));
    assert!(Instant::now() >= until);
    common::settled(dir.path());
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap().lines().count(), 1);
    assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap().lines().count(), 1);
    assert!(std::fs::read_to_string(dir.path().join("status-after-index")).unwrap_or_default().lines().count() >= 3);
}

#[test]
fn unfinished_reindex_returns_the_last_state_once_the_deadline_has_passed() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
if [ "$1" = index ]; then
    printf '%s\n' "$@" >> "$DIR/index-args"
    exec sleep 30
fi
if [ "$1" = sync ]; then touch "$DIR/synced"; exit 0; fi
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
if [ -f "$DIR/index-args" ]; then echo ask >> "$DIR/status-after-index"; fi
echo '{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}'
"#);
    let until = Instant::now() + Duration::from_secs(10);
    let answer = ting.await_ready(until);
    assert_eq!(answer, Err(NotReady::Stale("reindex recommended".into())));
    assert!(Instant::now() >= until);
    common::settled(dir.path());
    assert_eq!(
        std::fs::read_to_string(dir.path().join("index-args")).ok(),
        Some(format!("index\n{}\n", dir.path().display()))
    );
    assert!(!dir.path().join("synced").exists());
    assert!(std::fs::read_to_string(dir.path().join("status-after-index")).unwrap_or_default().lines().count() >= 3);
}

#[test]
fn persistent_staleness_returns_the_last_state_once_the_deadline_has_passed() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
if [ "$1" = sync ]; then echo sync >> "$DIR/sync-calls"; exit 0; fi
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
if [ -f "$DIR/sync-calls" ]; then echo ask >> "$DIR/status-after-sync"; fi
echo '{"initialized":true,"index":{"state":"complete"},"pendingChanges":{"added":1,"modified":0,"removed":0}}'
"#);
    let until = Instant::now() + Duration::from_secs(10);
    let answer = ting.await_ready(until);
    let returned = Instant::now();
    assert_eq!(answer, Err(NotReady::Stale("pending changes: 1 added, 0 modified, 0 removed".into())));
    assert!(returned >= until);
    assert!(returned <= until + Duration::from_secs(3), "returned {:?} after until", returned - until);
    common::settled(dir.path());
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap().lines().count(), 1);
    assert!(std::fs::read_to_string(dir.path().join("status-after-sync")).unwrap_or_default().lines().count() >= 3);
}
