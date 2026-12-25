// codechi:test zit
#![cfg(unix)]
mod common;

use cjin_ting::Ting;
use common::{alive, gone, wait_for_file};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

struct Cleanup(PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        for name in ["indexpid", "holderpid"] {
            if let Ok(pid) = std::fs::read_to_string(self.0.join(name)) {
                let pid = pid.trim();
                let _ = Command::new("kill").args(["-KILL", pid]).stdout(Stdio::null()).stderr(Stdio::null()).status();
                let _ = gone(pid);
            }
        }
    }
}

#[test]
fn a_stop_ends_a_running_background_index_child_and_counts_it() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let _cleanup = Cleanup(top.to_path_buf());
    let ting = common::scripted_ting(top, r#"
case "$1" in
  --version) [ "$#" = 1 ] || exit 9; echo '1.1.6 (abc)' ;;
  tests)
    [ "$#" = 4 ] && [ "$2" = --json ] && [ "$3" = -p ] && [ "$4" = "$DIR" ] || exit 9
    if [ -f "$DIR/first-tests" ]; then
        while [ ! -s "$DIR/holderpid" ]; do sleep 0.01; done
        touch "$DIR/asking"
        exec sleep 30
    fi
    touch "$DIR/first-tests"
    echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}' ;;
  status)
    [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9
    printf '{"initialized":true,"version":"1.1.6","projectPath":"%s","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}\n' "$DIR" ;;
  index)
    [ "$#" = 2 ] && [ "$2" = "$DIR" ] || exit 9
    echo $$ > "$DIR/indexpid"
    trap '' TERM
    sleep 30 &
    echo $! > "$DIR/holderpid"
    wait ;;
  *) exit 9 ;;
esac
"#).with_catch_up(Duration::from_secs(40)).with_question_bound(Duration::from_secs(30));
    let at = top.to_path_buf();
    let stopper = std::thread::spawn(move || {
        assert!(wait_for_file(&at.join("asking")), "index and tests call did not become stoppable");
        let index = std::fs::read_to_string(at.join("indexpid")).unwrap().trim().to_string();
        let holder = std::fs::read_to_string(at.join("holderpid")).unwrap().trim().to_string();
        assert!(alive(&index), "index {index} was not alive before the stop");
        assert!(alive(&holder), "holder {holder} was not alive before the stop");
        let before = cjin_runner::runs_ended();
        cjin_runner::request_stop();
        (index, holder, before)
    });
    let answer = ting.test_files(&std::collections::BTreeSet::new());
    let (index, holder, before) = stopper.join().unwrap();
    assert!(answer.is_err(), "{answer:?}");
    assert!(gone(&index), "index {index} was still alive after the stop");
    assert!(gone(&holder), "holder {holder} was still alive after the stop");
    assert_eq!(cjin_runner::runs_ended(), before + 2);
}
