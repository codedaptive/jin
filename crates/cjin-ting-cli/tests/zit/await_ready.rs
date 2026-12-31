// codechi:test zit
#![cfg(unix)]

use crate::common;

use cjin_ting::{NotReady, Ting};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[test]
fn await_ready_classifies_work_and_catch_up() {
    let cases = [
        ("work then idle", "work_idle", 3, 1, 0, "incomplete"),
        ("idle without catch-up", "idle", 1, 0, 0, "incomplete"),
        ("unknown index state", "unknown_index", 2, 0, 0, "ready"),
        ("unknown layer is not work", "unknown_layer", 4, 1, 0, "ready"),
        ("queued without place", "queued", 2, 0, 0, "ready"),
        ("pending after index", "index_pending", 0, 0, 1, "stale"),
        ("pending with unknown sync state", "sync_unknown_pending", 0, 1, 0, "ready"),
    ];
    let mut failures = Vec::new();
    for (name, case, statuses, syncs, indexes, expected) in cases {
        let dir = tempfile::tempdir().unwrap();
        let script = r#"
case "$1" in
  sync) echo x >> "$DIR/sync-calls"; exit 0 ;;
  index) echo x >> "$DIR/index-calls"; exit 0 ;;
  status) [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9 ;;
  *) exit 9 ;;
esac
echo x >> "$DIR/status-calls"
n=$(wc -l < "$DIR/status-calls" | tr -d ' ')
if [ "CASE" = sync_unknown_pending ] && [ ! -f "$DIR/sync-calls" ]; then
    echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":1,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{"state":"building"}}'
    exit 0
fi
state=complete
pending=0
recommend=false
layer=built
case "CASE:$n" in
  work_idle:1|unknown_layer:1) pending=1 ;;
  work_idle:2) layer=running ;;
  work_idle:3|idle:1|unknown_layer:3) state=partial ;;
  unknown_layer:2) layer=warming ;;
  unknown_index:1) state=warming ;;
  queued:1) printf '{"indexBuild":"queued","root":"%s"}\n' "$DIR"; exit 75 ;;
  index_pending:1) recommend=true ;;
  index_pending:*) pending=1 ;;
esac
printf '{"initialized":true,"projectPath":"%s","version":"1.1.6","pendingChanges":{"added":%s,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"%s","reindexRecommended":%s,"filesNeedingReindex":0},"layerBuild":{"state":"%s"}}\n' "$DIR" "$pending" "$state" "$recommend" "$layer"
"#.replace("CASE", case);
        let ting = common::scripted_ting(dir.path(), &script);
        let actual = ting.await_ready(Instant::now() + Duration::from_secs(2), &std::collections::BTreeSet::new());
        let count = |file: &str| std::fs::read_to_string(dir.path().join(file)).unwrap_or_default().lines().count();
        let got_statuses = count("status-calls");
        let got_syncs = count("sync-calls");
        let got_indexes = count("index-calls");
        let matches = match expected {
            "ready" => actual == Ok(()),
            "incomplete" => matches!(&actual, Err(NotReady::Incomplete(why)) if why == "index state partial"),
            "stale" => matches!(&actual, Err(NotReady::Stale(why)) if why == "pending changes: 1 added, 0 modified, 0 removed"),
            _ => false,
        };
        if !matches || (statuses != 0 && got_statuses != statuses) || got_syncs != syncs || got_indexes != indexes {
            failures.push(format!("{name}: got {actual:?}, {got_statuses} statuses, {got_syncs} syncs, {got_indexes} indexes"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn await_ready_layer_without_state_at_once() {
    let cases = [
        ("missing state", "{}", "null", "ccting status left out: layerBuild.state"),
        ("null state while syncing", r#"{"state":null}"#, r#"{"state":"running"}"#, "ccting status left out: layerBuild.state"),
        ("numeric state", r#"{"state":5}"#, "null", "ccting status gave a state Jin does not know: "),
        ("fractional place", r#"{"state":"queued","queuePlace":2.5}"#, "null", "ccting status gave a state Jin does not know: "),
        ("running fractional place", r#"{"state":"running","queuePlace":2.5}"#, "null", "ccting status gave a state Jin does not know: "),
    ];
    let mut failures = Vec::new();
    for (name, layer, sync, expected) in cases {
        let dir = tempfile::tempdir().unwrap();
        let script = r#"
case "$1" in
  sync) echo x >> "$DIR/sync-calls"; exit 0 ;;
  index) echo x >> "$DIR/index-calls"; exit 0 ;;
  status) [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9 ;;
  *) exit 9 ;;
esac
echo x >> "$DIR/status-calls"
echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":LAYER,"indexSync":INDEX_SYNC}'
"#.replace("LAYER", layer).replace("INDEX_SYNC", sync);
        let ting = common::scripted_ting(dir.path(), &script);
        let actual = ting.await_ready(Instant::now() + Duration::from_secs(10), &std::collections::BTreeSet::new());
        let count = |file: &str| std::fs::read_to_string(dir.path().join(file)).unwrap_or_default().lines().count();
        let counts = (count("status-calls"), count("sync-calls"), count("index-calls"));
        let matches = matches!(&actual, Err(NotReady::Incomplete(why)) if if expected.ends_with(": ") { why.starts_with(expected) } else { why == expected });
        if !matches || counts != (1, 0, 0) {
            failures.push(format!("{name}: got {actual:?}, calls {counts:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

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
    echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
else
    echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":1,"modified":0,"removed":0}}'
fi
"#);
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(20), &std::collections::BTreeSet::new()), Ok(()));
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
    echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":3,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
elif [ "REINDEX_CASE" = true ] && [ ! -f "$DIR/indexed" ]; then
    echo status >> "$DIR/status-after-sync"
    if [ "$(wc -l < "$DIR/status-after-sync")" -eq 1 ]; then
        echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"running"}}'
    else
        echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}'
    fi
else
    echo status >> "$DIR/status-after-catch-up"
    if [ "$(wc -l < "$DIR/status-after-catch-up")" -le 2 ]; then
        echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0}}'
    else
        echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
    fi
fi
"#.replace("REINDEX_CASE", if reindex { "true" } else { "false" });
        let ting = common::scripted_ting(dir.path(), &script);
        let actual = ting.await_ready(Instant::now() + Duration::from_secs(20), &std::collections::BTreeSet::new());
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
fn unknown_sync_catches_up_then_becomes_ready() {
    let cases = [
        ("recommendation", r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0},"indexSync":{"state":"building"}}"#, 0, 1),
        ("files", r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5},"indexSync":{"state":"building"}}"#, 1, 0),
    ];
    let mut failures = Vec::new();
    for (name, initial, syncs, indexes) in cases {
        let dir = tempfile::tempdir().unwrap();
        let script = r#"
case "$1" in
  sync) echo x >> "$DIR/sync-calls"; exit 0 ;;
  index) echo x >> "$DIR/index-calls"; exit 0 ;;
  status) [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9 ;;
  *) exit 9 ;;
