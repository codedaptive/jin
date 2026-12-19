// codechi:test zit
mod stand_ins;
use cjin_store::{Inventories, Receipts};
use stand_ins::{ran, Repo};

fn check(repo: &Repo, old: &str, replacement: Option<&str>) -> cjin_report::Report {
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{old}: {e} {text}"));
    assert_eq!(report.exit, 0, "{old}: {text}");
    assert!(report.refusal.is_none() && !text.contains("--full"), "{old}: {text}");
    let finding = report.findings.iter().find(|line| line.starts_with(old) && line.contains("dropped"))
        .unwrap_or_else(|| panic!("{old}: {text}"));
    assert!(finding.contains(replacement.unwrap_or("nothing runs in its place")), "{finding}");
    assert_eq!(ran(&report), replacement.into_iter().collect::<Vec<_>>(), "{old}: {text}");
    report
}

#[test]
fn regenerated_parameter_or_sibling_only_test() {
    for (old, replacement) in [
        ("py:a/test_three.py::test_three[1]", Some("py:a/test_three.py::test_three[2]")),
        ("py:a/test_three.py::test_sibling", None),
    ] {
        let mut repo = Repo::new();
        repo.states.insert("a/data.json".into(), "1".into());
        repo.base = repo.states.clone();
        repo.outcomes.insert(old.into(), "pass".into());
        repo.reads.insert(old.into(), vec!["a/data.json".into()]);
        let (first, proved) = repo.prove("zut", Some("a"), false, true);
        proved.unwrap();
        assert!(ran(&first).iter().any(|test| test == old), "{}", first.text());
        repo.outcomes.remove(old);
        if let Some(new) = replacement {
            repo.outcomes.insert(new.into(), "pass".into());
        }
        repo.edit("a/data.json", "2");
        check(&repo, old, replacement);
    }
}

