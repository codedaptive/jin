// codechi:test zit
#![cfg(unix)]

use crate::common;

use cjin_ting::{NotReady, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[test]
fn check_fresh_after_the_window_starts_the_one_index_under_until() {
    let mut failures = Vec::new();
    for name in ["clears", "persistent"] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            if name == "persistent" { std::fs::write(dir.path().join("persistent"), "").unwrap(); }
            let ting = common::scripted_ting(dir.path(), r#"
perl -MTime::HiRes=time -e 'printf "%d\n", time*1000' >> "$DIR/ask-stamps" || exit 9
if [ -f "$DIR/cleared" ]; then : > "$DIR/asked-after-clear"; fi
case "$1" in
  sync) echo sync >> "$DIR/sync-calls"; touch "$DIR/synced" ;;
  index) echo index >> "$DIR/index-calls"; touch "$DIR/indexed" ;;
  checkpoint)
    if [ -f "$DIR/synced" ]; then echo '{"pending":0,"fresh":true}';
    else echo '{"pending":1,"fresh":false}'; exit 3; fi ;;
  status)
    recommended=false
    if [ -f "$DIR/recommend" ] && { [ ! -f "$DIR/indexed" ] || [ -f "$DIR/persistent" ]; }; then recommended=true; fi
    if [ -f "$DIR/indexed" ] && [ "$recommended" = false ]; then : > "$DIR/cleared"; fi
    echo "{\"initialized\":true,\"projectPath\":\"$DIR\",\"version\":\"1.1.6\",\"pendingChanges\":{\"added\":0,\"modified\":0,\"removed\":0},\"rebuildInProgress\":false,\"index\":{\"state\":\"complete\",\"reindexRecommended\":$recommended,\"filesNeedingReindex\":0}}" ;;
  *) exit 9 ;;
esac
"#).with_question_bound(Duration::from_secs(3));
            let began = Instant::now();
            assert_eq!(ting.check_fresh(began + Duration::from_secs(10), &BTreeSet::new()), Ok(()), "{name}");
            assert!(!dir.path().join("index-calls").exists(), "{name}");
            let ting = ting.with_catch_up(Duration::from_millis(300));
            std::thread::sleep((began + Duration::from_millis(500)).saturating_duration_since(Instant::now()));
            std::fs::write(dir.path().join("recommend"), "").unwrap();
            let stamps = dir.path().join("ask-stamps");
            std::fs::write(&stamps, "").unwrap();
            let window = Duration::from_secs(2);
            let until = Instant::now() + window;
            let bound = (SystemTime::now().duration_since(UNIX_EPOCH).unwrap() + window).as_millis();
            let answer = ting.check_fresh(until, &BTreeSet::new());
            if name == "persistent" {
                assert_eq!(answer, Err(TingError::NotReady(NotReady::Stale("reindex recommended".into()))), "{name}");
                assert!(Instant::now() >= until - Duration::from_millis(250), "{name}");
            } else {
                assert_eq!(answer, Ok(()), "{name}");
                assert!(dir.path().join("cleared").exists(), "{name}");
                assert!(!dir.path().join("asked-after-clear").exists(), "{name}");
            }
            let stamps = std::fs::read_to_string(stamps).unwrap();
            assert!(!stamps.is_empty(), "{name}");
            assert!(stamps.lines().all(|stamp| stamp.parse::<u128>().unwrap() < bound + cjin_ting_cli::PAUSE.as_millis()), "{name}: {stamps:?} after {bound}");
            assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap(), "sync\n", "{name}");
            assert_eq!(std::fs::read_to_string(dir.path().join("index-calls")).unwrap(), "index\n", "{name}");
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

