// codechi:test zit
mod stand_ins;

use cjin_procedure::{Ask, BoundedRows, CHECK_BUDGET};
use cjin_report::{CheckDeadline, Report};
use cjin_rows::{group_row, Row, RowSource, CLAIM, LIST, PROGRAM, WT};
use cjin_store::{CallerEnv, Inventories, Observations, Receipt, Receipts, SavedRun};
use stand_ins::{id, ran, Repo};
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};
use std::time::Duration;

fn save_pass(repo: &Repo, test: &str, rows: &[Row]) {
    repo.store.save_run(&SavedRun {
        test, key: "stored", rows, duration_ms: 1, platform: "test", outcome: "pass",
        output: "", caller: "prove", group: None,
    }).unwrap();
}

fn two_stored_tests() -> Repo {
    let mut repo = Repo::new();
    repo.outcomes.clear();
    for file in ["a/test_one.py", "a/test_three.py"] {
        let test = id(file);
        repo.outcomes.insert(test.clone(), "pass".into());
        save_pass(&repo, &test, &[Row::new(WT, file, &repo.states[file])]);
    }
    repo.store.save_inventory_needing("py:a", "listing", &[Row::new(WT, "a/src.py", "1")],
        &[id("a/test_one.py"), id("a/test_three.py")], &[], Some(&Default::default())).unwrap();
    repo
}

#[test]
fn a_caller_reads_the_deadline_through_the_public_bound() {
    let repo = Repo::new();
    repo.with_world(|world| {
        let ticks = AtomicU64::new(0);
        let clock = || Duration::from_secs(ticks.fetch_add(61, Ordering::SeqCst));
        let bound = BoundedRows::new(world.rows, &clock, CHECK_BUDGET);
        bound.at("zone:a", "zut");
        assert_eq!(bound.deadline(), None);
        assert_eq!(RowSource::current(&bound, &Row::new(WT, "a/src.py", "1")), "1");
        assert_eq!(bound.deadline(), None);
        assert_eq!(RowSource::current(&bound, &Row::new(WT, "b/src.py", "1")), cjin_rows::UNCHECKED);
        assert_eq!(bound.deadline(), Some(CheckDeadline {
            rows_to_check: 2, rows_checked: 1, node: "zone:a".into(), level: "zut".into(), seconds_in: 61.0,
        }));
    });
}