#[test]
fn a_test_gone_at_run_time_is_replaced_by_its_files_unrun_tests() {
    let mut repo = Repo::new();
    let gone = "py:a/test_three.py::test_three[1]";
    let second = "py:a/test_three.py::test_three[2]";
    repo.states.insert("a/data.json".into(), "1".into());
    repo.base = repo.states.clone();
    repo.outcomes.insert(gone.into(), "pass".into());
    repo.reads.insert(gone.into(), vec!["a/data.json".into()]);
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.outcomes.insert(second.into(), "pass".into());
    repo.errors.insert(gone.into(), cjin_runner::RunError::gone(gone));
    repo.edit("a/data.json", "2");
    let report = check(&repo, gone, Some(second));
    assert!(!report.pending.iter().any(|(case, _)| case.id == gone), "{}", report.text());
    let picked = format!("picked in its place: {second}");
    assert_eq!(report.findings.iter().filter(|line| line.contains(gone) && line.contains(&picked)).count(), 1, "{}", report.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(!receipt.tests.iter().any(|t| t.test == gone));
    assert!(receipt.tests.iter().any(|t| t.test == second), "{}", report.text());
}

#[test]
fn sibling_module_or_renamed_swift_test_in_unchanged_target() {
    let target = "a/Tests/ShopTests/";
    let file = "a/Tests/ShopTests/CartTests.swift";
    let stored = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testStored";
    let gone = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testGone";
    let fresh = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testFresh";
    for (old, new, location, with_stored) in [
        ("sw:a/Tests/ShopTests/::Sibling.CartTests/testOther", Some("sw:a/Tests/ShopTests/::ShopTests.CartTests/testCart"), file, false),
        ("sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal", Some("sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal2"), target, false),
        (gone, None, file, false),
        (gone, None, file, true),
        (gone, Some(fresh), file, true),
    ] {
        let mut repo = Repo::new();
        repo.swift_roots = vec!["a".into()];
        repo.states.insert(file.into(), "1".into());
        repo.states.insert("a/Sources/Cart.swift".into(), "1".into());
        repo.states.insert("a/data.json".into(), "1".into());
        repo.base = repo.states.clone();
        repo.declared.push((file.into(), "zut".into()));
        repo.outcomes.insert(old.into(), "pass".into());
        if with_stored {
            repo.outcomes.insert(stored.into(), "pass".into());
            repo.inline.insert(stored.into(), file.into());
        }
        repo.inline.insert(old.into(), target.into());
        repo.compiled.insert(old.into(), vec!["a/Sources/Cart.swift".into()]);
        repo.reads.insert(old.into(), vec!["a/data.json".into()]);
        let (first, proved) = repo.prove("zut", Some("a"), false, true);
        proved.unwrap();
        assert!(ran(&first).iter().any(|test| test == old), "{}", first.text());
        repo.outcomes.remove(old);
        if with_stored {
            assert!(ran(&first).iter().any(|test| test == stored), "{}", first.text());
        }
        if let Some(new) = new {
            repo.outcomes.insert(new.into(), "pass".into());
            repo.inline.insert(new.into(), location.into());
        }
        repo.edit("a/data.json", "2");
        check(&repo, old, new);
        let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
        assert!(!receipt.tests.iter().any(|t| t.test == old), "{old}, {new:?}, stored={with_stored}");
    }
}

#[test]
fn one_replacement_explains_both_dropped_ids() {
    let mut repo = Repo::new();
    let first = "py:a/test_three.py::test_first";
    let second = "py:a/test_three.py::test_second";
    let new = "py:a/test_three.py::test_new";
    for (old, input) in [(first, "a/one.json"), (second, "a/two.json")] {
        repo.states.insert(input.into(), "1".into());
        repo.outcomes.insert(old.into(), "pass".into());
        repo.reads.insert(old.into(), vec![input.into()]);
    }
    repo.base = repo.states.clone();
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.outcomes.remove(first);
    repo.outcomes.remove(second);
    repo.outcomes.insert(new.into(), "pass".into());
    repo.edit("a/one.json", "2");
    repo.edit("a/two.json", "2");
    let report = check(&repo, first, Some(new));
    assert!(report.findings.iter().any(|line| line.starts_with(second) && line.contains("dropped") && line.contains(new)));
    for reason in ["in place of py:a/test_three.py::test_first", "in place of py:a/test_three.py::test_second",
        "an earlier run read a/one.json", "an earlier run read a/two.json"] {
        assert!(report.ran[0].why.iter().any(|why| why.starts_with(reason)), "{reason}: {:?}", report.ran[0].why);
    }
}

#[test]
fn a_test_picked_for_its_stored_failure_and_gone_at_run_is_judged_by_it() {
    use cjin_store::{Observations, SavedRun};
    let mut repo = Repo::new();
    let gone = stand_ins::id("top/test_all.py");
    repo.store.save_run(&SavedRun {
        test: &gone, key: "failed", rows: &[], duration_ms: 1, platform: "test", outcome: "fail",
        output: "failure", caller: "prove", group: None,
    }).unwrap();
    repo.errors.insert(gone.clone(), cjin_runner::RunError::gone(&gone));
    let (report, proved) = repo.prove("rit", None, false, true);
    proved.unwrap();
    let text = report.text();
    assert!(report.findings.iter().any(|line| line.contains(&gone) && line.contains("collected no test")), "{text}");
    assert_eq!(report.exit, 1, "{text}");
    assert!(report.answered.iter().any(|(case, answer)| case.id == gone && answer.outcome == "fail"), "{text}");
    assert!(!report.findings.iter().any(|line| line.contains("dropped from the picks") || line.contains("picked in its place")), "{text}");
    assert!(repo.store.latest_receipt("repo", "rit").unwrap().is_none());
}

#[test]
fn a_gone_stored_failure_is_judged_by_its_stored_failure_not_its_newest_key() {
    use cjin_store::{Observations, SavedRun};
    let mut repo = Repo::new();
    let gone = stand_ins::id("top/test_all.py");
    for (key, outcome) in [("failed", "fail"), ("newer", "skipped")] {
        repo.store.save_run(&SavedRun {
            test: &gone, key, rows: &[], duration_ms: 1, platform: "test", outcome,
            output: "", caller: "prove", group: None,
        }).unwrap();
    }
    repo.errors.insert(gone.clone(), cjin_runner::RunError::gone(&gone));
    let (report, proved) = repo.prove("rit", None, false, true);
    proved.unwrap();
    let text = report.text();
    assert!(report.findings.iter().any(|line| line.contains(&gone) && line.contains("collected no test")), "{text}");
    assert_eq!(report.exit, 1, "{text}");
    assert!(report.answered.iter().any(|(case, answer)| case.id == gone && answer.outcome == "fail"), "{text}");
    assert!(!report.pending.iter().any(|(case, _)| case.id == gone), "{text}");
    assert!(repo.store.latest_receipt("repo", "rit").unwrap().is_none());
}

#[test]
fn unlisted_stored_failure_still_blocks_proof() {
    let mut repo = Repo::new();
    let old = "py:a/test_three.py::test_missing";
    repo.outcomes.insert(old.into(), "fail".into());
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert_eq!(first.exit, 1, "{}", first.text());
    repo.outcomes.remove(old);
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    let text = report.text();
    assert_eq!(report.exit, 1, "{text}");
    assert!(report.refusal.is_none() && !text.contains("--full"), "{text}");
    assert!(text.contains(old) && text.contains("fail"), "{text}");
    assert!(report.answered.iter().any(|(case, answer)| case.id == old && answer.outcome == "fail"), "{text}");
    assert!(!ran(&report).iter().any(|test| test == old), "{text}");
    assert!(!report.findings.iter().any(|line| line.contains(old) && line.contains("dropped")), "{text}");
}

fn unplaced_repo() -> Repo {
    let mut repo = Repo::new();
    for file in ["a/sub/unit.py", "a/gen/shared.py"] {
        repo.states.insert(file.into(), "1".into());
    }
    repo.base = repo.states.clone();
    repo.outcomes.insert("py:a/sub/::lost".into(), "pass".into());
    repo.holders.insert("py:a/sub/::lost".into(), "a/test_one.py".into());
    repo
}

macro_rules! unplaced_selection_rows {
    ($( $name:ident: ($changed:literal, $compiled:expr, $selected:literal) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let mut repo = unplaced_repo();
                let lost = "py:a/sub/::lost";
                if let Some(files) = $compiled {
                    repo.compiled.insert(lost.into(), files);
                }
                repo.edit($changed, "2");
                let (report, proved) = repo.prove("zut", Some("a"), false, false);
                proved.unwrap();
                assert_eq!(ran(&report).iter().any(|id| id == lost), $selected, "{}", report.text());
            }
        )+
    };
}

