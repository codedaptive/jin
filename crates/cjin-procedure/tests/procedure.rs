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
            let ask = cjin_procedure::Ask { level: level.into(), zone: zone.map(str::to_owned), base: base.into(), commit: base.into(), ..Default::default() };
            stand_ins::failed(cjin_procedure::prove(world, &repo.store, None, &ask, &mut cjin_report::Report::default()).1)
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
    repo.cargo_roots.clear();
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
    assert_eq!(report.stop_kind, std::collections::BTreeSet::from([cjin_report::StopKind::Failed]));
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
fn plan_names_failed_cargo_root_and_keeps_other_root() {
    let mut repo = Repo::new();
    for test in ["a/x/tests/one.rs", "a/y/tests/two.rs"] {
        repo.declared.push((test.into(), "zut".into()));
        repo.states.insert(test.into(), "1".into());
        repo.base.insert(test.into(), "1".into());
        repo.reaches.get_mut("a/src.py").unwrap().push(test.into());
    }
    let unlevelled = "a/x/tests/three.rs";
    repo.states.insert(unlevelled.into(), "1".into());
    repo.base.insert(unlevelled.into(), "1".into());
    repo.reaches.get_mut("a/src.py").unwrap().push(unlevelled.into());
    let rows = [cjin_rows::Row::new(cjin_rows::WT, unlevelled, "1")];
    cjin_store::Inventories::save_inventory_needing(
        &repo.store, "rs:a/x", "old", &rows, &["rs:a/x/test/three::works".into()], &[], None,
        &[("rs:a/x/test/three::works".into(), unlevelled.into())],
    ).unwrap();
    repo.edit("a/src.py", "2");
    let report = repo.with_world(|world| {
        let mut config = world.config.clone();
        config.runners = vec![cjin_cases::RunnerConfig {
            name: "rs".into(), kind: "cargo".into(), program: None,
            roots: vec![cjin_cases::TestRoot { path: "a/x".into(), failed: Some("1:error: failed to parse manifest at `a/x/Cargo.toml`\nmore detail".into()) }, "a/y".into()],
        }];
        let world = cjin_procedure::World { config: &config, ..*world };
        let ask = cjin_procedure::Ask { level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), commit: "HEAD".into(), plan: true, jobs: 1, ..Default::default() };
        let mut report = cjin_report::Report::default();
        let (_, result) = cjin_procedure::prove(&world, &repo.store, None, &ask, &mut report);
        assert!(result.is_ok(), "{result:?} {}", report.text());
        report
    });
    assert_eq!(report.planned.iter().filter(|line| line.as_str() == "zone:a zut: not yet known: Cargo could not list the tests of rs:a/x (error: failed to parse manifest at `a/x/Cargo.toml`). cjin prove meets it as a failed listing: run cjin prove.").count(), 1, "{}", report.text());
    assert!(report.planned.iter().any(|line| line.contains("a/y/tests/two.rs")), "{}", report.text());
    assert!(!report.planned.iter().any(|line| line.contains("a/x/tests/one.rs")), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains(unlevelled)), "{}", report.text());
    assert!(!report.planned.iter().any(|line| line.contains(unlevelled)), "{}", report.text());
    let size = report.size.clone().unwrap_or_default();
    assert!(size.contains("is not yet known") && size.contains("rs:a/x") && !size.contains("the listings name"), "{size}");
}

#[test]
fn plan_size_of_a_full_run_never_counts_a_failed_root() {
    let mut repo = Repo::new();
    let files = ["a/tests/top.rs", "a/x/tests/one.rs"];
    for test in files {
        repo.declared.push((test.into(), "zut".into()));
        repo.states.insert(test.into(), "1".into());
        repo.base.insert(test.into(), "1".into());
        repo.reaches.get_mut("a/src.py").unwrap().push(test.into());
    }
    let rows = files.map(|file| cjin_rows::Row::new(cjin_rows::WT, file, "1"));
    cjin_store::Inventories::save_inventory_needing(
        &repo.store, "rs:a", "kept", &rows,
        &["rs:a/test/top::works".into(), "rs:a/x/test/one::works".into()], &[], None,
        &[("rs:a/test/top::works".into(), files[0].into()), ("rs:a/x/test/one::works".into(), files[1].into())],
    ).unwrap();
    repo.edit("a/src.py", "2");
    let report = repo.with_world(|world| {
        let mut config = world.config.clone();
        config.runners = vec![cjin_cases::RunnerConfig {
            name: "rs".into(), kind: "cargo".into(), program: None,
            roots: vec!["a".into(), cjin_cases::TestRoot {
                path: "a/x".into(), failed: Some("1:error: failed to parse manifest at `a/x/Cargo.toml`".into()),
            }],
        }];
        let world = cjin_procedure::World { config: &config, ..*world };
        let ask = cjin_procedure::Ask {
            level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), commit: "HEAD".into(), plan: true, full: true,
            because: "check the full set".into(), jobs: 1, ..Default::default()
        };
        let mut report = cjin_report::Report::default();
        let (_, result) = cjin_procedure::prove(&world, &repo.store, None, &ask, &mut report);
        assert!(result.is_ok(), "{result:?} {}", report.text());
        report
    });
    let size = report.size.clone().unwrap_or_default();
    assert!(size.contains("is not yet known") && size.contains("rs:a/x"), "{size}");
    assert!(size.contains("the listings name 1 test more"), "{size}");
    assert!(!size.contains("zone:a zut"), "{size}");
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
    use cjin_runner::{Ending, RunError};
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.edit("a/data", "1");
    let test = id("a/test_one.py");
    let message = "a/data changed while it ran";
    repo.errors.insert(test.clone(), RunError::from(Ending::Pending {
        message: message.into(), fault: None, tracer_fault: false, unkept: None,
        retry_on_change: Some(vec![cjin_rows::Row::new(cjin_rows::WT, "a/data", "1")]), reads: vec![],
    }));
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
fn a_pending_listing_is_one_finding_and_the_call_exits_1() {
    let mut repo = Repo::new();
    repo.failing = vec!["py:a".into()];
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert_eq!(report.refusal, None, "{}", report.text());
    assert_eq!(report.findings.iter().filter(|f| *f == "py:a: a cannot be listed").count(), 1, "{}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), None, "{}", report.text());
}

#[test]
fn unreadable_blobs_fail_the_call() {
    let mut repo = Repo::new();
    repo.edit("a/test_one.py", "2");
    repo.git_fails.insert("blobs", cjin_runner::RunFault::Failed("git cat-file --batch: its answer ended early".into()));
    let (report, proved) = repo.prove("zut", None, false, false);
    assert_eq!(stand_ins::failed(proved), "4:git cat-file --batch: its answer ended early");
    assert!(report.ran.is_empty(), "{}", report.text());
}