#[test]
fn prove_within_shares_one_bound_with_the_runners() {
    let repo = two_stored_tests();
    repo.with_world(|world| {
        let ticks = AtomicU64::new(0);
        let clock = || Duration::from_secs(ticks.fetch_add(61, Ordering::SeqCst));
        let bound = BoundedRows::new(world.rows, &clock, CHECK_BUDGET);
        bound.list_rows("a");
        let ask = Ask {
            level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(),
            include_ignored: false, plan: false, full: true, because: "asked".into(), jobs: 1,
        };
        let mut report = Report::default();
        cjin_procedure::prove_within(world, &ask, &mut report, &bound).unwrap();
        assert_eq!(ran(&report), ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"], "{}", report.text());
        assert!(report.answered.is_empty(), "{}", report.text());
        assert!(report.check_deadline.is_some(), "{}", report.text());
        assert!(report.faults.is_empty(), "{}", report.text());
    });
}

fn two_reached_stored_tests() -> Repo {
    let mut repo = Repo::new();
    repo.outcomes.clear();
    repo.edit("a/src.py", "2");
    repo.reaches.insert("a/src.py".into(), vec!["a/test_one.py".into(), "a/test_three.py".into()]);
    for file in ["a/test_one.py", "a/test_three.py"] {
        let test = id(file);
        repo.outcomes.insert(test.clone(), "pass".into());
        save_pass(&repo, &test, &[Row::new(WT, file, &repo.states[file]), Row::new(CLAIM, "a/src.py", "2")]);
    }
    repo.store.save_inventory_needing("py:a", "listing", &[Row::new(WT, "a/src.py", "2")],
        &[id("a/test_one.py"), id("a/test_three.py")], &[], Some(&Default::default())).unwrap();
    repo
}

#[test]
fn the_deadline_keeps_what_it_checked_and_runs_only_the_unchecked() {
    let plain = two_reached_stored_tests();
    let (report, result) = plain.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(report.ran.is_empty(), "{}", report.text());
    assert_eq!(report.answered.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(),
        ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"], "{}", report.text());
    assert!(report.faults.is_empty(), "{}", report.text());
    assert_eq!(report.check_deadline, None);
    let plain_exit = report.exit;
    assert!(!plain.listed.lock().unwrap().contains(&"py:a".to_string()));

    let mut bounded = two_reached_stored_tests();
    let clock = Arc::new(AtomicU64::new(0));
    bounded.clock_jump = Some(("a/test_one.py".into(), clock.clone()));
    let (report, result) = bounded.prove_picked_on_clock(&clock);
    result.unwrap();
    assert_eq!(report.answered.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(),
        ["py:a/test_one.py::test_one"], "{}", report.text());
    assert_eq!(ran(&report), ["py:a/test_three.py::test_three"], "{}", report.text());
    assert_eq!(report.check_deadline, Some(CheckDeadline {
        rows_to_check: 5, rows_checked: 4, node: "zone:a".into(), level: "zut".into(), seconds_in: 61.0,
    }));
    assert!(!report.check_deadline.as_ref().unwrap().line().contains("run fresh"));
    assert!(!bounded.listed.lock().unwrap().contains(&"py:a".to_string()));
    assert!(report.faults.is_empty(), "{}", report.text());
    assert_eq!(report.refusal, None, "{}", report.text());
    assert_eq!(report.exit, plain_exit, "{}", report.text());
}

#[test]
fn a_kept_listing_past_the_deadline_is_listed_afresh() {
    let mut plain_exit = None;
    for jump in [false, true] {
        let mut repo = Repo::new();
        let test = id("a/test_one.py");
        repo.outcomes.retain(|id, _| id == &test);
        repo.states.insert("a/listing-only.py".into(), "1".into());
        repo.base.insert("a/listing-only.py".into(), "1".into());
        repo.outside.insert("/external/one".into(), "1".into());
        let listing_row = Row::new(WT, "a/listing-only.py", "1");
        repo.store.save_inventory_needing("py:a", "listing", std::slice::from_ref(&listing_row),
            &[test.clone()], &[], Some(&Default::default())).unwrap();
        save_pass(&repo, &test, &[Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])]);
        repo.store.save_receipt_with_commit(&Receipt {
            node: "zone:a".into(), level: "zut".into(), code: "stored".into(),
            files: repo.states.iter().filter(|(path, _)| path.starts_with("a/")).map(|(path, hash)| (path.clone(), hash.clone())).collect(),
            outside: [("/external/one".into(), "1".into())].into(),
            tests: Vec::new(), children: Vec::new(), complete: true,
        }, &CallerEnv::new(), None, Some("c1")).unwrap();
        let clock = Arc::new(AtomicU64::new(0));
        if jump {
            repo.clock_jump = Some(("/external/one".into(), clock.clone()));
        }
        let (report, result) = repo.prove_on_clock(&clock);
        result.unwrap();
        let reads = repo.current_rows.lock().unwrap();
        assert!(reads.iter().any(|row| row.name == "/external/one"), "jump={jump}");
        assert_eq!(reads.contains(&listing_row), !jump, "jump={jump}: {reads:?}");
        assert_eq!(repo.listed.lock().unwrap().contains(&"py:a".to_string()), jump, "jump={jump}: {}", report.text());
        assert!(report.faults.is_empty(), "{}", report.text());
        assert_eq!(report.refusal, None, "{}", report.text());
        assert_eq!(report.check_deadline.is_some(), jump, "{}", report.text());
        if jump {
            assert_eq!(Some(report.exit), plain_exit, "{}", report.text());
        } else {
            plain_exit = Some(report.exit);
        }
    }
}

