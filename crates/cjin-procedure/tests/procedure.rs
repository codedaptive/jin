// codechi:test rit
//! One test per rule of the procedure, against the stand-ins.
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};

#[test]
fn scope_errors_are_tool_faults() {
    for (name, level, zone, base, reason, slower_path) in [
        ("unknown level", "bad", None, "HEAD", "usage", "cjin prove --level <zut|zit|rit>"),
        ("unknown zone", "zut", Some("bad"), "HEAD", "usage", "cjin prove --level zut --zone <a|b>"),
        ("unknown base", "zut", None, "missing", "git", "the same command once git answers for missing, or --base <a revision git knows>"),
    ] {
        let repo = Repo::new();
        let error = repo.with_world(|world| {
            let ask = cjin_procedure::Ask { level: level.into(), zone: zone.map(str::to_owned), base: base.into(), ..Default::default() };
            cjin_procedure::prove(world, &ask, &mut cjin_report::Report::default()).err().unwrap()
        });
        assert!(error.starts_with("4:"), "{name}: {error}");
        if name == "unknown base" {
            assert!(error.starts_with("4:missing is not a revision here.\n"), "{error}");
        }
        let fault = cjin_cases::ToolFault::from_text(&error).unwrap_or_else(|| panic!("{name}: {error}"));
        assert_eq!(fault.reason, reason, "{name}");
        assert_eq!(fault.slower_path, slower_path, "{name}");
    }
}

#[test]
fn run_and_write() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert_eq!(ran(&report), [id("a/test_one.py")]);
    assert_eq!(report.exit, 0, "{}", report.text());
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert_eq!(receipt.tests.iter().map(|t| t.test.clone()).collect::<Vec<_>>(), [id("a/test_one.py")]);
    assert_eq!(receipt.files["a/src.py"], "2");
    assert!(report.findings.iter().any(|f| f.starts_with("zone:a zut holds; receipt ")), "{:?}", report.findings);
}

#[test]
fn trust() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    repo.prove("zut", None, false, false).1.unwrap();
    repo.edit("a/src.py", "3");
    repo.prove("zut", None, false, false).1.unwrap();
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert!(ran(&report).is_empty(), "{}", report.text());
    assert!(report.receipts[0].starts_with("zone:a zut: receipt "), "{:?}", report.receipts);
    assert_eq!(report.exit, 0);
}

#[test]
fn descend() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let zut = repo.prove("zut", None, false, false);
    assert_eq!(ran(&zut.0), [id("a/test_one.py")]);
    let (report, proved) = repo.prove("zit", None, false, false);
    proved.unwrap();
    assert_eq!(ran(&report), [id("a/test_two.py")], "{}", report.text());
    let below = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    let zit = repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap();
    assert_eq!(zit.children, [below.id()]);
}

#[test]
fn block() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.outcomes.insert(id("a/test_one.py"), "fail".into());
    let (report, proved) = repo.prove("rit", None, false, false);
    proved.unwrap();
    assert_eq!(ran(&report), [id("a/test_one.py")]);
    assert_eq!(report.exit, 1);
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), None);
    assert_eq!(report.not_run, [
        "zone:a zit: not run; zut did not hold in zone:a (1 did not pass).",
        "repo rit: not run; zut did not hold in zone:a (1 did not pass).",
    ]);
    let text = report.text();
    let (ran_at, not_run_at) = (text.find("ran fail").unwrap(), text.find("not run: zone:a zit").unwrap());
    assert!(ran_at < not_run_at, "{text}");
}

#[test]
fn untouched_zone_not_visited() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zit", None, false, false);
    proved.unwrap();
    assert!(!ran(&report).contains(&id("b/test_b.py")));
    assert_eq!(repo.store.latest_receipt("zone:b", "zut").unwrap(), None);
    assert!(report.findings.contains(&"1 zones have no changed file and were not visited.".to_string()), "{:?}", report.findings);
}

#[test]
fn no_result_not_run() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert!(!ran(&report).contains(&id("a/test_three.py")));
    assert_eq!(report.exit, 0);
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some());
}

