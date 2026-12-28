// codechi:test zit
mod stand_ins;

use cjin_store::Receipts;
use cjin_ting::{NotReady, Note, TingError};
use stand_ins::{id, ran, Question::{Files, Fresh, Passage, Reach}, Repo};

fn awaited_once(repo: &Repo) {
    assert_eq!(*repo.awaited_left_out.lock().unwrap(), [std::collections::BTreeSet::new()]);
    let awaited = repo.awaited.lock().unwrap();
    assert_eq!(awaited.len(), 1, "{awaited:?}");
    assert_eq!(awaited[0], cjin_runner::ting_wait_end(None), "{awaited:?}");
}

#[test]
fn stale_ting_is_synced_then_answers_narrow() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.syncs = Some(NotReady::Stale("pending changes: 0 added, 1 modified".into()));
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert_eq!(ran(&report), [id("a/test_one.py")], "{}", report.text());
    awaited_once(&repo);
}

#[test]
fn left_out_stale_file_awaits_ting_once_and_answers() {
    let mut repo = Repo::new();
    repo.sparse = vec!["b/test_b.py".into()];
    repo.stale = vec!["b/test_b.py".into()];
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(ran(&report), [id("a/test_one.py")], "{}", report.text());
    let awaited = repo.awaited.lock().unwrap();
    assert_eq!(awaited.len(), 1, "{awaited:?}");
    assert_eq!(awaited[0], cjin_runner::ting_wait_end(None), "{awaited:?}");
    assert_eq!(*repo.awaited_left_out.lock().unwrap(), [std::collections::BTreeSet::from(["b/test_b.py".to_string()])]);
}

macro_rules! waited_stop {
    ($name:ident, $error:expr, $reason:expr) => {
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.ting_fails = Some((Fresh, TingError::NotReady($error)));
            repo.unusable = Some("the database was written by a newer Jin".into());
            let (report, result) = repo.prove("zut", Some("a"), false, false);
            assert!(report.ran.is_empty(), "{}", report.text());
            assert!(report.wide.is_none(), "{}", report.text());
            assert!(report.slower_paths.iter().all(|path| path.reason != cjin_report::SlowerReason::TingNotReady), "{}", report.text());
            assert_eq!(stand_ins::failed(result), format!("4:Ting not ready, nothing run: {}\ntool fault: ting-not-ready; slower path: The same command once Ting is ready", $reason));
            awaited_once(&repo);
        }
    };
}
waited_stop!(stale_throughout_stops, NotReady::Stale("pending changes: 0 added, 1 modified".into()), "Ting's index is stale: pending changes: 0 added, 1 modified");

macro_rules! later_ting_question_stops {
    ($($name:ident: ($question:expr, $placement:expr, $notes:expr, $level:expr, $reason:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            for plan in [false, true] {
                let mut repo = Repo::new();
                repo.edit("a/src.py", "2");
                repo.ting_fails = $question;
                repo.placement_error = $placement;
                repo.notes = $notes;
                if plan && repo.placement_error.is_some() {
                    continue;
                }
                let (report, result) = repo.prove($level, None, plan, false);
                assert_eq!(stand_ins::failed(result), format!("4:Ting not ready, nothing run: {}\ntool fault: ting-not-ready; slower path: The same command once Ting is ready", $reason), "plan={plan}");
                assert!(report.ran.is_empty(), "plan={plan}: {}", report.text());
                assert!(report.wide.is_none(), "plan={plan}: {}", report.text());
                assert!(repo.started_cases.lock().unwrap().is_empty(), "plan={plan}");
                assert!(report.slower_paths.iter().all(|path| path.reason != cjin_report::SlowerReason::TingNotReady));
            }
        })+
    };
}