unplaced_selection_rows! {
    unplaced_selects_built_file_outside_folder: ("a/gen/shared.py", Some(vec!["a/gen/shared.py".into()]), true),
    unplaced_excludes_unbuilt_file_inside_folder: ("a/sub/unit.py", Some(vec!["a/gen/shared.py".into()]), false),
    unplaced_unknown_selects_file_inside_folder: ("a/sub/unit.py", None, true),
    unplaced_unknown_excludes_file_outside_folder: ("a/gen/shared.py", None, false),
}

#[test]
fn r67_stored_listing_finds_unplaced_test_built_from_other_target() {
    let mut repo = Repo::new();
    let lost = "py:a/pkg/sub/::lost";
    repo.roots = ["a/pkg", "a/gen", "b", "top"].map(String::from).to_vec();
    repo.listing_rows = true;
    for file in ["a/pkg/sub/unit.py", "a/gen/shared.py"] {
        repo.states.insert(file.into(), "1".into());
    }
    repo.base = repo.states.clone();
    repo.outcomes.insert(lost.into(), "pass".into());
    repo.holders.insert(lost.into(), "a/test_one.py".into());
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert!(ran(&first).iter().any(|id| id == lost), "{}", first.text());
    repo.compiled.insert(lost.into(), vec!["a/gen/shared.py".into()]);
    repo.edit("a/gen/shared.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    let answered = report.answered.iter().any(|(case, _)| case.id == lost);
    assert!(answered || ran(&report).iter().any(|id| id == lost), "{}", report.text());
}

fn stored_listing_file_of_fault_is_root_local(plan: bool) {
    let mut repo = Repo::new();
    let lost = "py:a/pkg/sub/::lost";
    repo.roots = ["a/pkg", "a/gen", "b", "top"].map(String::from).to_vec();
    repo.listing_rows = true;
    for file in ["a/pkg/sub/unit.py", "a/gen/shared.py"] {
        repo.states.insert(file.into(), "1".into());
    }
    repo.base = repo.states.clone();
    repo.outcomes.insert(lost.into(), "pass".into());
    repo.holders.insert(lost.into(), "a/test_one.py".into());
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert!(ran(&first).iter().any(|id| id == lost), "{}", first.text());
    repo.compiled.insert(lost.into(), vec!["a/gen/shared.py".into()]);
    repo.edit("a/gen/shared.py", "2");
    let previous = std::mem::take(&mut repo.store);
    for source in ["py:a/pkg", "py:a/gen"] {
        for inventory in previous.inventories_of(source).unwrap() {
            repo.store.save_inventory(source, &inventory.key, &inventory.rows, &inventory.tests, &inventory.ignored).unwrap();
        }
    }
    repo.edit("b/src.py", "2");
    repo.file_of_error_for = Some((lost.into(), cjin_runner::stopped_text(
        "cargo metadata", std::time::Duration::from_secs(360), false, "listing-timeout")));
    let (report, proved) = repo.prove("zut", None, plan, false);
    assert!(proved.is_ok(), "plan={plan}: {proved:?}; {}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "listing-timeout"), "{}", report.text());
    assert!(!report.receipts.iter().any(|line| line.starts_with("zone:a zut:")), "{}", report.text());
    if plan {
        assert!(report.planned.iter().any(|line| line.starts_with("zone:b zut:") && line.contains("b/test_b.py")), "{}", report.text());
    } else {
        assert!(ran(&report).contains(&"py:b/test_b.py::test_b".to_string()), "{}", report.text());
    }
}

macro_rules! stored_listing_fault_rows {
    ($($name:ident: $plan:literal),+ $(,)?) => {
        $(#[test] fn $name() { stored_listing_file_of_fault_is_root_local($plan); })+
    };
}

stored_listing_fault_rows! {
    stored_listing_fault_other_root_runs: false,
    stored_listing_fault_other_root_planned: true,
}

#[test]
fn r67_declared_built_file_outside_unplaced_folder_is_not_empty() {
    let mut repo = unplaced_repo();
    let file = "a/other/test_extra.py";
    repo.states.insert(file.into(), "1".into());
    repo.declared.push((file.into(), "zut".into()));
    repo.compiled.insert("py:a/sub/::lost".into(), vec![file.into()]);
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(!report.findings.iter().any(|line| line.starts_with("a/other/test_extra.py declares level")), "{}", report.text());
}

#[test]
fn unplaced_built_file_invalidates_carried_result() {
    let mut repo = unplaced_repo();
    let lost = "py:a/sub/::lost";
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert!(ran(&first).iter().any(|id| id == lost), "{}", first.text());
    repo.outcomes.remove(lost);
    repo.compiled.insert(lost.into(), vec!["a/gen/shared.py".into()]);
    repo.edit("a/gen/shared.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(!ran(&report).iter().any(|id| id == lost), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains(lost) && line.contains("dropped")), "{}", report.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(!receipt.tests.iter().any(|test| test.test == lost), "{}", report.text());
}

#[test]
fn gone_pick_in_changed_target_is_dropped() {
    let mut repo = unplaced_repo();
    let lost = "py:a/sub/::lost";
    repo.reads.insert(lost.into(), vec!["a/gen/shared.py".into()]);
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert!(ran(&first).iter().any(|id| id == lost), "{}", first.text());
    repo.outcomes.remove(lost);
    repo.compiled.insert(lost.into(), vec!["a/gen/shared.py".into()]);
    repo.edit("a/gen/shared.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(report.findings.iter().any(|line| line.contains(lost) && line.contains("dropped")), "{}", report.text());
}

#[test]
fn gone_pick_by_file_is_a_runner_error() {
    let mut repo = Repo::new();
    let gone = stand_ins::id("a/test_one.py");
    repo.errors.insert(gone.clone(), cjin_runner::RunError::gone(&gone));
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(report.ran.iter().any(|r| r.case.id == gone && r.outcome == "error"));
    assert!(!report.findings.iter().any(|line| line.contains(&gone) && line.contains("dropped")));
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
}

#[test]
fn gone_pick_reports_replacement_with_sparse_input() {
    use cjin_store::{Observations, SavedRun};
    let mut repo = Repo::new();
    let gone = stand_ins::id("a/test_three.py");
    let replacement = "py:a/test_three.py::test_new";
    let input = "a/hidden.json";
    repo.states.insert(input.into(), "1".into());
    repo.states.insert("a/data.json".into(), "1".into());
    repo.base = repo.states.clone();
    repo.reads.insert(gone.clone(), vec!["a/data.json".into()]);
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.store.save_run(&SavedRun {
        test: replacement, key: "skip", rows: &[cjin_rows::Row::new(cjin_rows::WT, input, "1")],
        duration_ms: 1, platform: "test", outcome: "skipped", output: "", caller: "prove", group: None,
    }).unwrap();
    repo.sparse.push(input.into());
    repo.outcomes.insert(replacement.into(), "pass".into());
    repo.errors.insert(gone.clone(), cjin_runner::RunError::gone(&gone));
    repo.edit("a/data.json", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(report.left_out.contains(&(replacement.into(), input.into())), "{}", report.text());
}

#[test]
fn ids_only_in_another_folders_results_are_dropped() {
    let file = "a/test_zone_tool_start_runner.py";
    let kept = "py:a/test_zone_tool_start_runner.py::test_cmd_warm_zone[default]";
    let elsewhere = ["caller-env-and-manifest", "caller-env", "manifest", "no-env", "empty-manifest", "two-zones", "missing-zone"]
        .map(|p| format!("py:a/test_zone_tool_start_runner.py::test_cmd_warm_zone[{p}]"));
    let folder = |ids: &[String]| {
        let mut repo = Repo::new();
        repo.states.insert(file.into(), "1".into());
        repo.states.insert("a/data.json".into(), "1".into());
        repo.base = repo.states.clone();
        repo.declared.push((file.into(), "zut".into()));
        for test in ids.iter().map(String::as_str).chain([kept]) {
            repo.outcomes.insert(test.into(), "pass".into());
            repo.reads.insert(test.into(), vec!["a/data.json".into()]);
        }
        repo
    };
    let mut other = folder(&elsewhere);
    other.edit("a/data.json", "2");
    other.prove("zut", Some("a"), false, true).1.unwrap();
    let mut here = folder(&[]);
    here.store = std::mem::take(&mut other.store);
    here.edit("a/data.json", "3");
    let (report, proved) = here.prove("zut", Some("a"), false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{e} {text}"));
    assert_eq!(report.exit, 0, "{text}");
    assert!(report.refusal.is_none() && !text.contains("--full"), "{text}");
    assert_eq!(ran(&report), vec![kept.to_string()], "{text}");
    for old in &elsewhere {
        assert!(report.findings.iter().any(|line| line.starts_with(old.as_str()) && line.contains("dropped")
            && line.ends_with("nothing runs in its place.")), "{old}: {text}");
    }
    let receipt = here.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(receipt.tests.iter().any(|t| t.test == kept), "{text}");
    assert!(!receipt.tests.iter().any(|t| elsewhere.contains(&t.test)), "{text}");
}