esac
if [ -f "$DIR/sync-calls" ] || [ -f "$DIR/index-calls" ]; then
    echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
else
    echo 'INITIAL_STATUS'
fi
"#.replace("INITIAL_STATUS", &common::status_for_top(initial, dir.path()));
        let ting = common::scripted_ting(dir.path(), &script);
        let actual = ting.await_ready(Instant::now() + Duration::from_secs(20), &std::collections::BTreeSet::new());
        common::settled(dir.path());
        let count = |file: &str| std::fs::read_to_string(dir.path().join(file)).unwrap_or_default().lines().count();
        let counts = (count("sync-calls"), count("index-calls"));
        if actual != Ok(()) || counts != (syncs, indexes) {
            failures.push(format!("{name}: expected Ok(()), {syncs} sync, {indexes} index; got {actual:?}, {counts:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn catch_up_precedes_settled_failure_or_incomplete() {
    let cases = [
        ("failed index with files", r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":5}}"#, r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":0}}"#, 1, 0, Err(NotReady::Failed("index state failed".into()))),
        ("failed index with recommendation", r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"failed","reindexRecommended":true,"filesNeedingReindex":0}}"#, r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":0}}"#, 0, 1, Err(NotReady::Failed("index state failed".into()))),
        ("partial index with pending", r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":1,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0}}"#, r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0}}"#, 1, 0, Err(NotReady::Incomplete("index state partial".into()))),
        ("failed layer with pending", r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":1,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"failed","message":"x"}}"#, r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"failed","message":"x"}}"#, 1, 0, Err(NotReady::Failed("layer build failed: x".into()))),
    ];
    let mut failures = Vec::new();
    for (name, initial, after, syncs, indexes, expected) in cases {
        let dir = tempfile::tempdir().unwrap();
        let script = r#"
case "$1" in
  sync) echo x >> "$DIR/sync-calls"; exit 0 ;;
  index) echo x >> "$DIR/index-calls"; exit 0 ;;
  status) [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9 ;;
  *) exit 9 ;;
esac
if [ -f "$DIR/sync-calls" ] || [ -f "$DIR/index-calls" ]; then
    echo x >> "$DIR/status-after-catch-up"
    echo 'AFTER_STATUS'
else
    echo 'INITIAL_STATUS'
fi
"#.replace("INITIAL_STATUS", &common::status_for_top(initial, dir.path()))
            .replace("AFTER_STATUS", &common::status_for_top(after, dir.path()));
        let ting = common::scripted_ting(dir.path(), &script).with_idle_floor(Duration::from_secs(1));
        let actual = ting.await_ready(Instant::now() + Duration::from_secs(20), &std::collections::BTreeSet::new());
        common::settled(dir.path());
        let count = |file: &str| std::fs::read_to_string(dir.path().join(file)).unwrap_or_default().lines().count();
        let counts = (count("sync-calls"), count("index-calls"), count("status-after-catch-up"));
        if actual != expected || counts.0 != syncs || counts.1 != indexes || counts.2 < 2 {
            failures.push(format!("{name}: expected {expected:?}, {syncs} sync, {indexes} index, at least 2 later statuses; got {actual:?}, {counts:?}"));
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
    echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
else
    echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}'
fi
"#);
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(20), &std::collections::BTreeSet::new()), Ok(()));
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
    echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
