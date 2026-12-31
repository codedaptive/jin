// codechi:test zut
use crate::{idle_clock::IdleClock, status_gap::StatusGap, CliTing};
use cjin_ting::{NotReady, NotYetWhy};
use std::time::{Duration, Instant};

#[test]
fn asks_again_only_when_the_answer_can_change() {
    let now = Instant::now();
    let end = now + Duration::from_secs(3600);
    let fresh = Some(end);
    let long_past = Some(now - Duration::from_secs(60));
    let not_yet = NotReady::NotYet(NotYetWhy::Building);
    let incomplete = NotReady::Incomplete("part".into());
    let failed = NotReady::Failed("boom".into());
    let mut failures = Vec::new();
    for (state, gap, asked, expected) in [
        (&not_yet, StatusGap::Read, None, true),
        (&not_yet, StatusGap::Unread, None, true),
        (&incomplete, StatusGap::Late, None, true),
        (&incomplete, StatusGap::UnknownState, None, true),
        (&incomplete, StatusGap::Unread, None, false),
        (&failed, StatusGap::Read, None, false),
        (&NotReady::TooOld("1.0.0".into()), StatusGap::Read, None, false),
        (&NotReady::PlainText("all good".into()), StatusGap::Read, None, false),
        (&incomplete, StatusGap::Read, None, false),
        (&failed, StatusGap::Settled, None, false),
        (&incomplete, StatusGap::Read, fresh, true),
        (&incomplete, StatusGap::Read, long_past, false),
        (&failed, StatusGap::Settled, fresh, true),
        (&failed, StatusGap::Settled, long_past, false),
    ] {
        let ting = CliTing::new("ccting", "/r");
        *ting.idle.lock().unwrap() = IdleClock { asked, work_seen: false };
        let actual = ting.asks_again(state, gap, end);
        if actual != expected {
            failures.push(format!("{state:?} {gap:?} asked {asked:?}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
