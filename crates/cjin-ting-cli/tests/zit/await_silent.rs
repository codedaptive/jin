// codechi:test zit
#![cfg(unix)]
use crate::common;

use cjin_ting::{NotReady, NotYetWhy, Ting};
use cjin_ting_cli::CliTing;
use std::time::{Duration, Instant};

#[test]
fn await_ready_reports_silent_after_two_asks() {
    let dir = tempfile::tempdir().unwrap();
    let program = common::script(dir.path(), &format!("[ \"$1\" = status ] || exit 9\necho x >> {:?}/status-calls\nexec sleep 30", dir.path()));
    let ting = CliTing::new(program, dir.path()).with_ready_bound(Duration::from_secs(1));
    let until = Instant::now() + Duration::from_secs(3);
    let answer = ting.await_ready(until, &std::collections::BTreeSet::new());
    let asks = std::fs::read_to_string(dir.path().join("status-calls")).unwrap_or_default().lines().count();
    assert!(matches!(answer, Err(NotReady::Silent(1))) && asks >= 2, "{answer:?} after {asks} asks");
}

#[test]
fn await_ready_keeps_the_last_state_when_a_re_ask_is_silent() {
    let dir = tempfile::tempdir().unwrap();
    let program = common::script(dir.path(), &format!(r#"
[ "$1" = status ] || exit 9
echo x >> {:?}/status-calls
if [ "$(wc -l < {:?}/status-calls)" -gt 1 ]; then exec sleep 30; fi
printf '{{"initialized":true,"projectPath":"%s","version":"1.1.6","pendingChanges":{{"added":0,"modified":0,"removed":0}},"rebuildInProgress":false,"index":{{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}},"layerBuild":{{"state":"queued","queuePlace":3}}}}\n' {:?}
"#, dir.path(), dir.path(), dir.path()));
    let ting = CliTing::new(program, dir.path()).with_ready_bound(Duration::from_secs(3));
    let until = Instant::now() + Duration::from_secs(5);
    assert_eq!(ting.await_ready(until, &std::collections::BTreeSet::new()), Err(NotReady::NotYet(NotYetWhy::Queued(3))));
}
