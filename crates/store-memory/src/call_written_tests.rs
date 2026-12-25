// codechi:test zut
use super::{CallState, Held, State};
use cjin_store::{CallKind, CallStart};
use std::time::{Duration, UNIX_EPOCH};

const MIDNIGHT: &str = "1970-01-01T00:00:00Z";
const ONE: &str = "1970-01-01T01:00:00Z";

fn held(results: &[&str]) -> Held {
    Held { results: results.iter().map(|id| id.to_string()).collect(), ..Held::default() }
}

#[test]
fn call_written_opens_renews_or_ages_out_only_on_a_write() {
    let start = |commit: Option<&str>| CallStart {
        pid: 9, started_ms: 5, folder: "/work".into(), commit: commit.map(str::to_owned), kind: CallKind::Prove,
    };
    let head = || start(Some("head"));
    let (tagged, open) = (CallState::Tagged(head()), CallState::Open(head(), 1));
    type Hold<'a> = Option<(&'a str, &'a [&'a str])>;
    let cases: [(&str, &CallState, bool, &[&str], u64, CallState, Option<(CallStart, &str)>, Hold); 8] = [
        ("open on a hold", &tagged, true, &["new"], 0, open.clone(), Some((head(), MIDNIGHT)), Some((MIDNIGHT, &["new"]))),
        ("open on a row", &tagged, true, &[], 0, open.clone(), Some((head(), MIDNIGHT)), Some((MIDNIGHT, &[]))),
        ("open without a commit", &CallState::Tagged(start(Some(""))), true, &[], 0, CallState::Open(start(None), 1),
            Some((start(None), MIDNIGHT)), Some((MIDNIGHT, &[]))),
        ("tagged, no write", &tagged, false, &[], 0, tagged.clone(), None, None),
        ("renew at the hour", &open, true, &["new"], 3600, open.clone(), Some((head(), ONE)), Some((ONE, &["new", "old"]))),
        ("open, no write", &open, false, &[], 3600, open.clone(), Some((head(), MIDNIGHT)), Some((MIDNIGHT, &["old"]))),
        ("past the hour, no write", &open, false, &[], 3601, open.clone(), Some((head(), MIDNIGHT)), Some((MIDNIGHT, &["old"]))),
        ("past the hour", &open, true, &["new"], 3601, CallState::AgedOut(head(), 1), Some((head(), MIDNIGHT)), None),
    ];
    for (case, given, wrote, added, seconds, tag_after, call, hold) in cases {
        let mut state = State::default();
        if *given == open {
            state.call_id = 1;
            state.calls.insert((5, 9, 1), (head(), MIDNIGHT.into()));
            state.call_holds.insert(1, (MIDNIGHT.into(), held(&["old"])));
        }
        let mut tag = given.clone();
        state.call_written(&mut tag, held(added), wrote, UNIX_EPOCH + Duration::from_secs(seconds));
        assert_eq!(tag, tag_after, "{case}");
        assert_eq!(
            state.calls.into_iter().collect::<Vec<_>>(),
            call.map(|(start, last)| ((5, 9, 1), (start, last.to_string()))).into_iter().collect::<Vec<_>>(), "{case}",
        );
        assert_eq!(
            state.call_holds.into_iter().collect::<Vec<_>>(),
            hold.map(|(last, results)| (1, (last.to_string(), held(results)))).into_iter().collect::<Vec<_>>(), "{case}",
        );
    }
}
