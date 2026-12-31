// codechi:test zit
mod stand_ins;

use cjin_store::{History, Holder, Observations, SavedRun, Unusable};
use stand_ins::{id, ran, Repo};
use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;

#[test]
fn slow_reads_recover_without_widening() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.reads_window.recovers = Some(true);
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert_eq!(report.exit, 0);
    assert_eq!(ran(&report), [id("a/test_one.py")]);
    assert_eq!(*repo.reads_window.totals.lock().unwrap(), [Duration::from_secs(300)]);
    assert_eq!(repo.reads_window.prunes.load(Relaxed), 0);
}

#[test]
fn recovered_read_window_retains_first_listing_fault() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.roots.push("a/v2".into());
    repo.states.insert("a/v2/test_v.py".into(), "1".into());
    repo.base.insert("a/v2/test_v.py".into(), "1".into());
    repo.declared.push(("a/v2/test_v.py".into(), "zut".into()));
    repo.outcomes.insert(id("a/v2/test_v.py"), "pass".into());
    repo.reaches.get_mut("a/src.py").unwrap().push("a/v2/test_v.py".into());
    repo.reads_window.recovers = Some(true);
    repo.reads_window.after_listing = true;
    repo.faulting.push("py:a".into());
    repo.faulting_once = true;
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?}; {}", report.text());
    assert_eq!(*repo.reads_window.totals.lock().unwrap(), [Duration::from_secs(300)]);
    assert_eq!(repo.listed.lock().unwrap().iter().filter(|source| *source == "py:a").count(), 2);
    assert!(ran(&report).contains(&id("a/test_one.py")), "{}", report.text());
    assert_eq!(report.faults.iter().filter(|fault| fault.reason == "listing-timeout" && fault.slower_path == "a longer [limits] build").count(), 1, "{}", report.text());
}

fn old_results(repo: &Repo) -> (String, String) {
    let save = |key: &str| repo.store.save_run(&SavedRun {
        test: "py:prior", key, rows: &[], duration_ms: 1, platform: "test", outcome: "pass",
        output: key, caller: "prove", group: None,
    }).unwrap();
    let held = save("held");
    let stale = save("stale");
    for n in 0..7 { save(&format!("new-{n}")); }
    let call = repo.store.start_call(1, 1).unwrap();
    repo.store.close_call(call, Some(&Holder {
        folder: repo.top().canonicalize().unwrap(), commit: None, results: vec![held.clone()], receipts: vec![],
    })).unwrap();
    (held, stale)
}

#[test]
fn spent_window_stops_then_prunes_only_unheld_results() {
    let mut repo = Repo::new();
    let (held, stale) = old_results(&repo);
    repo.edit("a/src.py", "2");
    repo.reads_window.recovers = Some(false);
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.unwrap_err().starts_with("4:store not ready, nothing run: read budget passed"));
    assert!(report.ran.is_empty() && report.saved.is_empty());
    assert!(repo.runs_seen.lock().unwrap().is_empty());
    assert_eq!(*repo.reads_window.totals.lock().unwrap(), [Duration::from_secs(300)]);
    assert_eq!(repo.reads_window.prunes.load(Relaxed), 1);
    assert_eq!(repo.store.output_for(&stale).unwrap(), None);
    assert_eq!(repo.store.output_for(&held).unwrap().as_deref(), Some("held"));
}

macro_rules! budget_after_launch {
    ($name:ident, $outcome:literal) => {
        #[test]
        fn $name() {
            let mut repo = Repo::new();
            let (held, stale) = old_results(&repo);
            repo.edit("a/src.py", "2");
            repo.outcomes.insert(id("a/test_one.py"), $outcome.into());
            repo.reads_window.after_save = true;
            let (report, result) = repo.prove("zut", Some("a"), false, false);
            assert!(!report.ran.is_empty(), "{}", report.text());
            if $outcome == "fail" {
                assert_eq!(report.exit, 1);
            } else {
                assert!(result.unwrap_err().starts_with("4:store not ready, results not kept: read budget passed"));
            }
            assert_eq!(repo.reads_window.prunes.load(Relaxed), 1);
            assert_eq!(repo.store.output_for(&stale).unwrap(), None);
            assert_eq!(repo.store.output_for(&held).unwrap().as_deref(), Some("held"));
        }
    };
}
budget_after_launch!(budget_after_launch_pass_prunes, "pass");
budget_after_launch!(budget_after_launch_failure_prunes, "fail");

#[test]
fn failed_test_with_a_failed_save_exits_1_and_names_the_store() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.outcomes.insert(id("a/test_one.py"), "fail".into());
    repo.unusable_at = Some(("save_runs", "store read deadline passed".into()));
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?}; {}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert_eq!(report.findings.iter().filter(|line| line.as_str() == "store not ready, results not kept: store read deadline passed").count(), 1, "{:?}", report.findings);
    assert!(report.faults.iter().any(|fault| fault.reason == "store-not-ready" && fault.slower_path == "The same command once the store is ready; if it stays slow, ccjin prune first"), "{}", report.text());
}

#[test]
fn settling_stops_without_a_read_window_or_prune() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let reason = "the store is settling older results; the next writing call continues it, or ccjin prune settles it now";
    repo.unusable = Some(reason.into());
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(result.unwrap_err().lines().next().unwrap(), format!("4:store not ready, nothing run: {reason}"));
    assert!(report.ran.is_empty() && report.saved.is_empty());
    assert!(repo.runs_seen.lock().unwrap().is_empty());
    assert!(repo.reads_window.totals.lock().unwrap().is_empty());
    assert_eq!(repo.reads_window.prunes.load(Relaxed), 0);
}

#[test]
fn real_fault_neither_retries_nor_prunes() {
    let mut repo = Repo::new();
    let (_, stale) = old_results(&repo);
    repo.edit("a/src.py", "2");
    repo.unusable = Some("cannot open".into());
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(result.unwrap_err().starts_with("4:store not ready, nothing run: cannot open"));
    assert!(report.ran.is_empty() && report.saved.is_empty());
    assert!(repo.reads_window.totals.lock().unwrap().is_empty());
    assert_eq!(repo.reads_window.prunes.load(Relaxed), 0);
    repo.with_world(|world| {
        let prune = cjin_procedure::prune_request(&cjin_procedure::PruneContext {
            top: world.top, config: world.config, repo: world.repo, runners: world.runners,
        }).unwrap();
        let error = world.store.prune_after_stop(&prune).unwrap_err();
        assert_eq!(Unusable::of(&error).unwrap().reason, "cannot open");
    });
    assert_eq!(repo.store.output_for(&stale).unwrap().as_deref(), Some("stale"));
}
