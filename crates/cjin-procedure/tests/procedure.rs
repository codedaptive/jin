// codechi:test rit
//! One test per rule of the procedure, against the stand-ins.
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};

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
fn undeclared_refused() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.undeclared = vec!["a/test_new.py".into(), "b/test_old.py".into()];
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_new.py".into());
    for file in ["a/test_new.py", "b/test_old.py"] {
        repo.outcomes.insert(id(file), "pass".into());
    }
    let (report, proved) = repo.prove("zut", None, false, false);
    let refused = proved.unwrap_err();
    assert!(refused.starts_with("3:a/test_new.py declares no level. Add this line on its first lines, before any code (an attribute such as #![cfg(unix)] is code): # codechi:test <level>"), "{refused}");
    assert!(!refused.contains("b/test_old.py"));
    assert!(report.ran.is_empty());
}

#[test]
fn ting_cannot_answer_yet() {
    use cjin_ting::{NotYetWhy::{Building, Queued, Silent}, TingError::{NotYet, Other}};
    let pending = |why| NotYet { folder: "/repo".into(), why };
    let stopped = || Other("ccting status was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.".into());
    let mut failures = Vec::new();
    for (name, level, method, index, error, prefix, token) in [
        ("building", "zut", "check_fresh", 0, pending(Building), "4:Ting is still building its index of /repo", ""),
        ("queued", "zut", "check_fresh", 0, pending(Queued(3)), "4:", "queued at place 3"),
        ("silent", "zut", "check_fresh", 0, pending(Silent), "4:", "did not answer within 30 s"),
        ("files", "zut", "test_files", 0, pending(Building), "4:", ""),
        ("change", "zut", "reach", 0, pending(Building), "4:", ""),
        ("per-file", "zut", "reach", 1, pending(Building), "4:", ""),
        ("zone", "rit", "reach", 1, pending(Building), "4:", ""),
        ("passage", "rit", "passage", 0, pending(Building), "4:", ""),
        ("fresh bound", "zut", "check_fresh", 0, stopped(), "4:", "No test run had started"),
        ("files bound", "zut", "test_files", 0, stopped(), "4:", "No test run had started"),
        ("walk bound", "rit", "passage", 0, stopped(), "4:", "No test run had started"),
        ("proven building", "proven", "check_fresh", 0, pending(Building), "4:", ""),
        ("proven bound", "proven", "check_fresh", 0, stopped(), "4:", ""),
        ("stale", "zut", "check_fresh", 0, Other("index is stale".into()), "3:Ting's answer cannot be used (index is stale). Run ccting sync /repo", ""),
        ("fault", "zut", "reach", 0, Other("boom".into()), "3:Ting failed: boom", ""),
    ] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.ting_fails = Some((method, index, error));
        let (report, result) = if level == "proven" {
            repo.proven("zut", None)
        } else {
            let (report, result) = repo.prove(level, None, false, false);
            (report, result.map(|_| ()))
        };
        let message = result.err().unwrap_or_default();
        if !message.starts_with(prefix) || !message.contains(token) || (name == "silent" && message.contains("building")) || !report.ran.is_empty() {
            failures.push(format!("{name}: {message}, ran {:?}", ran(&report)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn ting_incomplete_refused() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.notes = vec![cjin_ting::Note { kind: "cut-short".into(), detail: "every try saw a write".into() }];
    let (report, proved) = repo.prove("zut", None, false, false);
    let refused = proved.unwrap_err();
    assert!(refused.starts_with("3:Ting's answer cannot be used (cut-short: every try saw a write). Run ccting sync /repo"), "{refused}");
    assert!(report.ran.is_empty());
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
    assert_eq!(report.planned, [
        "zone:a zut: the tests in a/test_one.py (reached from the change)",
        "zone:a zut: not yet known: the change reaches a/src.py, declaring no level; a proof lists it first and refuses each \
         one the runner lists tests in until it declares its level.",
        "zone:a zit: the tests in a/test_two.py (reached from the change)",
    ]);
    assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), None);
}

#[test]
fn an_unchanged_pending_runs_again_only_for_protected_programs_alone() {
    use cjin_store::History;
    let test = id("a/test_one.py");
    let protected = format!("{test}: the tracer could not see /usr/bin/time (Protected). Its reads are unknown. Use a traceable copy of the program.");
    let mixed = format!("{protected} {test} left child processes running [12]. Stop and wait for every child before the test ends.");
    for (message, expected, exit, refusal) in [
        (protected.as_str(), vec![id("a/test_one.py")], 0, None),
        (mixed.as_str(), vec![], 3, Some(mixed.as_str())),
    ] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        repo.edit("a/data", "1");
        let inputs = [cjin_rows::Row::new(cjin_rows::WT, "a/data", "1")];
        repo.store.save_pending(&test, message, &inputs).unwrap();
        let (report, proved) = repo.prove("zut", None, false, false);
        proved.unwrap();
        assert_eq!(ran(&report), expected, "{message}");
        assert_eq!(report.exit, exit, "{message}");
        assert_eq!(report.refusal.as_deref(), refusal, "{message}");
    }
}

#[test]
fn a_refusal_holds_its_test_until_its_inputs_change() {
    use cjin_store::History;
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let inputs = [cjin_rows::Row::new(cjin_rows::WT, "a/data", "1")];
    repo.edit("a/data", "1");
    repo.store.save_pending(&id("a/test_one.py"), "a/data changed while it ran", &inputs).unwrap();
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert!(report.ran.is_empty(), "{}", report.text());
    assert_eq!(report.exit, 3);
    assert_eq!(report.refusal.as_deref(), Some("a/data changed while it ran"));
    repo.edit("a/data", "2");
    let (report, proved) = repo.prove("zut", None, false, false);
    proved.unwrap();
    assert_eq!(ran(&report), [id("a/test_one.py")]);
    assert_eq!(report.exit, 0);
}