fn a_root_whose_kept_listing_does_not_answer_is_listed_afresh(jump: bool) {
    let mut repo = Repo::new();
    let test = "rs:a/pkg/test/target::case";
    repo.roots.clear();
    repo.cargo_roots = vec!["a/pkg".into()];
    repo.outcomes.clear();
    repo.outcomes.insert(test.into(), "pass".into());
    repo.inline.insert(test.into(), "a/pkg/sub/".into());
    repo.holders.insert(test.into(), "a/test_one.py".into());
    repo.compiled.insert(test.into(), vec!["a/gen/shared.py".into()]);
    repo.states.insert("a/gen/shared.py".into(), "1".into());
    repo.states.insert("a/pkg/listing.rs".into(), if jump { "1" } else { "2" }.into());
    repo.base = repo.states.clone();
    repo.outside.insert("/external/one".into(), "1".into());
    let listing_row = Row::new(WT, "a/pkg/listing.rs", "1");
    repo.store.save_inventory_needing("rs:a/pkg", "listing", std::slice::from_ref(&listing_row),
        &[test.into()], &[], Some(&Default::default())).unwrap();
    repo.store.save_receipt_with_commit(&Receipt {
        node: "zone:a".into(), level: "zut".into(), code: "stored".into(),
        files: repo.states.iter().filter(|(path, _)| path.starts_with("a/")).map(|(path, hash)| (path.clone(), hash.clone())).collect(),
        outside: [("/external/one".into(), "1".into())].into(),
        tests: Vec::new(), children: Vec::new(), complete: true,
    }, &CallerEnv::new(), None, Some("c1")).unwrap();
    repo.edit("a/gen/shared.py", "2");
    let clock = Arc::new(AtomicU64::new(0));
    if jump {
        repo.clock_jump = Some(("/external/one".into(), clock.clone()));
    }
    let (report, result) = repo.prove_picked_on_clock(&clock);
    result.unwrap();
    assert!(report.faults.is_empty(), "{}", report.text());
    assert_eq!(report.check_deadline.is_some(), jump, "{}", report.text());
    assert!(repo.listed.lock().unwrap().contains(&"rs:a/pkg".to_string()), "{}", report.text());
    assert_eq!(ran(&report), [test], "{}", report.text());
}

macro_rules! root_listing_cases {
    ($($name:ident: $jump:expr),* $(,)?) => {
        $(#[test] fn $name() { a_root_whose_kept_listing_does_not_answer_is_listed_afresh($jump); })*
    };
}

root_listing_cases! {
    unanswered_root_listing_stale: false,
    unanswered_root_listing_past_deadline: true,
}

#[test]
fn the_deadline_reaches_a_stored_result_s_claim() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|id, _| id == &test);
    for file in ["a/claim_one.py", "a/claim_two.py"] {
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
    }
    save_pass(&repo, &test, &[
        Row::new(CLAIM, "a/claim_one.py", "1"),
        Row::new(CLAIM, "a/claim_two.py", "1"),
    ]);
    repo.store.save_inventory_needing("py:a", "listing", &[Row::new(WT, "a/src.py", "1")], &[test.clone()], &[], Some(&Default::default())).unwrap();
    let clock = Arc::new(AtomicU64::new(0));
    repo.clock_jump = Some(("a/claim_one.py".into(), clock.clone()));
    let (report, result) = repo.prove_on_clock(&clock);
    result.unwrap();
    assert_eq!(ran(&report), ["py:a/test_one.py::test_one"], "{}", report.text());
    assert!(report.answered.is_empty(), "{}", report.text());
    assert_eq!(report.check_deadline, Some(CheckDeadline {
        rows_to_check: 3, rows_checked: 2, node: "zone:a".into(), level: "zut".into(), seconds_in: 61.0,
    }));
}