#[test]
fn undeclared_runs_at_both_tiers_and_is_named_once() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.undeclared = vec!["a/test_new.py".into(), "b/test_old.py".into()];
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_new.py".into());
    for file in ["a/test_new.py", "b/test_old.py"] {
        repo.states.insert(file.into(), "1".into());
        repo.outcomes.insert(id(file), "pass".into());
    }
    repo.base.insert("b/test_old.py".into(), "1".into());
    let (report, proved) = repo.prove("rit", None, false, false);
    proved.unwrap();
    assert!(report.refusal.is_none(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    let file = "a/test_new.py";
    let lines: Vec<_> = report.findings.iter().filter(|l| l.contains("a/test_new.py declares no level")).collect();
    assert_eq!(lines.len(), 1, "{}", report.text());
    assert!(lines[0].contains("Add this line") && lines[0].contains("# codechi:test <level>"));
    assert!(!report.findings.iter().any(|l| l.contains("b/test_old.py")));
    assert!(ran(&report).contains(&id(file)));
    for (node, level) in [("zone:a", "zut"), ("repo", "rit")] {
        let receipt = repo.store.latest_receipt(node, level).unwrap().unwrap();
        assert!(receipt.tests.iter().any(|t| t.test == id(file)), "{node} {level}");
    }
}

#[test]
fn ting_unresolved_remark() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.notes = vec![cjin_ting::Note { kind: "unresolved".into(), detail: "3 references".into() }];
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert!(report.findings.contains(&"Ting: unresolved: 3 references".to_string()), "{:?}", report.findings);
}

#[test]
fn full_run() {
    let repo = Repo::new();
    let (report, proved) = repo.prove("rit", None, false, true);
    proved.unwrap();
    let mut ran = ran(&report);
    ran.sort();
    let mut every: Vec<String> = stand_ins::TESTS.iter().map(|(f, _)| id(f)).collect();
    every.sort();
    assert_eq!(ran, every, "{}", report.text());
    assert_eq!(report.exit, 0);
    assert!(repo.store.latest_receipt("repo", "rit").unwrap().is_some());
    assert!(report.findings.contains(&"Ting cannot yet say whether top/test_all.py reaches zone:a through its interface.".to_string()));
    assert_eq!(report.findings.iter().filter(|f| f.contains("public interface")).count(), 1);
}

#[test]
fn plan_runs_and_writes_nothing() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zit", Some("a"), true, false);
    proved.unwrap();
    assert!(report.ran.is_empty());
    assert_eq!(report.planned.len(), 3);
    assert!(report.planned[0].contains("zone:a zut: the tests in a/test_one.py"));
    assert!(report.planned[1].contains("not yet known") && report.planned[1].contains("a/src.py"));
    assert!(report.planned[2].contains("zone:a zit: the tests in a/test_two.py"));
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), None);
}

#[test]
fn a_stored_pending_never_holds_its_test() {
    use cjin_store::History;
    let test = id("a/test_one.py");
    let fault = format!("{test}: the tracer could not see /bin/sync (ReadLost). Its reads are unknown. Repeat the same command. If it recurs, report this tracer fault to Jin's creator.");
    let protected = format!("{test}: the tracer could not see /usr/bin/time (Protected). Its reads are unknown. Use a traceable copy of the program.");
    let mixed = format!("{protected} {test} left child processes running [12]. Stop and wait for every child before the test ends.");
    for message in [protected.as_str(), fault.as_str(), mixed.as_str(), "a/data changed while it ran"] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.edit("a/data", "1");
        let inputs = [cjin_rows::Row::new(cjin_rows::WT, "a/data", "1")];
        repo.store.save_pending(&test, message, &inputs).unwrap();
        let (report, proved) = repo.prove("zut", None, false, false);
        proved.unwrap();
        assert_eq!(ran(&report), [id("a/test_one.py")], "{message}");
        assert_eq!(report.exit, 0, "{message}");
        assert_eq!(report.refusal, None, "{message}");
        assert_eq!(report.findings.iter().filter(|f| *f == message).count(), 0, "{message}");
        assert!(repo.store.pending_of(std::slice::from_ref(&test)).unwrap().is_empty(), "{message}");
    }
}

#[test]
fn a_run_whose_input_changed_is_one_finding_and_runs_at_the_next_call() {
    use cjin_runner::RunError;
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.edit("a/data", "1");
    let test = id("a/test_one.py");
    let message = "a/data changed while it ran";
    repo.errors.insert(test.clone(), RunError::Pending {
        message: message.into(), fault: None, tracer_fault: false, tree_changed: false,
        retry_on_change: Some(vec![cjin_rows::Row::new(cjin_rows::WT, "a/data", "1")]), reads: vec![],
    });
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert!(report.ran.is_empty(), "{}", report.text());
    assert_eq!(report.exit, 5);
    assert_eq!(report.refusal, None);
    assert_eq!(report.findings.iter().filter(|f| *f == message).count(), 1, "{}", report.text());
    assert!(report.pending.iter().any(|(case, _)| case.id == test), "{}", report.text());
    repo.errors.clear();
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert_eq!(ran(&report), [test]);
    assert_eq!(report.exit, 0);
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert!(report.ran.is_empty(), "{}", report.text());
    assert_eq!(report.exit, 0);
}

