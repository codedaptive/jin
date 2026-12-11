use std::collections::BTreeMap;
use std::path::Path;

use super::run_plan_for::run_plan_for;
use crate::args::RunArgs;
use crate::record::adhoc_check;
use checks::{Check, CheckIndex};
use receipts::{
    CheckPart, CodePart, Dispute, FailingTest, LogPart, Narrowing, Outcome, Receipt, RunScope, TestsPart, TimePart,
};
use runners::CoveredCode;

#[allow(clippy::needless_update)]
fn receipt(id: &str, failing: &[&str]) -> Receipt {
    let failure = |name: &&str| FailingTest { name: name.to_string(), place: String::new(), message: String::new() };
    Receipt {
        id: id.into(),
        check: CheckPart {
            id: "demo".into(),
            kind: "test".into(),
            level: None,
            definition: Default::default(),
            definition_hash: "d1".into(),
        },
        code: CodePart {
            before: "c0de".into(),
            after: "c0de".into(),
            cover: "whole".into(),
            paths: Vec::new(),
            files: BTreeMap::new(),
            commit: None,
            clean: None,
            sealed: false,
            ..Default::default()
        },
        platform: "macos-aarch64".into(),
        tools: BTreeMap::new(),
        machine: "m1".into(),
        outcome: Outcome { verdict: receipts::Verdict::Proven, reason: String::new(), exit_code: None },
        tests: TestsPart {
            passed: 0,
            failed: 0,
            skipped: 0,
            failures: failing.iter().map(failure).collect(),
            list: format!("list-{id}"),
            earlier_list: None,
            missing: Vec::new(),
        },
        selection: "all".into(),
        time: TimePart {
            started_ms: 100,
            wall_seconds: 1.0,
            cpu_seconds: 1.0,
            build_seconds: None,
            load: None,
            ..Default::default()
        },
        log: LogPart { chars: 0, hash: "00".into() },
        ..Default::default()
    }
}

// A row: its name, the options, whether it is local, the latest receipt and the dispute,
// then the plan's names, scope, last list and replaced ids.
type Row<'a> = (&'a str, &'a RunArgs, bool, Option<&'a Receipt>, Option<Dispute>, Plan<'a>);
type Plan<'a> = (&'a [&'a str], RunScope, Option<&'a str>, &'a [&'a str]);

#[test]
fn run_plan_for_runs_the_failing_tests_or_the_whole_check() {
    let check = Check { id: "demo".into(), ..adhoc_check(&["true".to_string()]) };
    let failing = receipt("r1", &["t_a", "t_b"]);
    let dispute = Dispute { receipts: vec![receipt("d1", &[]), receipt("d2", &["t_a"])] };
    let failed = RunArgs { failed: true, ..RunArgs::default() };
    let plain = RunArgs::default();
    let rows: Vec<Row> = vec![
        ("--failed runs the latest receipt's failing tests", &failed, false, Some(&failing), None,
            (&["t_a", "t_b"], RunScope::Failed, Some("list-r1"), &[])),
        ("a declared check runs whole, settles the dispute and compares with the latest list",
            &plain, false, Some(&failing), Some(dispute),
            (&[], RunScope::Whole, Some("list-r1"), &["d1", "d2"])),
        ("a local run has no check file", &plain, true, None, None, (&[], RunScope::NoCheckFile, None, &[])),
    ];
    let top = Path::new("/top");
    for (name, args, local, latest, dispute, (names, scope, plan_list, settles)) in rows {
        let covered = CoveredCode { entries: Vec::new(), hash: "c0de".into() };
        let narrowing = Narrowing::default();
        let index = CheckIndex::new(&[]);
        let given = BTreeMap::from([("A".to_string(), Some("1".to_string())), ("B".to_string(), None)]);
        let plan = run_plan_for(&check, &index, top, covered, None, latest, dispute, args, local, &narrowing, given)
            .unwrap_or_else(|reason| panic!("{name}: {reason}"));
        assert_eq!(plan.names, names, "{name}");
        assert_eq!(plan.scope, scope, "{name}");
        assert_eq!(plan.last_list.as_deref(), plan_list, "{name}");
        assert_eq!(plan.settles, settles, "{name}");
        assert_eq!(
            plan.caller_env,
            BTreeMap::from([("A".to_string(), Some("1".to_string())), ("B".to_string(), None)]),
            "{name}"
        );
    }
    let spaced = Check { id: "a b".into(), ..adhoc_check(&["true".to_string()]) };
    let (narrowing, index) = (Narrowing::default(), CheckIndex::new(&[]));
    let covered = CoveredCode { entries: Vec::new(), hash: "c0de".into() };
    let none =
        run_plan_for(&spaced, &index, top, covered, None, None, None, &failed, false, &narrowing, BTreeMap::new());
    assert_eq!(none.err().as_deref(), Some("no failing tests on record: ccjin run 'a b'"));
    let adhoc = adhoc_check(&["sh".to_string(), "-c".to_string(), "echo hi".to_string()]);
    let covered = CoveredCode { entries: Vec::new(), hash: "c0de".into() };
    let none =
        run_plan_for(&adhoc, &index, top, covered, None, None, None, &failed, true, &narrowing, BTreeMap::new());
    assert_eq!(none.err().as_deref(), Some("no failing tests on record: ccjin run -- sh -c 'echo hi'"));
}