#[test]
fn unanswered_failure_deadline() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.clear();
    repo.outcomes.insert(test.clone(), "fail".into());
    repo.reaches.clear();
    for file in ["a/claim_one.py", "a/listing_only.py"] {
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
    }
    let clock = Arc::new(AtomicU64::new(0));
    repo.clock_jump = Some(("a/claim_one.py".into(), clock.clone()));
    repo.store.save_run(&SavedRun {
        test: &test, key: "stored", rows: &[Row::new(CLAIM, "a/claim_one.py", "1"),
            Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])],
        duration_ms: 1, platform: "test", outcome: "fail", output: "failed", caller: "prove", group: None,
    }).unwrap();
    repo.store.save_inventory_needing("py:a", "listing", &[Row::new(WT, "a/listing_only.py", "1")],
        &[test.clone()], &[], Some(&Default::default())).unwrap();
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove_picked_on_clock(&clock);
    result.unwrap();
    assert!(report.check_deadline.is_some(), "{}", report.text());
    assert!(report.ran.iter().any(|r| r.case.id == test && r.why.iter().any(|w| w == "a stored fail not shown to hold for the code now")), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", report.text());
}

#[test]
fn failure_under_old_tool_versions_still_answers() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.clear();
    repo.outcomes.insert(test.clone(), "fail".into());
    repo.reaches.clear();
    repo.outside.insert("/usr/bin/python3".into(), "2".into());
    repo.store.save_run(&SavedRun {
        test: &test, key: "stored", rows: &[Row::new(PROGRAM, "/usr/bin/python3", "1"),
            Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])],
        duration_ms: 1, platform: "test", outcome: "fail", output: "failed", caller: "prove", group: None,
    }).unwrap();
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(report.answered.iter().any(|(case, answer)| case.id == test && answer.outcome == "fail")
        && !report.ran.iter().any(|r| r.case.id == test), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", report.text());
}

#[test]
fn a_failure_from_another_jin_build_is_run_and_a_pass_holds() {
    let another = || vec![("cjin".to_string(), "cjin 0.0.1 (another)".to_string())];
    for (what, outcome, tools, runs) in [
        ("fail, another build", "fail", another(), true),
        ("error, another build", "error", another(), true),
        ("fail, no build", "fail", Vec::new(), true),
        ("pass, another build", "pass", another(), false),
    ] {
        let mut repo = Repo::new();
        let test = id("a/test_one.py");
        repo.outcomes.clear();
        repo.outcomes.insert(test.clone(), outcome.into());
        repo.reaches.clear();
        repo.store.save_runs_made_with(&[SavedRun {
            test: &test, key: "stored", rows: &[Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])],
            duration_ms: 1, platform: "test", outcome, output: "failed", caller: "prove", group: None,
        }], "", &tools).unwrap();
        repo.edit("a/src.py", "2");
        let (report, result) = repo.prove("zut", Some("a"), false, false);
        result.unwrap();
        let ran = report.ran.iter().any(|r| r.case.id == test);
        let answered = report.answered.iter().any(|(case, _)| case.id == test);
        assert_eq!((ran, answered && runs), (runs, false), "{what}: {}", report.text());
    }
}

#[test]
fn newest_failure_not_holding_over_a_holding_pass_is_run() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.clear();
    repo.outcomes.insert(test.clone(), "fail".into());
    repo.reaches.clear();
    repo.states.insert("a/old_input.py".into(), "1".into());
    repo.base.insert("a/old_input.py".into(), "1".into());
    repo.store.save_run(&SavedRun {
        test: &test, key: "old", rows: &[Row::new(WT, "a/old_input.py", "1")],
        duration_ms: 1, platform: "test", outcome: "pass", output: "", caller: "prove", group: None,
    }).unwrap();
    repo.store.save_run(&SavedRun {
        test: &test, key: "stored", rows: &[Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])],
        duration_ms: 1, platform: "test", outcome: "fail", output: "failed", caller: "prove", group: None,
    }).unwrap();
    repo.edit("a/src.py", "2");
    let clock = Arc::new(AtomicU64::new(0));
    repo.clock_jump = Some(("a/old_input.py".into(), clock.clone()));
    let (report, result) = repo.prove_picked_on_clock(&clock);
    result.unwrap();
    assert!(report.check_deadline.is_some(), "{}", report.text());
    assert!(report.ran.iter().any(|r| r.case.id == test && r.outcome == "fail"), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", report.text());
}

