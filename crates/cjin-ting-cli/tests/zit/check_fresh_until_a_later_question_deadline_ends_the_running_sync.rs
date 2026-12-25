// codechi:test zit
#![cfg(unix)]
#![allow(unused_imports)]

use crate::common;

use cjin_ting::{NotReady, TestFile, Ting, TingError};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

type Question = fn(&cjin_ting_cli::CliTing, Instant) -> Result<(), TingError>;

fn assert_stale_text(text: &str, max_seconds: u64) {
    let seconds = text.strip_prefix("stale: 1 file pending in Ting's index; still behind after asking Ting to catch up (ccting sync) for up to ")
        .and_then(|rest| rest.strip_suffix(" s"))
        .and_then(|number| number.parse::<u64>().ok())
        .unwrap_or_else(|| panic!("unexpected stale text: {text}"));
    assert!((1..=max_seconds).contains(&seconds), "stale duration {seconds} exceeds {max_seconds}");
}


#[test]
fn a_later_question_deadline_ends_the_running_sync() {
    let rows: [(&str, Question); 2] = [
        ("check_fresh", |ting, until| ting.check_fresh(until, &BTreeSet::new())),
        ("await_ready", |ting, until| ting.await_ready(until, &BTreeSet::new()).map_err(TingError::NotReady)),
    ];
    for (name, ask) in rows {
        let dir = tempfile::tempdir().unwrap();
        let ting = common::scripted_ting(dir.path(), r#"
if [ "$1" = sync ]; then
    echo $$ > "$DIR/pid-writing"
    mv "$DIR/pid-writing" "$DIR/syncpid"
    exec sleep 60
fi
if [ "$1" = status ]; then
    if [ -f "$DIR/stale-again" ]; then
        echo '{"initialized":true,"projectPath":"'"$DIR"'","version":"1.1.6","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":1,"modified":0,"removed":0}}'
    else
        echo 'READY_STATUS'
    fi
    exit 0
fi
[ "$1 $2" = "checkpoint --json" ] || exit 9
if [ -f "$DIR/syncpid" ] && [ ! -f "$DIR/stale-again" ]; then
    echo '{"pending":0,"fresh":true}'
else
    echo '{"pending":1,"fresh":false}'
    exit 3
fi
"#.replace("READY_STATUS", &common::ready_status(dir.path())).as_str()).with_catch_up(Duration::from_secs(30)).with_question_bound(Duration::from_secs(5));
        let started = Instant::now();
        let first = ting.check_fresh(started + Duration::from_secs(300), &BTreeSet::new());
        assert!(common::wait_for_file(&dir.path().join("syncpid")), "{name}: sync did not start");
        let pid = std::fs::read_to_string(dir.path().join("syncpid")).unwrap();
        let holder = common::Holder(pid.trim().to_owned());
        assert_eq!(first, Ok(()), "{name}");
        assert!(common::alive(&holder.0), "{name}: sync ended before the later question");
        std::fs::write(dir.path().join("stale-again"), "").unwrap();
        let until = Instant::now() + Duration::from_secs(1);
        let second = ask(&ting, until);
        let end = until + Duration::from_secs(3);
        while common::alive(&holder.0) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
        match (name, second) {
            ("check_fresh", Err(TingError::Other(text))) => {
                assert_stale_text(&text, 1);
            }
            ("await_ready", answer) => assert_eq!(answer, Err(TingError::NotReady(
                NotReady::Stale("pending changes: 1 added, 0 modified, 0 removed".into()),
            ))),
            (_, answer) => panic!("{name}: unexpected answer {answer:?}"),
        }
        assert!(!common::alive(&holder.0), "{name}: sync outlived the later deadline");
        assert!(Instant::now() <= end, "{name}: sync ended after the later deadline allowance");
        assert!(Instant::now() < started + Duration::from_secs(30), "{name}: sync lasted the whole catch-up window");
    }
}