later_ting_question_stops! {
    reach_other_stops: (Some((Reach("a/src.py"), TingError::Other("bad reach".into()))), None, vec![], "zut", "bad reach"),
    reach_silent_stops: (Some((Reach("a/src.py"), TingError::NotReady(NotReady::Silent(60)))), None, vec![], "zut", "Ting did not answer within 60 s"),
    reach_plain_text_stops: (Some((Reach("a/src.py"), TingError::NotReady(NotReady::PlainText("not JSON".into())))), None, vec![], "zut", "Ting answered plain text where JSON was asked: not JSON"),
    reach_nothing_indexed_stops: (Some((Reach("a/src.py"), TingError::NothingIndexedUnder("a".into()))), None, vec![], "zut", "Ting has nothing indexed under a"),
    reach_cut_short_note_stops: (None, None, vec![Note { kind: "cut-short".into(), detail: "every try saw a write".into() }], "zut", "Ting cut its answer short: every try saw a write"),
    files_other_stops: (Some((Files, TingError::Other("invalid file list".into()))), None, vec![], "zut", "invalid file list"),
    files_cut_short_stops: (Some((Files, TingError::NotReady(NotReady::CutShort("grep limit".into())))), None, vec![], "zut", "Ting cut its answer short: grep limit"),
    passage_failure_stops: (Some((Passage, TingError::Other("unknown route".into()))), None, vec![], "rit", "unknown route"),
    placement_too_old_stops: (None, Some(TingError::TooOld("0.9".into())), vec![], "zut", "Ting 0.9 is too old"),
}

macro_rules! full_run_goes_on_when_ting_is_not_ready {
    ($($name:ident: $failure:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.ting_fails = Some($failure);
            let (report, result) = repo.prove("zut", Some("a"), false, true);
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            assert!(!repo.started_cases.lock().unwrap().is_empty(), "{}", report.text());
            assert!(!report.ran.is_empty(), "{}", report.text());
            assert!(report.wide.is_none(), "{}", report.text());
            assert_eq!(report.text().matches("Ting not ready").count(), 1, "{}", report.text());
        })+
    };
}

full_run_goes_on_when_ting_is_not_ready! {
    full_first_wait_stale: (Fresh, TingError::NotReady(NotReady::Stale("pending changes".into()))),
    full_later_reach_failure: (Reach("a/src.py"), TingError::Other("bad reach".into())),
}

#[test]
fn full_run_without_ting_is_a_full_run() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Fresh, TingError::NotReady(NotReady::Missing)));
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert_eq!(ran(&report), [id("a/test_one.py"), id("a/test_three.py")], "{}", report.text());
    assert!(report.wide.is_none(), "{}", report.text());
    assert!(report.size.as_deref().is_some_and(|line| line.contains(" full run: asked.") && !line.contains("full set, Ting not installed")), "{}", report.text());
    assert_eq!(report.text().matches("Ting is not installed: put ccting on PATH or set CJIN_CCTING to its path").count(), 1, "{}", report.text());
    awaited_once(&repo);
}

macro_rules! ting_not_ready_rows {
    ($($name:ident: ($plan:expr, $question:expr, $error:expr, $reason:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.ting_fails = Some(($question, TingError::NotReady($error)));
            let (report, result) = repo.prove("zut", Some("a"), $plan, false);
            assert_eq!(stand_ins::failed(result), format!("4:Ting not ready, nothing run: {}\ntool fault: ting-not-ready; slower path: The same command once Ting is ready", $reason), "{}", report.text());
            assert!(report.faults.iter().any(|fault| fault.reason == "ting-not-ready"), "{}", report.text());
            assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
            assert!(report.ran.is_empty(), "{}", report.text());
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
        })+
    };
}

ting_not_ready_rows! {
    initial_worktree_mismatch_stops: (false, Fresh, NotReady::Failed("ccting status answered from another worktree's index: /other".into()), "Ting failed: ccting status answered from another worktree's index: /other"),
    unready_stops: (false, Fresh, NotReady::Silent(10), "Ting did not answer within 10 s"),
    unready_plan_stops: (true, Fresh, NotReady::Silent(10), "Ting did not answer within 10 s"),
    incomplete_reach_stops: (false, Reach("a/src.py"), NotReady::Incomplete("partial".into()), "Ting's index is incomplete: partial"),
    incomplete_reach_plan_stops: (true, Reach("a/src.py"), NotReady::Incomplete("partial".into()), "Ting's index is incomplete: partial"),
}

#[test]
fn incomplete_reach_without_notes_stops_before_launch() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.incomplete_reach = true;
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(stand_ins::failed(result), "4:Ting not ready, nothing run: Ting's index is incomplete: its answer was not complete\ntool fault: ting-not-ready; slower path: The same command once Ting is ready", "{}", report.text());
    assert!(report.ran.is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
}