#[test]
fn unreadable_output_of_a_non_holding_newest_failure_is_picked() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.clear();
    repo.outcomes.insert(test.clone(), "fail".into());
    repo.reaches.clear();
    repo.states.insert("a/claim_one.py".into(), "1".into());
    repo.base.insert("a/claim_one.py".into(), "1".into());
    repo.store.save_run(&SavedRun {
        test: &test, key: "stored", rows: &[Row::new(CLAIM, "a/claim_one.py", "1"),
            Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])],
        duration_ms: 1, platform: "test", outcome: "fail", output: "failed", caller: "prove", group: None,
    }).unwrap();
    repo.unreadable_output = Some("output unavailable".into());
    repo.edit("a/src.py", "2");
    let clock = Arc::new(AtomicU64::new(0));
    repo.clock_jump = Some(("a/claim_one.py".into(), clock.clone()));
    let (report, result) = repo.prove_picked_on_clock(&clock);
    result.unwrap();
    assert!(report.check_deadline.is_some(), "{}", report.text());
    assert!(report.ran.iter().any(|r| r.case.id == test && r.why.iter().any(|w| w == "a stored result Jin cannot read for the code now")), "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", report.text());
}

#[test]
fn a_deadline_in_scope_open_names_the_asked_node() {
    let mut repo = Repo::new();
    let test = id("a/test_one.py");
    repo.outcomes.retain(|id, _| id == &test);
    repo.reads.insert(test, vec!["/external/one".into(), "/external/two".into()]);
    repo.outside.insert("/external/one".into(), "1".into());
    repo.outside.insert("/external/two".into(), "1".into());
    let (_, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().outside.len(), 2);
    let clock = Arc::new(AtomicU64::new(0));
    repo.clock_jump = Some(("/external/one".into(), clock.clone()));
    let (report, result) = repo.prove_on_clock(&clock);
    result.unwrap();
    let deadline = report.check_deadline.unwrap();
    assert_eq!(deadline.node, "zone:a");
    assert_eq!(deadline.level, "zut");
}

