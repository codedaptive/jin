// codechi:test zit
mod stand_ins;

use cjin_runner::{RunFault, StopKind};
use cjin_store::{Inventories, Receipts};
use cjin_ting::TingError;
use stand_ins::Repo;
use std::collections::BTreeSet;

#[test]
fn later_bound_excludes_the_already_listed_root() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    let (tests, test_files) = stand_ins::py_listing(&["a/test_one.py"]);
    repo.store.save_inventory_needing("py:a", "cached", &[cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "2")],
        &tests, &[], None, &test_files).unwrap();
    repo.placement_error = Some(stand_ins::ting_cut());
    let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, false);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(repo.awaited.lock().unwrap().len(), 1);
    assert!(repo.listed.lock().unwrap().is_empty());
    assert_eq!(proved.listings_saved, 0);
    assert_eq!(proved.launched, 0);
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
    let wait = format!("the --within bound passed while Jin waited for Ting to be ready for {}; the wait was stopped; Ting last said index.state indexing.", repo.top().display());
    assert!(report.shown_refusal().is_none(), "{}", report.text());
    assert!(report.shown_findings().collect::<Vec<_>>().windows(2).any(|lines| lines[0] == &wait && *lines[1] == "the bound passed before the first test could be launched; tests left: py:a/test_one.py::test_one (1)."), "{}", report.text());
    assert!(stand_ins::in_order(&report.text(), &[&wait, "finding: the bound passed", "0 test runs started, and neither", "tool fault: no-progress"]), "{}", report.text());
    assert_eq!(report.text().matches(&wait).count(), 1, "{}", report.text());
    assert!(report.shown_findings().any(|line| line == "0 test runs started, and neither a finished test nor the whole listing of a root was saved."), "{}", report.text());
    assert!(report.ran.is_empty(), "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
}

#[test]
fn bound_after_fatal_listing_excludes_the_listing_saved_in_this_call() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.broken.push("py:b".into());
    repo.bounded_listings.push("py:top".into());
    let (report, proved, result) = repo.prove_carried("rit", None, false, true);
    assert_eq!(*repo.listed.lock().unwrap(), ["py:a", "py:b", "py:top"], "{}", report.text());
    assert_eq!(repo.store.inventories_of("py:a").unwrap().len(), 1);
    assert!(repo.store.inventories_of("py:b").unwrap().is_empty());
    assert!(repo.store.inventories_of("py:top").unwrap().is_empty());
    assert_eq!(proved.listings_saved, 1);
    assert_eq!(proved.launched, 0);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert_eq!(report.stop_line.as_deref(), Some("b does not compile"), "{}", report.text());
    let line = report.shown_findings().find(|line| line.starts_with("the bound passed"))
        .unwrap_or_else(|| panic!("{}", report.text()));
    let roots = line.split_once("roots not listed: ").unwrap_or_else(|| panic!("{line}")).1;
    assert_eq!(roots.split([';', '.']).next(), Some("py:top"), "{line}");
    assert_eq!(line.matches("py:top").count(), 1, "{line}");
    let text = report.text();
    assert_eq!(text.matches("roots not listed").count(), 1, "{text}");
    assert_eq!(text.matches("b does not compile").count(), 1, "{text}");
    assert!(text.find(line).unwrap() < text.rfind("b does not compile").unwrap(), "{text}");
    assert_eq!(text.lines().last(), Some("b does not compile"), "{text}");
}

#[test]
fn bound_on_second_listing_excludes_the_listing_saved_in_this_call() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.bounded_listings.push("py:b".into());
    let (report, proved, result) = repo.prove_carried("zut", None, false, true);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(*repo.listed.lock().unwrap(), ["py:a", "py:b"], "{}", report.text());
    assert_eq!(repo.store.inventories_of("py:a").unwrap().len(), 1);
    assert!(repo.store.inventories_of("py:b").unwrap().is_empty());
    assert!(repo.store.inventories_of("py:top").unwrap().is_empty());
    assert_eq!(proved.listings_saved, 1);
    assert_eq!(proved.launched, 0);
    let text = report.text();
    let line = text.lines().find(|line| line.starts_with("the bound passed")).unwrap_or_else(|| panic!("{text}"));
    let roots = line.split_once("roots not listed: ").unwrap_or_else(|| panic!("{line}")).1;
    assert_eq!(roots.split([';', '.']).next(), Some("py:b, py:top"), "{line}");
    assert_eq!(text.matches("roots not listed").count(), 1, "{text}");
    let stop = report.stop_line.as_deref().unwrap_or("");
    for root in ["py:b", "py:top"] {
        assert_eq!(stop.matches(root).count(), 1, "{root}: {stop}");
    }
}