#[test]
fn unchanged_zone_reach_stops_before_repo_proof_launches() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Reach("b/src.py"), TingError::NotReady(NotReady::Incomplete("partial".into()))));
    let (report, result) = repo.prove("rit", None, false, false);
    assert_eq!(stand_ins::failed(result), "4:Ting not ready, nothing run: Ting's index is incomplete: partial\ntool fault: ting-not-ready; slower path: The same command once Ting is ready", "{}", report.text());
    assert!(report.ran.is_empty(), "{}", report.text());
}

#[test]
fn ting_stop_after_failed_listing_keeps_the_failure_exit() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into()];
    repo.failing = vec!["py:a".into()];
    repo.edit("a/src.py", "2");
    cjin_procedure::remember_listing(&repo.store, &cjin_repo::FileStates(repo.states.clone()), "py:a", Some("a cannot be listed")).unwrap();
    repo.placement_error = Some(TingError::TooOld("0.1".into()));
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    let error = stand_ins::failed(result);
    assert!(error.starts_with("1:"), "{error}");
    assert!(error.contains("Ting not ready, nothing run"), "{error}");
    assert!(error.contains("Ting 0.1 is too old"), "{error}");
    assert!(!error.contains("tool fault:"), "{error}");
    assert!(report.ran.is_empty(), "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains("py:a") && line.contains("a cannot be listed")), "{}", report.text());
}

#[test]
fn no_ting_question_after_launch() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_after_launch = Some("Ting did not answer within 10 s".into());
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?}; {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(!report.ran.is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some(), "{}", report.text());
}

#[test]
fn ting_bound_after_launch_keeps_the_finished_run() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let wait = format!("the --within bound passed while Jin waited for Ting to be ready for {}; the wait was stopped; Ting last said no state.", repo.top().display());
    repo.errors.insert(id("a/test_three.py"), cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Bound, format!("ting:{wait}")).into());
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(ran(&report), [id("a/test_one.py")], "{text}");
    assert!(report.faults.is_empty(), "{text}");
    assert_eq!(report.exit, 5, "{text}");
    assert_eq!(report.stop_kind, std::collections::BTreeSet::from([cjin_report::StopKind::Bound]), "{text}");
    let left = "the bound passed; tests left: py:a/test_three.py::test_three (1).";
    assert_eq!(report.stop_line.as_deref(), Some(left), "{text}");
    assert_eq!(text.matches(&wait).count(), 1, "{text}");
    assert!(stand_ins::in_order(&text, &[&wait, left]), "{text}");
}

#[test]
fn full_because_runs_without_unready_ting_and_records_the_slower_path() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Fresh, TingError::NotReady(NotReady::Silent(10))));
    let clock = std::sync::atomic::AtomicU64::new(13);
    let (report, result) = repo.prove_on_clock(&clock);
    assert!(result.is_ok(), "{result:?} {}", report.text());
    assert_eq!(ran(&report), [id("a/test_one.py"), id("a/test_three.py")]);
    assert_eq!(report.findings.iter().filter(|line| line.contains("Ting not ready")).count(), 1, "{}", report.text());
    assert_eq!(report.slower_paths, [cjin_report::SlowerPath {
        reason: cjin_report::SlowerReason::TingNotReady,
        met: std::time::Duration::from_secs(13),
    }]);
}

#[test]
fn full_retry_keeps_finding_met_before_incomplete_reach() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Reach("b/src.py"), TingError::NotReady(NotReady::Incomplete("partial".into()))));
    let (report, result) = repo.prove("rit", None, false, true);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.findings.iter().filter(|line| line.as_str() ==
        "Ting cannot yet tell whether the change reaches a zone's public interface.").count(), 1, "{}", report.text());
}

#[test]
fn missing_ting_runs_the_touched_zone_wide() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.ting_fails = Some((Fresh, TingError::NotReady(NotReady::Missing)));
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?} {}", report.text());
    assert_eq!(ran(&report), [id("a/test_one.py"), id("a/test_three.py")]);
    assert_eq!(report.wide.as_deref(), Some("full set, Ting not installed"));
    assert!(report.size.as_deref().unwrap_or("").contains("full set, Ting not installed"));
    assert!(!report.size.as_deref().unwrap_or("").contains("Ting not used"));
    assert_eq!(report.text().lines().last(), Some("2 tests: 0 answered, 2 ran, 0 remaining. full set, Ting not installed. exit 0"));
    assert!(report.json().contains("\"wide\":\"full set, Ting not installed\""), "{}", report.json());
    awaited_once(&repo);
}
