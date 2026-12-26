// codechi:test zit
mod stand_ins;

use cjin_ting::{NotReady, TingError};
use stand_ins::{id, ran, Repo};
use std::collections::BTreeSet;

macro_rules! stale_reach_cases {
    ($($name:ident: ($stale:expr, $limit:expr, $again:expr, $error:expr, $level:expr, $zone:expr, $plan:expr, $reason:expr, $checks:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.sparse = vec!["b/test_b.py".into()];
            repo.stale = vec![$stale.into()];
            repo.fresh_reach_limit = $limit;
            repo.fresh_again = $again;
            repo.fresh_error = $error;
            repo.edit("a/src.py", "2");
            let (report, result) = repo.prove($level, $zone, $plan, false);
            let left_out: BTreeSet<String> = ["b/test_b.py".into()].into();
            assert_eq!(*repo.fresh_checks.lock().unwrap(), vec![left_out; $checks], "{}", report.text());
            let awaited = repo.awaited.lock().unwrap();
            assert_eq!(awaited.len(), 1);
            assert_eq!(*repo.fresh_until.lock().unwrap(), vec![awaited[0]; $checks]);
            let reason: Option<String> = $reason;
            if let Some(reason) = reason {
                assert_eq!(stand_ins::failed(result), format!("4:Ting not ready, nothing run: {reason}\ntool fault: ting-not-ready; slower path: The same command once Ting is ready"), "{}", report.text());
                assert!(report.faults.iter().any(|fault| fault.reason == "ting-not-ready"), "{}", report.text());
                assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
                assert!(report.ran.is_empty(), "{}", report.text());
            } else {
                assert!(result.is_ok(), "{result:?}: {}", report.text());
                assert_eq!(report.exit, 0, "{}", report.text());
                if $plan {
                    assert!(report.ran.is_empty(), "{}", report.text());
                } else {
                    assert_eq!(ran(&report), [id("a/test_one.py")], "{}", report.text());
                }
            }
        })+
    };
}

stale_reach_cases! {
    stale_held_file_catches_up: ("a/test_one.py", Some(usize::MAX), false, None, "zut", Some("a"), false, None, 1),
    stale_held_file_stays_stale: ("a/test_one.py", None, false, None, "rit", None, false, Some("Ting's index is stale: a/test_one.py".into()), 1),
    stale_left_out_file_needs_no_catch_up: ("b/test_b.py", None, false, None, "zut", Some("a"), false, None, 0),
    catch_up_error_stops: ("a/test_one.py", None, false, Some(TingError::Other("catch-up failed".into())), "zut", Some("a"), false, Some("catch-up failed".into()), 1),
    catch_up_stale_error_stops: ("a/test_one.py", None, false, Some(TingError::NotReady(NotReady::Stale("still stale".into()))), "zut", Some("a"), false, Some("Ting's index is stale: still stale".into()), 1),
    catch_up_reindex_error_stops: ("a/test_one.py", None, false, Some(TingError::NotReady(NotReady::Stale("reindex recommended".into()))), "zut", Some("a"), false, Some("Ting's index is stale: reindex recommended".into()), 1),
    catch_up_deadline_message_without_bound_is_not_ready: ("a/test_one.py", None, false, Some(TingError::Other("stale: not asked: the call's deadline had passed".into())), "zut", Some("a"), false, Some("stale: not asked: the call's deadline had passed".into()), 1),
    catch_up_worktree_mismatch_is_not_ready: ("a/test_one.py", None, false, Some(TingError::NotReady(NotReady::Failed("ccting status answered from another worktree's index: /other".into()))), "zut", Some("a"), false, Some("Ting failed: ccting status answered from another worktree's index: /other".into()), 1),
    catch_up_unknown_status_is_not_ready: ("a/test_one.py", None, false, Some(TingError::NotReady(NotReady::Incomplete("ccting status gave a state Jin does not know: {}".into()))), "zut", Some("a"), false, Some("Ting's index is incomplete: ccting status gave a state Jin does not know: {}".into()), 1),
    catch_up_unknown_build_note_is_not_ready: ("a/test_one.py", None, false, Some(TingError::Other(r#"ccting answered an index build note Jin cannot read: {"indexBuild":"rebuilding"}"#.into())), "zut", Some("a"), false, Some(r#"ccting answered an index build note Jin cannot read: {"indexBuild":"rebuilding"}"#.into()), 1),
    catch_up_silent_without_bound_is_not_ready: ("a/test_one.py", None, false, Some(TingError::NotReady(NotReady::Silent(3))), "zut", Some("a"), false, Some(NotReady::Silent(3).to_string()), 1),
    separate_stale_reaches_each_check_fresh: ("a/test_one.py", Some(1), true, None, "rit", None, true, None, 2),
}