#[test]
fn placement_fault_after_bound_is_late() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "a/other".into()];
    repo.edit("a/src.py", "2");
    repo.store.save_inventory_needing("py:a/other", "cached", &[cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "2")], &[], &[], None, &[]).unwrap();
    repo.placement_errors.insert("pytest".into(), stand_ins::ting_cut());
    repo.placement_errors.insert("cargo".into(), TingError::Other("placement failed\ntool fault: git; slower path: retry".into()));
    let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, false);
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(proved.listings_saved, 1, "{text}");
    assert_eq!(report.exit, 5, "{text}");
    assert!(report.late_faults.iter().any(|late| late.fault.reason == "git"), "{text}");
    assert!(!report.faults_outrank(), "{text}");
    let fault = text.find("tool fault: git; slower path: retry");
    let last = text.lines().last().and_then(|line| text.rfind(line));
    assert!(fault.zip(last).is_some_and(|(fault, last)| fault < last), "{text}");
}

#[test]
fn told_stop_after_the_bound_names_the_unlisted_root_once_on_the_bound_line() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "a/other".into()];
    repo.edit("a/src.py", "2");
    repo.store.save_inventory_needing("py:a/other", "cached", &[cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "2")], &[], &[], None, &[]).unwrap();
    repo.placement_errors.insert("pytest".into(), stand_ins::ting_cut());
    repo.placement_errors.insert("cargo".into(), TingError::Stopped(cjin_ting::StopKind::Told, "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.".into()));
    let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, false);
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(*repo.listed.lock().unwrap(), ["py:a"], "{text}");
    assert_eq!(proved.launched, 0, "{text}");
    assert_eq!(report.stop_kind, BTreeSet::from([cjin_report::StopKind::Told, cjin_report::StopKind::Bound]), "{text}");
    let stop = report.stop_line.as_deref().unwrap_or("");
    assert!(stop.starts_with("the bound passed") && stop.contains("roots not listed: py:a/other"), "{stop}");
    assert_eq!(stop.matches("py:a/other").count(), 1, "{stop}");
    assert_eq!(text.matches("roots not listed").count(), 1, "{text}");
    let told = report.shown_findings().find(|line| line.starts_with("Jin was told to stop; ")).unwrap_or_else(|| panic!("{text}"));
    assert!(!told.contains("py:a/other"), "{told}");
}

macro_rules! start_read_cases {
    ($($name:ident: ($read:expr, $kind:expr, $reads:expr, $roots:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.roots = vec!["top".into(), "b/test_b.py".into(), "a".into()];
            repo.sparse = vec!["b/test_b.py".into()];
            repo.edit("a/src.py", "2");
            repo.git_fails.insert($read, match $kind {
                "bound" => RunFault::Stopped(StopKind::Bound, cjin_runner::stopped_text("git ls-files", std::time::Duration::ZERO, true, "")),
                "told" => RunFault::Stopped(StopKind::Ended, cjin_runner::told_to_stop("git ls-files")),
                _ => RunFault::Failed("boom".into()),
            });
            let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, false);
            let roots: Option<&str> = $roots;
            if $kind == "told" {
                assert!(result.is_ok(), "{result:?}: {}", report.text());
                assert_eq!(report.exit, 5, "{}", report.text());
                assert_eq!(report.stop_kind, BTreeSet::from([cjin_report::StopKind::Told]));
                assert_eq!(report.stop_line.as_deref(), Some(cjin_report::told_stop_line(proved.launched).as_str()), "{}", report.text());
                assert!(report.findings.iter().any(|line| line.contains("because Jin was told to stop")), "{}", report.text());
                assert!(!report.text().contains("tool fault:"), "{}", report.text());
            } else if let Some(roots) = roots {
                assert!(result.is_ok(), "{result:?}: {}", report.text());
                assert_eq!(report.exit, 4, "{}", report.text());
                assert!(report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
                assert!(report.shown_refusal().is_none(), "{}", report.text());
                let line = report.shown_findings().find(|line| line.starts_with("the bound passed")).unwrap_or_else(|| panic!("{}", report.text()));
                assert!(line.contains(cjin_runner::BOUND_STOP), "{line}");
                assert!(line.contains(roots), "{line}");
                assert!(!line.contains("test runs started") && !line.contains("tool fault:"), "{line}");
                assert!(report.shown_findings().any(|line| line == "0 test runs started, and neither a finished test nor the whole listing of a root was saved."), "{}", report.text());
            } else {
                let error = stand_ins::failed(result);
                assert!(error.starts_with("4:"), "{error}");
                assert!(error.contains("boom"), "{error}");
                assert!(error.contains("tool fault: git"), "{error}");
            }
            assert_eq!(*repo.git_reads.lock().unwrap(), $reads);
            assert!(repo.awaited.lock().unwrap().is_empty());
            assert!(repo.git_reads_at_wait.lock().unwrap().is_empty());
            assert_eq!(proved.launched, 0);
            assert!(report.ran.is_empty(), "{}", report.text());
        })+
    };
}

start_read_cases! {
    left_out_read_stopped_at_bound: ("left_out_files", "bound", ["left_out_files"], Some("roots not listed: py:a, rs:a.")),
    tracked_read_plain_failure_is_git_fault: ("files", "plain", ["left_out_files", "files"], None),
    tracked_read_stopped_at_bound: ("files", "bound", ["left_out_files", "files"], Some("roots not listed: py:a, rs:a.")),
    left_out_read_told_to_stop: ("left_out_files", "told", ["left_out_files"], None),
    tracked_read_told_to_stop: ("files", "told", ["left_out_files", "files"], None),
}
