// codechi:test zit
#![cfg(unix)]

use crate::common;

use cjin_ting::{NotReady, NotYetWhy, Ting};
use cjin_ting_cli::CliTing;
use std::time::{Duration, Instant};

#[test]
fn a_queued_layer_build_is_waited_out_then_ready() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
[ "$1" = status ] || exit 9
if [ ! -f "$DIR/asked" ]; then
    touch "$DIR/asked"
    echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.4","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"queued","queuePlace":163}}'
    exit 0
fi
echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
"#);
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(20), &std::collections::BTreeSet::new()), Ok(()));
}

#[test]
fn late_status_waits_within_the_bound() {
    let cases = [
        ("late then full", "late", true, Ok(()), 2, Some(2)),
        ("late through bound", "late", false, Err(NotReady::Incomplete("ccting status did not read in time: pendingChanges, reindexRecommended, filesNeedingReindex".into())), 2, None),
        ("late index then full", "index_late", true, Ok(()), 2, Some(2)),
        ("late index through bound", "index_late", false, Err(NotReady::Incomplete("ccting status did not read in time: state, reindexRecommended, filesNeedingReindex".into())), 2, None),
        ("missing field", "missing", false, Err(NotReady::Incomplete("ccting status left out: filesNeedingReindex".into())), 1, Some(1)),
        ("late layer state through bound", "layer_state", false, Err(NotReady::Incomplete("ccting status did not read in time: layerBuild.state".into())), 2, None),
        ("late layer then full", "layer", true, Ok(()), 2, Some(2)),
        ("unknown indexSync through bound", "sync_unknown", false, Err(NotReady::NotYet(NotYetWhy::Building)), 2, None),
        ("partial index with late pendingChanges then full", "partial_late", true, Ok(()), 2, Some(2)),
        ("partial layer with late part then full", "layer_partial_late", true, Ok(()), 2, Some(2)),
        ("partial layer with late part through bound", "layer_partial_late", false, Err(NotReady::Incomplete("ccting status did not read in time: filesNeedingReindex".into())), 2, None),
    ];
    let mut failures = Vec::new();
    for (name, kind, becomes_full, expected, minimum, exact) in cases {
        let dir = tempfile::tempdir().unwrap();
        let ting = common::scripted_ting(dir.path(), &format!(r#"
[ "$1" = status ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] && [ "$#" = 3 ] || exit 9
echo x >> "$DIR/calls"
if [ "{becomes_full}" = true ] && [ "$(wc -l < "$DIR/calls")" -ge 2 ]; then
    echo '{{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{{"added":0,"modified":0,"removed":0}},"rebuildInProgress":false,"index":{{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}},"layerBuild":{{"state":"built"}}}}'
elif [ "{kind}" = late ]; then
    echo '{{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","rebuildInProgress":false,"index":{{"state":"complete"}},"notReadInTime":["pendingChanges","reindexRecommended","filesNeedingReindex"]}}'
elif [ "{kind}" = index_late ]; then
    echo '{{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{{"added":0,"modified":0,"removed":0}},"rebuildInProgress":false,"index":{{"reindexRecommended":false,"filesNeedingReindex":0}},"notReadInTime":["index"]}}'
elif [ "{kind}" = sync_unknown ]; then
    echo '{{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{{"added":0,"modified":0,"removed":0}},"rebuildInProgress":false,"index":{{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}},"indexSync":{{"state":"building"}}}}'
elif [ "{kind}" = partial_late ]; then
    echo '{{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","rebuildInProgress":false,"index":{{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0}},"notReadInTime":["pendingChanges"]}}'
elif [ "{kind}" = layer_partial_late ]; then
    echo '{{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{{"added":0,"modified":0,"removed":0}},"rebuildInProgress":false,"index":{{"state":"complete","reindexRecommended":false}},"layerBuild":{{"state":"partial"}},"notReadInTime":["filesNeedingReindex"]}}'
elif [ "{kind}" = layer_state ] || [ "{kind}" = layer ]; then
    if [ "{kind}" = layer_state ]; then late=layerBuild.state; else late=layerBuild; fi
    echo '{{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{{"added":0,"modified":0,"removed":0}},"rebuildInProgress":false,"index":{{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}},"layerBuild":{{}},"notReadInTime":["'"$late"'"]}}'
else
    echo '{{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","pendingChanges":{{"added":0,"modified":0,"removed":0}},"rebuildInProgress":false,"index":{{"state":"complete","reindexRecommended":false}}}}'
fi
"#));
        let window = Duration::from_secs(if becomes_full { 3 } else { 1 });
        let ting = ting.with_ready_bound(window);
        let actual = ting.await_ready(Instant::now() + window, &std::collections::BTreeSet::new());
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
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(5), &std::collections::BTreeSet::new()), Err(NotReady::Missing));
}

#[test]
fn a_silent_first_ask_is_retried_then_ready() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
[ "$1" = status ] || exit 9
if [ ! -f "$DIR/asked" ]; then
    touch "$DIR/asked"
    exec sleep 5
fi
echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}'
"#).with_ready_bound(Duration::from_secs(1));
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(15), &std::collections::BTreeSet::new()), Ok(()));
}

#[test]
fn an_ask_never_runs_past_until() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
[ "$1" = status ] || exit 9
echo $$ > "$DIR/pid"
sleep 30
touch "$DIR/ended"
"#).with_ready_bound(Duration::from_secs(30));
    let until = Instant::now() + Duration::from_secs(2);
    let answer = ting.await_ready(until, &std::collections::BTreeSet::new());
    assert_eq!(answer, Err(NotReady::Silent(2)));
    let pid = std::fs::read_to_string(dir.path().join("pid")).unwrap();
    assert!(common::gone(pid.trim()), "the ask {} was not stopped", pid.trim());
    assert!(!dir.path().join("ended").exists(), "the ask ran to its own end instead of being stopped");
}
