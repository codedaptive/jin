// codechi:test zit
mod stand_ins;
use cjin_rows::{Row, WT};
use cjin_runner::{RunFault, StopKind};
use cjin_store::{Inventories, Receipts};
use stand_ins::{failed, id, ran, Repo};

fn check(repo: &Repo, old: &str, replacement: Option<&str>) -> cjin_report::Report {
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{old}: {e:?} {text}"));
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
fn deleted_undeclared_test_is_not_a_repository_listing_target() {
    let mut repo = Repo::new();
    let file = "top/test_x.py";
    repo.undeclared.push(file.into());
    repo.edit(file, "1");
    repo.base = repo.states.clone();
    repo.states.remove(file);
    repo.failing.push("py:top/test_x.py".into());
    let (report, proved) = repo.prove("rit", None, false, false);
    proved.unwrap();
    let listed = repo.listed.lock().unwrap();
    assert!(!listed.iter().any(|target| target == "py:top/test_x.py"), "{listed:?}: {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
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

#[test]
fn r8_stored_listing_file_of_error_is_a_fault() {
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
            repo.store.save_inventory_needing(source, &inventory.key, &inventory.rows,
                &inventory.tests, &inventory.ignored, None, &inventory.test_files).unwrap();
        }
    }
    let internal = "file_of fault for r8\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    let deadline = cjin_runner::stopped_text("cargo metadata", std::time::Duration::from_secs(360), false, "listing-timeout");
    let bound = cjin_runner::stopped_text("cargo metadata", std::time::Duration::from_secs(360), true, "listing-timeout");
    let test_bound = cjin_runner::stopped_at_bound("py:a/test_one.py::test_one", std::time::Duration::from_secs(1));
    for (given, expected) in [
        (RunFault::Failed("file_of fault for r8".into()), RunFault::Failed(format!("4:{internal}"))),
        (RunFault::Failed(deadline.clone()), RunFault::Failed(deadline)),
        (RunFault::Stopped(StopKind::Bound, bound.clone()), RunFault::Stopped(StopKind::Bound, bound)),
        (RunFault::Stopped(StopKind::Bound, test_bound.clone()), RunFault::Stopped(StopKind::Bound, test_bound)),
    ] {
        repo.file_of_error = Some(given.clone());
        let (report, proved) = repo.prove("zut", Some("a"), false, false);
        assert_eq!(proved, Err(expected), "{given:?}: {}", report.text());
    }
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
fn unlisted_unplaced_pick_with_built_file_changed_is_not_dropped() {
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
    assert!(!report.findings.iter().any(|line| line.contains(lost) && line.contains("dropped")), "{}", report.text());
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
    proved.unwrap_or_else(|e| panic!("{e:?} {text}"));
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

#[test]
fn picks_whose_file_only_another_folder_holds_are_dropped_and_never_listed() {
    for outcome in ["pass", "fail"] {
        only_another_folder_holds(outcome);
    }
}

fn only_another_folder_holds(outcome: &str) {
    let own = stand_ins::id("top/test_mine.py");
    let gone = [("py:top/test_gone.py::test_gone", "top/test_gone.py"), ("rs:top/test/gone::works", "top/tests/gone.rs")];
    let folder = || {
        let mut repo = Repo::new();
        repo.cargo_roots.push("top".into());
        repo.states.insert("top/data.json".into(), "1".into());
        repo.states.insert("top/test_mine.py".into(), "1".into());
        repo.outcomes.insert(own.clone(), "pass".into());
        repo.reads.insert(own.clone(), vec!["top/data.json".into()]);
        repo.declared.push(("top/test_mine.py".into(), "rit".into()));
        repo
    };
    let mut other = folder();
    for (test, file) in gone {
        other.states.insert(file.into(), "1".into());
        other.outcomes.insert(test.into(), outcome.into());
        other.reads.insert(test.into(), vec!["top/data.json".into()]);
        other.declared.push((file.into(), "rit".into()));
    }
    other.base = other.states.clone();
    other.edit("top/data.json", "2");
    let (first, proved) = other.prove("rit", None, false, true);
    proved.unwrap();
    assert!(gone.iter().all(|(test, _)| ran(&first).iter().any(|id| id == test)), "{}", first.text());
    let mut here = folder();
    here.base = here.states.clone();
    here.failing.push("py:top/test_gone.py".into());
    here.store = std::mem::take(&mut other.store);
    here.edit("top/data.json", "3");
    let (report, proved) = here.prove("rit", None, false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{outcome}: {e:?} {text}"));
    let listed = here.listed.lock().unwrap().clone();
    assert!(!listed.iter().any(|root| gone.iter().any(|(_, file)| root.ends_with(file))), "{outcome}: {listed:?} {text}");
    assert_eq!(report.exit, 0, "{outcome}: {text}");
    assert!(report.pending.is_empty() && report.refusal.is_none(), "{outcome}: {text}");
    assert_eq!(ran(&report), vec![own.clone()], "{outcome}: {text}");
    for (test, file) in gone {
        let named: Vec<&String> = report.findings.iter().filter(|line| line.starts_with(test)).collect();
        assert_eq!(named.len(), 1, "{outcome} {test}: {text}");
        assert!(named[0].contains(file) && named[0].contains("dropped") && named[0].ends_with("nothing runs in its place."), "{outcome} {test}: {text}");
    }
    let receipt = here.store.latest_receipt(cjin_nodes::ROOT, "rit").unwrap().unwrap();
    assert!(!receipt.tests.iter().any(|t| gone.iter().any(|(test, _)| t.test == *test)), "{text}");
}

#[test]
fn deleted_source_still_names_the_stranded_test() {
    let test = "rs:a/test/one::test_one";
    let mut repo = Repo::new();
    repo.states.insert("a/tests/one.rs".into(), "1".into());
    repo.states.insert("a/src/value.rs".into(), "1".into());
    repo.base = repo.states.clone();
    repo.declared.push(("a/tests/one.rs".into(), "zut".into()));
    repo.outcomes.insert(test.into(), "pass".into());
    repo.compiled.insert(test.into(), vec!["a/tests/one.rs".into(), "a/src/value.rs".into()]);
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    let rows = [Row::new(WT, "a/tests/one.rs", "1"), Row::new(WT, "a/src/value.rs", "1")];
    repo.store.save_inventory_needing("rs:a", "listing", &rows, &[test.into()], &[], None,
        &[(test.into(), "a/tests/one.rs".into())]).unwrap();
    repo.states.remove("a/src/value.rs");
    repo.broken.push("1:rs:a".into());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    let error = failed(proved);
    assert!(error.starts_with(&format!("1:{test} tests a/src/value.rs, which no longer exists.")), "{error} {}", report.text());
}

#[test]
fn a_deleted_test_file_with_a_stored_failure_is_dropped() {
    for (zone, node, level, folder, count) in [(Some("a"), "zone:a", "zut", "a", 0), (None, cjin_nodes::ROOT, "rit", "top", 0)] {
        let file = format!("{folder}/test_x.py");
        let test = format!("py:{file}::test_x");
        let data = format!("{folder}/data.json");
        let mut repo = Repo::new();
        repo.states.insert(file.clone(), "1".into());
        repo.states.insert(data.clone(), "1".into());
        repo.base = repo.states.clone();
        repo.declared.push((file.clone(), level.into()));
        repo.outcomes.insert(test.clone(), "fail".into());
        repo.reads.insert(test.clone(), vec![data.clone()]);
        let (first, proved) = repo.prove(level, zone, false, true);
        proved.unwrap();
        assert!(ran(&first).contains(&test), "{node}: {}", first.text());
        repo.states.remove(&file);
        repo.outcomes.remove(&test);
        repo.failing.push(format!("py:{file}"));
        repo.edit(&data, "2");
        let (report, proved) = repo.prove(level, zone, false, false);
        let text = report.text();
        proved.unwrap_or_else(|e| panic!("{node}: {e:?} {text}"));
        let listed = repo.listed.lock().unwrap().clone();
        assert!(!listed.contains(&format!("py:{file}")), "{node}: {listed:?} {text}");
        assert_eq!(report.exit, 0, "{node}: {text}");
        assert!(report.pending.is_empty() && report.refusal.is_none(), "{node}: {text}");
        assert!(!report.answered.iter().any(|(case, _)| case.id == test) && !ran(&report).contains(&test), "{node}: {text}");
        let named: Vec<&String> = report.findings.iter().filter(|line| line.starts_with(&test)).collect();
        assert_eq!(named.len(), count, "{node}: {text}");
        assert!(named.iter().all(|line| line.contains(&format!("its file {file} is not in this tree"))
            && line.ends_with("nothing runs in its place.")), "{node}: {text}");
        let receipt = repo.store.latest_receipt(node, level).unwrap();
        assert!(!receipt.is_some_and(|r| r.tests.iter().any(|t| t.test == test)), "{node}: {text}");
    }
}

#[test]
fn a_removed_test_file_read_only_by_its_own_test_is_not_picked() {
    let file = "a/test_other.py";
    let test = "py:a/test_other.py::test_other";
    let mut repo = Repo::new();
    repo.states.insert(file.into(), "1".into());
    repo.states.insert("a/src.py".into(), "1".into());
    repo.base = repo.states.clone();
    repo.outcomes.insert(test.into(), "pass".into());
    repo.reads.insert(test.into(), vec![file.into()]);
    for level in ["zut", "rit"] {
        let (first, proved) = repo.prove(level, None, false, true);
        proved.unwrap();
        assert!(ran(&first).iter().any(|id| id == test) || first.answered.iter().any(|(case, _)| case.id == test), "{level}: {}", first.text());
    }
    repo.listed.lock().unwrap().clear();
    repo.states.remove(file);
    repo.outcomes.remove(test);
    repo.failing.push(format!("py:{file}"));
    repo.edit("a/src.py", "2");
    for level in ["zut", "rit"] {
        let (report, proved) = repo.prove(level, None, false, false);
        let text = report.text();
        proved.unwrap_or_else(|e| panic!("{level}: {e:?} {text}"));
        assert_eq!(report.exit, 0, "{level}: {text}");
        assert!(report.pending.is_empty() && report.refusal.is_none(), "{level}: {text}");
        assert!(!ran(&report).iter().any(|id| id == test), "{level}: {text}");
        assert!(!report.answered.iter().any(|(case, _)| case.id == test), "{level}: {text}");
        assert!(!report.findings.iter().any(|line| line.starts_with(test) && line.contains("dropped")), "{level}: {text}");
    }
    assert!(!repo.listed.lock().unwrap().contains(&format!("py:{file}")));
}

#[test]
fn an_undeclared_absent_file_in_a_zone_is_named_once_at_each_level() {
    let gone = "py:a/test_gone.py::test_gone";
    let mut other = Repo::new();
    other.states.insert("a/test_gone.py".into(), "1".into());
    other.states.insert("a/data.json".into(), "1".into());
    other.base = other.states.clone();
    other.outcomes.insert(gone.into(), "pass".into());
    other.reads.insert(gone.into(), vec!["a/data.json".into()]);
    for level in ["zut", "rit"] {
        other.prove(level, None, false, true).1.unwrap();
    }
    let mut here = Repo::new();
    here.states.insert("a/data.json".into(), "1".into());
    here.base = here.states.clone();
    here.failing.push("py:a/test_gone.py".into());
    here.store = std::mem::take(&mut other.store);
    here.edit("a/data.json", "2");
    for level in ["zut", "rit"] {
        let (report, proved) = here.prove(level, None, false, false);
        let text = report.text();
        proved.unwrap_or_else(|e| panic!("{level}: {e:?} {text}"));
        assert_eq!(report.exit, 0, "{level}: {text}");
        let lines = report.findings.iter().filter(|line| line.starts_with(gone)).count();
        assert_eq!(lines, 1, "{level}: {text}");
    }
    assert!(!here.listed.lock().unwrap().contains(&"py:a/test_gone.py".to_string()));
}

#[cfg(unix)]
#[test]
fn an_unreadable_picked_test_file_is_not_dropped() {
    let file = "a/test_three.py";
    let test = "py:a/test_three.py::test_three";
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.states.insert("a/data.json".into(), "1".into());
    repo.base = repo.states.clone();
    repo.reads.insert(test.into(), vec!["a/data.json".into()]);
    repo.materialise();
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(ran(&first).iter().any(|id| id == test), "{}", first.text());
    std::fs::remove_file(repo.top().join(file)).unwrap();
    assert!(std::process::Command::new("mkfifo").arg(repo.top().join(file)).status().unwrap().success());
    repo.outcomes.remove(test);
    repo.uncollected.push(("py:a".into(), file.into(), true));
    repo.edit("a/data.json", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert!(!report.findings.iter().any(|line| line.starts_with(test) && line.contains("dropped")), "{text}");
    assert!(report.findings.iter().any(|line| line.starts_with("a/test_three.py is unreadable,")), "{text}");
}

#[test]
fn an_ignored_test_file_on_disk_is_not_dropped() {
    let test = "py:a/test_ign.py::test_ign";
    let mut repo = Repo::new();
    repo.states.insert("a/test_ign.py".into(), "1".into());
    repo.states.insert("a/data.json".into(), "1".into());
    repo.base = repo.states.clone();
    repo.outcomes.insert(test.into(), "pass".into());
    repo.reads.insert(test.into(), vec!["a/data.json".into()]);
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.ignored_files.push("a/test_ign.py".into());
    repo.base.remove("a/test_ign.py");
    repo.edit("a/data.json", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{e:?} {text}"));
    assert!(!report.findings.iter().any(|line| line.starts_with(test) && line.contains("dropped")), "{text}");
    assert_eq!(ran(&report), vec![test.to_string()], "{text}");
}

#[test]
fn an_unchecked_test_file_past_the_deadline_is_neither_dropped_nor_answered() {
    let (checked, late) = ("py:a/test_x.py::test_x", "py:a/test_y.py::test_y");
    let mut repo = Repo::new();
    repo.states.insert("a/data.json".into(), "1".into());
    for (test, file) in [(checked, "a/test_x.py"), (late, "a/test_y.py")] {
        repo.states.insert(file.into(), "1".into());
        repo.outcomes.insert(test.into(), "fail".into());
        repo.reads.insert(test.into(), vec!["a/data.json".into()]);
    }
    repo.base = repo.states.clone();
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    for (test, file) in [(checked, "a/test_x.py"), (late, "a/test_y.py")] {
        repo.states.remove(file);
        repo.outcomes.remove(test);
    }
    repo.edit("a/data.json", "2");
    let clock = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    repo.clock_jump = Some(("a/test_x.py".into(), clock.clone()));
    let (report, _) = repo.prove_picked_on_clock(&clock);
    let text = report.text();
    assert!(report.check_deadline.is_some(), "{text}");
    assert!(!report.findings.iter().any(|line| line.starts_with(late) && line.contains("dropped")), "{text}");
    assert!(!report.answered.iter().any(|(case, _)| case.id == late), "{text}");
    assert_eq!(report.findings.iter().filter(|line| line.starts_with(checked) && line.contains("its file a/test_x.py is not in this tree")).count(), 1, "{text}");
}

#[test]
fn a_target_folder_holding_only_ignored_leftovers_is_dropped() {
    let test = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testCart";
    let target = "a/Tests/ShopTests/";
    let folder = || {
        let mut repo = Repo::new();
        repo.swift_roots = vec!["a".into()];
        repo.states.insert("a/data.json".into(), "1".into());
        repo.inline.insert(test.into(), target.into());
        repo
    };
    let mut other = folder();
    other.states.insert("a/Tests/ShopTests/CartTests.swift".into(), "1".into());
    other.declared.push(("a/Tests/ShopTests/CartTests.swift".into(), "zut".into()));
    other.base = other.states.clone();
    other.outcomes.insert(test.into(), "pass".into());
    other.reads.insert(test.into(), vec!["a/data.json".into()]);
    let (first, proved) = other.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert!(ran(&first).contains(&test.to_string()), "{}", first.text());
    let mut here = folder();
    here.base = here.states.clone();
    here.states.insert("a/Tests/ShopTests/stray.o".into(), "1".into());
    here.ignored_files.push("a/Tests/ShopTests/stray.o".into());
    here.store = std::mem::take(&mut other.store);
    here.edit("a/data.json", "2");
    let (report, proved) = here.prove("zut", Some("a"), false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{e:?} {text}"));
    let named: Vec<&String> = report.findings.iter().filter(|line| line.starts_with(test)).collect();
    assert_eq!(named.len(), 1, "{text}");
    assert!(named[0].contains(&format!("its file {target} is not in this tree")) && named[0].ends_with("nothing runs in its place."), "{text}");
    assert!(!ran(&report).contains(&test.to_string()), "{text}");
}

#[test]
fn a_file_of_error_at_the_absent_check_is_the_call_error() {
    let test = stand_ins::id("a/test_one.py");
    let mut repo = Repo::new();
    repo.outcomes.insert(test.clone(), "fail".into());
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.edit("a/other.txt", "1");
    repo.file_of_error = Some(RunFault::Failed("4:file_of failed here".into()));
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(failed(proved), "4:file_of failed here", "{}", report.text());
}

#[test]
fn picked_gone_reader_stops_without_hiding_an_unpicked_reader() {
    use cjin_store::{Observations, SavedRun};
    let mut repo = Repo::new();
    repo.failing.push("py:a".into());
    repo.base.insert("a/gone.py".into(), "1".into());
    let (tests, test_files) = stand_ins::py_listing(&["a/test_one.py", "a/test_old.py"]);
    let files = [Row::new(WT, "a/gone.py", "1"), Row::new(WT, "a/test_old.py", "1")];
    repo.store.save_inventory_needing("py:a", "old", &files, &tests, &[], None, &test_files).unwrap();
    let picked = [files[0].clone(), Row::new(WT, "a/test_one.py", "1")];
    for (test, rows) in [(&tests[0], &picked[..]), (&tests[1], &files[1..])] {
        repo.store.save_run(&SavedRun {
            test, key: "old", rows, duration_ms: Some(1), platform: "test", outcome: "pass", reason: None,
            output: "", caller: "prove", group: None,
        }, &[]).unwrap();
    }
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    let error = failed(proved);
    assert!(error.starts_with("1:py:a/test_one.py::test_one tests a/gone.py"), "{error}");
    assert!(!error.contains(&tests[1]), "{error}");
    assert_eq!(report.findings.iter().filter(|line| line.contains(&tests[1])).count(), 1, "{}", report.text());
}

#[test]
fn a_pending_listing_naming_a_gone_test_stops_only_a_call_that_picks_it() {
    use cjin_rows::{Row, WT};
    use cjin_store::{Inventories, Observations, SavedRun};
    let mut failures = Vec::new();
    for (name, file, inventory, full, stops) in [
        ("not picked", "a/test_old.py", "a/test_old.py", false, false),
        ("recorded read changed", "a/test_one.py", "a/gone.py", false, true),
        ("uncertain reach", "a/test_one.py", "a/gone.py", false, true),
        ("wide undeclared", "a/test_loose.py", "a/gone.py", true, true),
    ] {
        let row = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.failing = vec!["py:a".into()];
            let test = id(file);
            let inventory_rows = [Row::new(WT, inventory, "1")];
            let mut rows = inventory_rows.to_vec();
            if name == "recorded read changed" {
                repo.base.insert(inventory.into(), "1".into());
                rows.push(Row::new(WT, file, "1"));
            } else {
                repo.edit("a/src.py", "2");
            }
            if name == "uncertain reach" {
                repo.reaches.insert("a/src.py".into(), vec![file.into()]);
                repo.uncertain.push(file.into());
            }
            if name == "wide undeclared" {
                repo.base.insert(file.into(), "1".into());
                repo.edit(file, "1");
                repo.undeclared.push(file.into());
            }
            repo.store.save_inventory_needing("py:a", "old", &inventory_rows,
                std::slice::from_ref(&test), &[], None, &[(test.clone(), file.into())]).unwrap();
            repo.store.save_run(&SavedRun {
                test: &test, key: "old", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "pass", reason: None,
                output: "", caller: "prove", group: None,
            }, &[]).unwrap();
            let (report, proved) = repo.prove("zut", Some("a"), false, full);
            assert_eq!(report.refusal, None, "{name}: {}", report.text());
            if stops {
                let expected = format!("1:{test} tests {inventory}, which no longer exists. Delete the test or point it at the new file.\na cannot be listed");
                assert!(matches!(&proved, Err(RunFault::Failed(text)) if text == &expected), "{name}: {proved:?}: {}", report.text());
            } else {
                assert!(proved.is_ok(), "{name}: {proved:?}: {}", report.text());
                assert_eq!(report.findings.iter().filter(|f| f.as_str() == "py:a: py:a/test_old.py::test_old tests a/test_old.py, which no longer exists. Delete the test or point it at the new file.\na cannot be listed").count(), 1, "{name}: {}", report.text());
                assert_eq!(report.exit, 1, "{name}: {}", report.text());
            }
        });
        if row.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
