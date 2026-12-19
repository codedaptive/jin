// codechi:test rit
//! One test per rule of the procedure, against the stand-ins.
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};

#[test]
fn a_swift_target_runs_for_a_changed_non_swift_build_input() {
    let mut repo = Repo::new();
    let file = "a/Tests/ShopTests/CartTests.swift";
    let input = "a/Sources/Cart.c";
    let test = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal".to_string();
    repo.swift_roots = vec!["a".into()];
    repo.base.insert(file.into(), "1".into());
    repo.edit(file, "1");
    repo.declared.push((file.into(), "zut".into()));
    repo.outcomes.insert(test.clone(), "pass".into());
    repo.inline.insert(test.clone(), "a/Tests/ShopTests/".into());
    repo.compiled.insert(test.clone(), vec![input.into()]);
    repo.base.insert(input.into(), "1".into());
    repo.edit(input, "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(ran(&report).contains(&test), "{}", report.text());
}

#[test]
fn scope_errors_are_tool_faults() {
    for (name, level, zone, base, reason, slower_path) in [
        ("unknown level", "bad", None, "HEAD", "unknown-level", "a listed level (zut, zit, rit), or the word added to levels in jin.toml"),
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
fn include_ignored_in_unchanged_named_zone() {
    let mut repo = Repo::new();
    repo.ignored.push(id("a/test_one.py"));
    repo.include_ignored = true;
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(ran(&report).contains(&id("a/test_one.py")), "{}", report.text());
}

#[test]
fn receipt_is_partial_after_dropping_an_unplaced_carried_test() {
    let mut repo = Repo::new();
    for file in ["a/sub/unit.py", "a/gen/shared.py"] {
        repo.states.insert(file.into(), "1".into());
    }
    repo.base = repo.states.clone();
    let lost = "py:a/sub/::lost";
    repo.outcomes.insert(lost.into(), "pass".into());
    repo.holders.insert(lost.into(), "a/test_one.py".into());
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert!(ran(&first).iter().any(|id| id == lost), "{}", first.text());
    repo.outcomes.remove(lost);
    repo.compiled.insert(lost.into(), vec!["a/gen/shared.py".into()]);
    repo.edit("a/gen/shared.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
    assert!(!receipt.tests.iter().any(|test| test.test == lost), "{}", report.text());
    assert!(!receipt.complete, "{}", report.text());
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
    assert_eq!(report.planned.len(), 5, "{}", report.text());
    assert!(report.planned[0].contains("zone:a zut: the tests in a/test_one.py"));
    assert!(report.planned[1].contains("not yet known") && report.planned[1].contains("a/src.py"));
    assert!(report.planned[2].contains("zone:a zit: the tests in a/test_two.py"));
    assert_eq!(report.planned[3], "py:a: its tests are not yet known: no listing of it is kept. prove lists it first, then decides whether the run goes wide.");
    assert_eq!(report.planned[4], "rs:a: its tests are not yet known: no listing of it is kept. prove lists it first, then decides whether the run goes wide.");
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), None);
}

#[test]
fn a_stored_pending_never_holds_its_test() {
    use cjin_store::History;
    let test = id("a/test_one.py");
    let fault = format!("{test}: the tracer could not see /bin/sync (ReadLost). Its reads are unknown. Repeat the same command. If it recurs, report this tracer fault to Jin's creator.");
    let unannounced = format!("{test}: the tracer could not see /usr/bin/time (NotInjected). Its reads are unknown. \
        A child did not announce its start. It may have been killed before the tracer loaded.");
    let mixed = format!("{unannounced} {test} left child processes running [12]. Stop and wait for every child before the test ends.");
    for message in [unannounced.as_str(), fault.as_str(), mixed.as_str(), "a/data changed while it ran"] {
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
    assert_eq!(tail[1], "tool fault: listing-timeout; slower path: [limits] build = \"12m\" in jin.toml", "{text}");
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
        assert_eq!(report.refusal, None, "{}", report.text());
        assert_eq!(report.findings.iter().filter(|line| *line == "py:a: a listing was stopped at the 360 s deadline, with every process it started.").count(), 1, "{}", report.text());
        assert_eq!(report.faults.iter().filter(|fault| fault.reason == "listing-timeout").count(), 1, "{}", report.text());
        assert!(repo.listed.lock().unwrap().contains(&"py:b".to_string()));
        assert!(report.ran.iter().any(|run| run.case.id == "py:b/test_b.py::test_b" && run.outcome == outcome), "{}", report.text());
        assert_eq!(report.exit, exit, "{}", report.text());
        let (plan, _) = repo.prove("zut", None, true, false);
        assert!(!plan.text().contains("the last listing of py:a failed"), "{}", plan.text());
    }
}

#[test]
fn a_bound_stopped_listing_stays_pending() {
    let mut failed = Vec::new();
    for scenario in ["stored inventory", "earlier failure", "nothing stored"] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.listing_rows = true;
            repo.edit("a/src.py", "2");
            if scenario == "stored inventory" {
                let (report, proved) = repo.prove("zut", Some("a"), false, false);
                proved.unwrap();
                assert_eq!(report.exit, 0, "{scenario}: {}", report.text());
                repo.edit("a/test_one.py", "2");
            } else if scenario == "earlier failure" {
                repo.failing.push("py:a".into());
                let (report, proved) = repo.prove("zut", Some("a"), false, false);
                proved.unwrap();
                assert_eq!(report.exit, 5, "{scenario}: {}", report.text());
                repo.failing.clear();
            }
            let before = repo.store.latest_receipt("zone:a", "zut").unwrap().map(|receipt| receipt.id());
            repo.bound_listing.push("py:a".into());
            let (report, proved) = repo.prove("zut", Some("a"), false, false);
            proved.unwrap();
            assert_eq!(report.exit, 5, "{scenario}: {}", report.text());
            assert!(report.faults.is_empty(), "{scenario}: {}", report.text());
            assert_eq!(report.refusal, None, "{scenario}: {}", report.text());
            assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap().map(|receipt| receipt.id()), before, "{scenario}");
            if scenario == "stored inventory" {
                for file in ["a/test_one.py", "a/test_two.py", "a/test_three.py"] {
                    assert!(report.pending.iter().any(|(case, reasons)| case.id == id(file)
                        && reasons.iter().any(|reason| reason.contains("a listing was stopped at the bound --within gave this invocation"))),
                        "{scenario} {file}: {}", report.text());
                }
                repo.bound_listing.clear();
                let (next, proved) = repo.prove("zut", Some("a"), false, false);
                proved.unwrap();
                assert!(ran(&next).contains(&id("a/test_one.py")), "{scenario}: {}", next.text());
            } else if scenario == "earlier failure" {
                let (plan, proved) = repo.prove("zut", None, true, false);
                proved.unwrap();
                assert!(plan.text().contains("the last listing of py:a failed"), "{scenario}: {}", plan.text());
            } else {
                let (plan, proved) = repo.prove("zut", None, true, false);
                proved.unwrap();
                assert!(!plan.text().contains("the last listing of py:a failed"), "{scenario}: {}", plan.text());
            }
        });
        if result.is_err() {
            failed.push(scenario);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn a_pending_listing_is_one_finding_and_the_call_exits_5() {
    let mut repo = Repo::new();
    repo.failing = vec!["py:a".into()];
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert_eq!(report.refusal, None, "{}", report.text());
    assert_eq!(report.findings.iter().filter(|f| *f == "py:a: a cannot be listed").count(), 1, "{}", report.text());
    assert_eq!(report.exit, 5, "{}", report.text());
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), None, "{}", report.text());
}