#[test]
fn proven_keeps_the_receipts_it_checked() {
    let mut repo = Repo::new();
    repo.outcomes.retain(|id, _| id == &stand_ins::id("a/test_one.py") || id == &stand_ins::id("b/test_b.py"));
    let (_, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    let (missing, result) = repo.proven("zut", None);
    result.unwrap();
    assert_eq!(missing.exit, 1, "{}", missing.text());
    let (_, result) = repo.prove("zut", Some("b"), false, true);
    result.unwrap();
    let mut parent = repo.store.latest_receipt("zone:b", "zut").unwrap().unwrap();
    let mut child = parent.clone();
    child.node = "child:b".into();
    child.code = "child".into();
    child.files.clear();
    child.tests.clear();
    child.children.clear();
    child.outside = [("/external/one".into(), "1".into()), ("/external/two".into(), "1".into())].into();
    parent.children.push(repo.store.save_receipt(&child).unwrap());
    repo.store.save_receipt(&parent).unwrap();
    repo.outside = child.outside.clone();
    let clock = Arc::new(AtomicU64::new(0));
    repo.clock_jump = Some(("/external/one".into(), clock.clone()));
    let (report, result) = repo.proven_on_clock("zut", None, &clock);
    result.unwrap();
    assert!(report.receipts.iter().any(|line| line.starts_with("zone:a zut:")), "{}", report.text());
    assert!(!report.receipts.iter().any(|line| line.starts_with("zone:b zut:")), "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains("not proven: zone:b zut")), "{}", report.text());
    let deadline = report.check_deadline.as_ref().unwrap();
    assert_eq!((&*deadline.node, &*deadline.level), ("zone:b", "zut"));
    assert!(!deadline.line().contains("run fresh"));
    assert!(report.faults.is_empty(), "{}", report.text());
    assert_eq!(report.exit, missing.exit, "{}", report.text());
}

#[test]
fn a_listing_walk_past_the_deadline_is_made_afresh() {
    for jump in [false, true] {
        let mut repo = Repo::new();
        let test = id("a/test_one.py");
        repo.outcomes.retain(|id, _| id == &test);
        repo.reaches.clear();
        let members = [Row::new(LIST, "a/z", "-")];
        let group = group_row("build:listing", &members);
        repo.store.save_run(&SavedRun {
            test: &test, key: "stored", rows: std::slice::from_ref(&group), duration_ms: 1,
            platform: "test", outcome: "pass", output: "", caller: "prove",
            group: Some((&group.name, &group.hash, &members)),
        }).unwrap();
        repo.store.save_inventory_needing("py:a", "listing", &[Row::new(WT, "a/src.py", "1")], &[test.clone()], &[], Some(&Default::default())).unwrap();
        repo.edit("a/b/new.py", "1");
        repo.edit("a/z/new.py", "1");
        let clock = Arc::new(AtomicU64::new(0));
        if jump {
            repo.clock_jump = Some(("a/b".into(), clock.clone()));
        }
        let (report, result) = repo.prove_picked_on_clock(&clock);
        result.unwrap();
        assert_eq!(ran(&report).contains(&test), jump, "jump={jump}: {}", report.text());
        assert_eq!(report.check_deadline.is_some(), jump, "jump={jump}: {}", report.text());
    }
}

#[test]
fn a_failed_listing_names_its_gone_file_after_the_check_budget_is_spent() {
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
    repo.store.save_inventory_needing("rs:a", "listing", &rows, &[test.into()], &[], Some(&Default::default())).unwrap();
    repo.states.remove("a/src/value.rs");
    repo.broken.push("1:rs:a".into());
    let clock = Arc::new(AtomicU64::new(0));
    repo.clock_jump = Some(("a/tests/one.rs".into(), clock.clone()));
    let (report, proved) = repo.prove_picked_on_clock(&clock);
    let text = report.text();
    let error = proved.err().unwrap_or_else(|| panic!("{text}"));
    assert!(clock.load(Ordering::SeqCst) >= CHECK_BUDGET.as_secs(), "{text}");
    assert!(error.starts_with(&format!("1:{test} tests a/src/value.rs, which no longer exists.")), "{error} {text}");
}

#[test]
fn a_pending_listing_names_a_test_whose_file_is_gone_after_the_check_budget_is_spent() {
    let gone = id("a/test_three.py");
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.edit("a/test_three.py", "1");
    repo.base.insert("a/test_three.py".into(), "1".into());
    repo.edit("a/src.py", "2");
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
    repo.prove("zut", Some("a"), false, false).1.unwrap();
    repo.states.remove("a/test_three.py");
    repo.outcomes.remove(&gone);
    repo.failing = vec!["py:a".into()];
    let clock = Arc::new(AtomicU64::new(0));
    repo.clock_jump = Some(("a/test_one.py".into(), clock.clone()));
    let (report, _) = repo.prove_picked_on_clock(&clock);
    let text = report.text();
    assert!(clock.load(Ordering::SeqCst) >= CHECK_BUDGET.as_secs(), "{text}");
    assert!(report.findings.iter().any(|line| line.starts_with(&format!("{gone} tests a/test_three.py, which no longer exists."))), "{text}");
    assert!(!report.pending.iter().any(|(case, _)| case.id == gone), "{text}");
}