elif [ -f "$DIR/synced" ]; then
    echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}'
else
    echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":1,"modified":0,"removed":0}}'
fi
"#);
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(20), &std::collections::BTreeSet::new()), Ok(()));
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap().lines().count(), 1);
    assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap().lines().count(), 1);
}

#[test]
fn a_sync_running_before_a_reindex_finishes_without_restarting() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), &r#"
case "$1" in
  sync)
    echo sync >> "$DIR/sync-calls"
    touch "$DIR/sync-started"
    while [ ! -f "$DIR/release-sync" ]; do sleep 0.05; done
    touch "$DIR/sync-finished" ;;
  index)
    echo index >> "$DIR/index-calls"
    if [ -f "$DIR/sync-finished" ]; then touch "$DIR/index-after-sync"; fi
    touch "$DIR/indexed" ;;
  status)
    if [ -f "$DIR/sync-started" ] && [ -f "$DIR/recommendation-seen" ] && [ ! -f "$DIR/sync-finished" ]; then
      touch "$DIR/release-sync"
      while [ ! -f "$DIR/sync-finished" ]; do sleep 0.05; done
    fi
    if [ -f "$DIR/indexed" ]; then
      echo 'READY_STATUS'
    elif [ -f "$DIR/sync-finished" ] && [ ! -f "$DIR/stale-after-sync" ]; then
      touch "$DIR/stale-after-sync"
      echo 'STALE_STATUS'
    elif [ -f "$DIR/sync-started" ]; then
      if [ ! -f "$DIR/recommendation-seen" ]; then touch "$DIR/recommendation-seen"; fi
      echo 'REINDEX_STATUS'
    else
      echo 'STALE_STATUS'
    fi ;;
  *) exit 9 ;;
esac
"#.replace("READY_STATUS", &common::ready_status(dir.path()))
        .replace("REINDEX_STATUS", &common::ready_status(dir.path()).replace("\"reindexRecommended\":false", "\"reindexRecommended\":true"))
        .replace("STALE_STATUS", &common::ready_status(dir.path()).replace("\"added\":0", "\"added\":1")));
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(20), &std::collections::BTreeSet::new()), Ok(()));
    common::settled(dir.path());
    assert!(dir.path().join("recommendation-seen").exists());
    assert!(dir.path().join("sync-finished").exists());
    assert!(dir.path().join("stale-after-sync").exists());
    assert!(dir.path().join("index-after-sync").exists());
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap(), "sync\n");
    assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap(), "index\n");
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
echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}'
"#);
    let until = Instant::now() + Duration::from_secs(5);
    assert_eq!(ting.await_ready(until, &std::collections::BTreeSet::new()), Err(NotReady::Stale("reindex recommended".into())));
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
    echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}'
else
    echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":1,"modified":0,"removed":0}}'
fi
"#);
    let until = Instant::now() + Duration::from_secs(3);
    assert_eq!(ting.await_ready(until, &std::collections::BTreeSet::new()), Err(NotReady::Stale("reindex recommended".into())));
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
echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}'
"#);
    let until = Instant::now() + Duration::from_secs(3);
    let answer = ting.await_ready(until, &std::collections::BTreeSet::new());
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
perl -MTime::HiRes=time -e 'printf "%d\n", time*1000' >> "$DIR/ask-stamps"
if [ "$1" = sync ]; then echo sync >> "$DIR/sync-calls"; exit 0; fi
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
if [ -f "$DIR/sync-calls" ]; then echo ask >> "$DIR/status-after-sync"; fi
echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":1,"modified":0,"removed":0}}'
"#);
    let until = Instant::now() + Duration::from_secs(3);
    let bound = (SystemTime::now().duration_since(UNIX_EPOCH).unwrap() + Duration::from_secs(3)).as_millis();
    let answer = ting.await_ready(until, &std::collections::BTreeSet::new());
    let returned = Instant::now();
    assert_eq!(answer, Err(NotReady::Stale("pending changes: 1 added, 0 modified, 0 removed".into())));
    assert!(returned >= until);
    common::settled(dir.path());
    let stamps: Vec<u128> = std::fs::read_to_string(dir.path().join("ask-stamps")).unwrap().lines().map(|line| line.parse().unwrap()).collect();
    assert!(!stamps.is_empty());
    assert!(stamps.iter().all(|stamp| *stamp < bound + cjin_ting_cli::PAUSE.as_millis()), "asked after {bound}: {stamps:?}");
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap().lines().count(), 1);
    assert!(std::fs::read_to_string(dir.path().join("status-after-sync")).unwrap_or_default().lines().count() >= 3);
}