#[test]
fn uncovered_file_and_listing_deadline_end_on_the_uncovered_file() {
    let mut repo = Repo::new();
    repo.roots.retain(|root| root != "b");
    repo.faulting = vec!["py:a".into()];
    repo.edit("b/lib.rs", "2");
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    let text = report.text();
    assert_eq!(report.exit, 4, "{text}");
    let reasons: Vec<_> = report.faults.iter().map(|fault| fault.reason.as_str()).collect();
    assert_eq!(reasons, ["no-runner", "listing-timeout"], "{text}");
    let tail: Vec<_> = text.lines().rev().take(2).collect();
    assert_eq!(tail[1], "tool fault: listing-timeout; slower path: a longer [limits] build", "{text}");
    assert!(text.lines().next_back().unwrap().starts_with("tool fault: no-runner; slower path: "), "{text}");
}

#[test]
fn listing_deadline_fault_does_not_stop_another_root_or_persist() {
    for (outcome, exit) in [("pass", 4), ("fail", 1)] {
        let mut repo = Repo::new();
        repo.roots = vec!["a".into(), "b".into()];
        repo.faulting = vec!["py:a".into()];
        repo.outcomes.insert(id("b/test_b.py"), outcome.into());
        repo.edit("a/src.py", "2");
        repo.edit("b/src.py", "2");
        let (report, proved) = repo.prove("zut", None, false, false);
        assert!(proved.is_ok(), "{proved:?} {}", report.text());
        assert!(report.refusal.as_deref().is_some_and(|message| message.contains("py:a: a listing was stopped at the 360 s deadline")), "{}", report.text());
        assert!(repo.listed.lock().unwrap().contains(&"py:b".to_string()));
        assert!(report.ran.iter().any(|run| run.case.id == "py:b/test_b.py::test_b" && run.outcome == outcome), "{}", report.text());
        assert_eq!(report.exit, exit, "{}", report.text());
        let (plan, _) = repo.prove("zut", None, true, false);
        assert!(!plan.text().contains("the last listing of py:a failed"), "{}", plan.text());
    }
}

#[test]
fn a_listing_that_fails_for_no_named_reason_is_a_build_failure() {
    let long = (1..=60).map(|n| format!("line {n}")).collect::<Vec<_>>().join("\n");
    let bound = cjin_runner::stopped_text("a listing", std::time::Duration::from_secs(360), true, "listing-timeout");
    let timeout = cjin_runner::stopped_text("a listing", std::time::Duration::from_secs(30), false, "listing-timeout");
    for (name, message, exit) in [
        ("timeout", Some(timeout.as_str()), 4),
        ("pending", None, 1),
        ("long message", Some(long.as_str()), 1),
        ("bound cut", Some(bound.as_str()), 5),
    ] {
        let mut repo = Repo::new();
        match message {
            Some(message) => { repo.failing_with.insert("py:a".into(), message.into()); }
            None => repo.failing.push("py:a".into()),
        }
        repo.edit("a/src.py", "2");
        repo.edit("b/src.py", "2");
        let (report, proved) = repo.prove("zut", None, false, false);
        if name == "bound cut" {
            let error = proved.expect_err("a bound cut ends the call as a stop");
            assert!(error.starts_with("a listing was stopped at the bound"), "{error}");
            assert!(!report.build_failed, "{}", report.text());
            assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), None, "{name}: {}", report.text());
            continue;
        }
        assert!(proved.is_ok(), "{name}: {proved:?} {}", report.text());
        assert_eq!(report.exit, exit, "{name}: {}", report.text());
        if name == "timeout" {
            assert_eq!(report.faults.len(), 1, "{}", report.text());
            assert_eq!(report.faults[0].reason, "listing-timeout");
            assert!(!report.build_failed);
        } else {
            assert_eq!(report.refusal, None, "{name}: {}", report.text());
        }
        assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), None, "{name}: {}", report.text());
        if name == "pending" {
            assert_eq!(report.findings.iter().filter(|f| f.contains("py:a: a cannot be listed")).count(), 1, "{}", report.text());
        }
        if name == "long message" {
            assert!(report.findings.iter().any(|f| f.contains("10 earlier lines") && f.contains("line 60") && !f.contains("line 1\n")), "{}", report.text());
        }
        if exit == 1 {
            assert!(ran(&report).contains(&id("b/test_b.py")), "{name}: {}", report.text());
            let (plan, result) = repo.prove("zut", Some("a"), true, false);
            assert!(result.is_ok(), "{name}: {result:?}");
            assert!(plan.text().contains("the last listing of py:a failed"), "{name}: {}", plan.text());
        }
    }
}

