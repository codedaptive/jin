#![cfg(unix)]
#![allow(unused_imports)]

mod common;

use cjin_ting::{NotReady, TestFile, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

#[test]
fn check_fresh_after_a_sync_reads_the_reindex_part() {
    let ready = common::ready_status(std::path::Path::new("TOP"));
    let missing = ready.replace(",\"reindexRecommended\":false", "");
    let late = missing.replace("\"initialized\":true", "\"initialized\":true,\"notReadInTime\":[\"reindexRecommended\"]");
    let pending = ready.replace("\"added\":0", "\"added\":1");
    let queued = ready.replace("\"layerBuild\":{\"state\":\"built\"}", "\"layerBuild\":{\"state\":\"queued\",\"queuePlace\":2}");
    let rows = [
        ("failed", "", Some(Err(TingError::NotReady(NotReady::Failed("boom".into())))), 2, false),
        ("plain", "", Some(Err(TingError::NotReady(NotReady::PlainText("all good".into())))), 2, false),
        ("missing", missing.as_str(), Some(Err(TingError::NotReady(NotReady::Incomplete("ccting status left out: reindexRecommended".into())))), 2, false),
        ("late", late.as_str(), Some(Ok(())), 3, false),
        ("pending", pending.as_str(), Some(Ok(())), 3, false),
        ("queued", queued.as_str(), Some(Ok(())), 3, false),
        ("left_out", pending.as_str(), Some(Ok(())), 2, false),
        ("cut_until", "", None, 2, false),
        ("cut_within", "", Some(Err(TingError::NotReady(NotReady::StoppedAtBound))), 2, true),
    ];
    let mut failures = Vec::new();
    for (name, first_status, expected, calls, within) in rows {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(dir.path().join("mode"), name).unwrap();
            std::fs::write(dir.path().join("first-status"), first_status.replace("\"TOP\"", &serde_json::to_string(dir.path()).unwrap())).unwrap();
            let began = Instant::now();
            let until = began + Duration::from_secs(if within { 300 } else { 3 });
            let ting = common::scripted_ting(dir.path(), &r#"
case "$1" in
  sync) echo sync >> "$DIR/sync-calls"; touch "$DIR/synced" ;;
  index) echo index >> "$DIR/index-calls" ;;
  checkpoint)
    if [ "$(cat "$DIR/mode")" = left_out ]; then
      if [ -f "$DIR/synced" ]; then file=gen/x.rs; else file=src/a.rs; fi
      echo "{\"pending\":1,\"fresh\":false,\"completeness\":{\"reasons\":[{\"kind\":\"stale\",\"detail\":\"pending: $file\"}]}}"
      exit 3
    fi
    if [ -f "$DIR/synced" ]; then echo '{"pending":0,"fresh":true}';
    else echo '{"pending":1,"fresh":false}'; exit 3; fi ;;
  status)
    echo status >> "$DIR/status-calls"
    if [ ! -f "$DIR/synced" ]; then echo 'READY_STATUS'; exit 0; fi
    if [ "$(cat "$DIR/mode")" = left_out ]; then cat "$DIR/first-status"; exit 0; fi
    if [ -f "$DIR/status-seen" ]; then echo 'READY_STATUS'; exit 0; fi
    touch "$DIR/status-seen"
    case "$(cat "$DIR/mode")" in
      failed) echo boom >&2; exit 4 ;;
      plain) echo 'all good' ;;
      cut_until|cut_within) exec sleep 30 ;;
      *) cat "$DIR/first-status" ;;
    esac ;;
  *) exit 9 ;;
esac
"#.replace("READY_STATUS", &common::ready_status(dir.path())))
                .with_catch_up(Duration::from_secs(3))
                .with_question_bound(Duration::from_secs(3))
                .with_deadline(within.then_some(began + Duration::from_secs(3)));
            let left_out = if name == "left_out" { BTreeSet::from(["gen".to_string()]) } else { BTreeSet::new() };
            let answer = ting.check_fresh(until, &left_out);
            if let Some(expected) = expected {
                assert_eq!(answer, expected, "{name}");
            } else {
                match answer {
                    Err(TingError::NotReady(NotReady::Silent(n))) => assert!((1..=3).contains(&n), "{name}: {n}"),
                    answer => panic!("{name}: unexpected answer {answer:?}"),
                }
            }
            assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap(), "sync\n", "{name}");
            assert_eq!(std::fs::read_to_string(dir.path().join("status-calls")).unwrap().lines().count(), calls, "{name}");
            if name == "left_out" { assert!(!dir.path().join("index-calls").exists(), "{name}"); }
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