#[test]
fn a_tracer_fault_listing_never_clears_a_kept_listing_failure() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.failing = vec!["py:a".into()];
    repo.prove("zut", Some("a"), false, false).1.unwrap();
    let failure = "the last listing of py:a failed";
    let (before, checked) = repo.proven("zut", Some("a"));
    checked.unwrap();
    assert!(before.findings.iter().any(|line| line.contains(failure)), "{}", before.text());
    repo.failing.clear();
    repo.tracer_faulting = vec!["py:a".into()];
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(report.findings.iter().any(|line| line.contains("py:a: a trace lost")), "{}", report.text());
    let (after, checked) = repo.proven("zut", Some("a"));
    checked.unwrap();
    assert!(after.findings.iter().any(|line| line.contains(failure)), "{}", after.text());
}

#[test]
fn a_pending_listing_naming_a_gone_test_stops_only_a_call_that_picks_it() {
    use cjin_rows::{Row, WT};
    use cjin_store::{Inventories, Observations, SavedRun};
    let mut failed = Vec::new();
    for picked in [false, true] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.failing = vec!["py:a".into()];
            let test = id(if picked { "a/test_one.py" } else { "a/test_old.py" });
            let inventory = if picked { "a/gone.py" } else { "a/test_old.py" };
            let inventory_rows = [Row::new(WT, inventory, "1")];
            let rows = if picked {
                repo.base.insert("a/gone.py".into(), "1".into());
                vec![Row::new(WT, "a/test_one.py", "1"), Row::new(WT, "a/gone.py", "1")]
            } else {
                repo.edit("a/src.py", "2");
                vec![Row::new(WT, "a/test_old.py", "1")]
            };
            repo.store.save_inventory("py:a", "old", &inventory_rows, std::slice::from_ref(&test), &[]).unwrap();
            repo.store.save_run(&SavedRun {
                test: &test, key: "old", rows: &rows, duration_ms: 1, platform: "test", outcome: "pass",
                output: "", caller: "prove", group: None,
            }).unwrap();
            let (report, proved) = repo.prove("zut", Some("a"), false, false);
            assert_eq!(report.refusal, None, "picked={picked}: {}", report.text());
            if picked {
                assert_eq!(proved.err().as_deref(), Some("1:py:a/test_one.py::test_one tests a/gone.py, which no longer exists. Delete the test or point it at the new file.\na cannot be listed"), "picked={picked}: {}", report.text());
            } else {
                assert!(proved.is_ok(), "picked={picked}: {proved:?} {}", report.text());
                assert_eq!(report.findings.iter().filter(|f| f.contains("which no longer exists")).count(), 1, "picked={picked}: {}", report.text());
                assert_eq!(report.exit, 5, "picked={picked}: {}", report.text());
            }
        });
        if result.is_err() {
            failed.push(picked);
        }
    }
    assert!(failed.is_empty(), "failed rows, picked: {failed:?}");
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