#[test]
fn a_named_listing_fault_keeps_its_tests_not_run() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    let (first, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert_eq!(first.exit, 0, "{}", first.text());
    assert!(ran(&first).contains(&id("a/test_one.py")));
    let lines = (1..=60).map(|n| format!("line {n}")).collect::<Vec<_>>().join("\n");
    repo.failing_with.insert("py:a".into(), format!("4:{lines}\ntool fault: listing-timeout; slower path: [limits] build = \"1m\" in jin.toml"));
    repo.edit("a/test_one.py", "changed");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert_eq!(report.exit, 4, "{}", report.text());
    assert_eq!(report.faults.len(), 1);
    assert_eq!(report.faults[0].reason, "listing-timeout");
    assert!(!report.build_failed);
    let text = report.text();
    let (_, block) = text.split_once("not run py:a/test_one.py::test_one (").unwrap_or_else(|| panic!("{text}"));
    let (reason, _) = block.split_once(")\n").unwrap_or_else(|| panic!("{text}"));
    assert!(reason.starts_with("py:a: 11 earlier lines"), "{reason}");
    assert!(reason.contains("line 60\ntool fault: listing-timeout"), "{reason}");
    assert!(!reason.contains("4:") && !reason.contains("line 10\n"), "{reason}");
}

#[test]
fn a_tracer_listing_failure_is_not_a_tool_fault() {
    let mut repo = Repo::new();
    repo.failing_traced.insert("py:a".into(), cjin_runner::stopped_text("a listing", std::time::Duration::from_secs(30), false, "listing-timeout"));
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert_eq!(report.exit, 5, "{}", report.text());
    assert!(report.faults.is_empty());
}

#[test]
fn a_failed_listing_bounds_every_not_run_line() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    let (first, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert_eq!(first.exit, 0, "{}", first.text());
    assert!(ran(&first).contains(&id("a/test_one.py")));
    repo.failing_with.insert("py:a".into(), (1..=60).map(|n| format!("line {n}")).collect::<Vec<_>>().join("\n"));
    repo.edit("a/test_one.py", "changed");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    let text = report.text();
    let (_, block) = text.split_once("not run py:a/test_one.py::test_one (").unwrap_or_else(|| panic!("{text}"));
    let (reason, _) = block.split_once(")\n").unwrap_or_else(|| panic!("{text}"));
    assert!(reason.contains("10 earlier lines"), "{reason}");
    assert!(reason.contains("line 60"), "{reason}");
    assert!(!reason.contains("line 1\n") && !reason.contains("line 5\n"), "{reason}");
}

#[test]
fn a_pending_listing_naming_a_gone_test_is_a_build_failure() {
    use cjin_rows::{Row, WT};
    use cjin_store::{Inventories, Observations, SavedRun};
    let mut repo = Repo::new();
    repo.failing = vec!["py:a".into()];
    let test = id("a/test_old.py");
    let rows = [Row::new(WT, "a/test_old.py", "1")];
    repo.store.save_inventory("py:a", "old", &rows, std::slice::from_ref(&test), &[]).unwrap();
    repo.store.save_run(&SavedRun {
        test: &test, key: "old", rows: &rows, duration_ms: 1, platform: "test", outcome: "pass",
        output: "", caller: "prove", group: None,
    }).unwrap();
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert_eq!(report.findings.iter().filter(|f| f.contains("which no longer exists")).count(), 1, "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert_eq!(report.refusal, None, "{}", report.text());
}

#[test]
fn a_stranded_test_whose_source_was_deleted_is_a_build_failure() {
    use cjin_rows::{Row, WT};
    use cjin_store::{Inventories, Observations, SavedRun};
    let mut repo = Repo::new();
    repo.failing.push("py:a".into());
    repo.base.insert("a/value.py".into(), "1".into());
    let test = id("a/test_one.py");
    let rows = [Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"]), Row::new(WT, "a/value.py", "1")];
    repo.store.save_inventory("py:a", "old", &rows, std::slice::from_ref(&test), &[]).unwrap();
    repo.store.save_run(&SavedRun {
        test: &test, key: "old", rows: &rows, duration_ms: 1, platform: "test", outcome: "pass",
        output: "", caller: "prove", group: None,
    }).unwrap();
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?}: {}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert_eq!(report.refusal, None, "{}", report.text());
    assert!(report.findings.iter().any(|f| f.contains("py:a/test_one.py::test_one tests a/value.py, which no longer exists")), "{}", report.text());
}

#[test]
fn unreadable_blobs_fail_the_call() {
    let mut repo = Repo::new();
    repo.edit("a/test_one.py", "2");
    repo.git_fails.insert("blobs", "git cat-file --batch: its answer ended early".into());
    let (report, proved) = repo.prove("zut", None, false, false);
    assert_eq!(proved.unwrap_err(), "4:git cat-file --batch: its answer ended early");
    assert!(report.ran.is_empty(), "{}", report.text());
}
