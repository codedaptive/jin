use cjin_cases::{TestCase, TestKind};
use cjin_plan::{answer_of, plan};
use cjin_rows::{Row, DECL, WT};
use cjin_store::{Observation, Observations, SavedRun};
use store_memory::Memory;

fn case() -> TestCase {
    TestCase {
        id: "p:a".into(),
        runner: "p".into(),
        kind: TestKind::Pytest { node: "a".into() },
    }
}
fn save(db: &Memory, key: &str, rows: &[Row], outcome: &str) {
    db.save_run(&SavedRun {
        test: "p:a",
        key,
        rows,
        duration_ms: 31,
        platform: "p",
        outcome,
        output: "",
        caller: "test",
        imports: &[],
        group: None,
    })
    .unwrap();
}
#[test]
fn disputes_and_outcome_precedence() {
    let p = Observation {
        id: "1".into(),
        outcome: "pass".into(),
    };
    let f = Observation {
        id: "2".into(),
        outcome: "fail".into(),
    };
    let e = Observation {
        id: "3".into(),
        outcome: "error".into(),
    };
    assert!(answer_of(&[]).is_none());
    for bad in [&f, &e] {
        let a = answer_of(&[&p, bad]).unwrap();
        assert_eq!(a.result_id, bad.id);
        assert_eq!(a.outcome, "disputed");
        assert_eq!(answer_of(&[bad, &p]).unwrap().result_id, bad.id);
    }
    assert_eq!(answer_of(&[&e, &f]).unwrap().outcome, "fail");
    assert_eq!(answer_of(&[&e]).unwrap().outcome, "error");
    assert_eq!(answer_of(&[&p]).unwrap().outcome, "pass");
}
#[test]
fn new_and_changed_tests_keep_reasons_and_estimates() {
    let db = Memory::default();
    let fresh = plan(&|_| "x".into(), &db, vec![case()]).unwrap();
    assert_eq!(fresh.estimate_ms, [1000]);
    assert_eq!(fresh.to_run[0].1, ["new test"]);
    assert!(!fresh.environment_only);
    save(&db, "k", &[Row::new(DECL, "rustc", "old")], "pass");
    let changed = plan(&|_| "new".into(), &db, vec![case()]).unwrap();
    assert!(changed.environment_only);
    assert_eq!(changed.to_run[0].1, ["rustc"]);
    assert_eq!(changed.estimate_ms, [31]);
}
#[test]
fn only_matching_keys_can_dispute() {
    let db = Memory::default();
    save(&db, "k", &[Row::new(WT, "a", "1")], "pass");
    save(&db, "l", &[Row::new(WT, "b", "1")], "fail");
    let one = plan(&|r| if r.name == "a" { "1".into() } else { "2".into() }, &db, vec![case()]).unwrap();
    assert_eq!(one.answered[0].1.outcome, "pass");
    let both = plan(&|_| "1".into(), &db, vec![case()]).unwrap();
    assert_eq!(both.answered[0].1.outcome, "disputed");
    assert!(both.to_run.is_empty());
    assert!(!both.environment_only);
}

#[test]
fn recheck_refreshes_disputes_and_rejects_edited_inputs() {
    let db = Memory::default();
    let rows = [Row::new(WT, "file", "1")];
    save(&db, "key", &rows, "pass");
    let current = |r: &Row| r.hash.clone();
    let mut report = cjin_report::Report {
        answered: plan(&current, &db, vec![case()]).unwrap().answered,
        ..Default::default()
    };
    save(&db, "key", &rows, "fail");
    cjin_plan::recheck_answers(&current, &db, &mut report).unwrap();
    assert_eq!(report.answered[0].1.outcome, "disputed");
    let changed = |_: &Row| "2".to_string();
    cjin_plan::recheck_answers(&changed, &db, &mut report).unwrap();
    let reason = "file changed while p:a ran. Prove again when nothing is editing the tree.";
    assert_eq!(report.refusal.as_deref(), Some(reason));
    assert!(report.answered.is_empty());
    assert_eq!(report.remaining, 1);
    assert_eq!(report.pending[0].1, [reason]);
    assert_eq!(plan(&changed, &db, vec![case()]).unwrap().held, report.pending);
    assert_eq!(plan(&|_| "3".into(), &db, vec![case()]).unwrap().to_run.len(), 1);
}

#[test]
fn environment_refusal_names_the_row_values_and_fix() {
    let db = Memory::default();
    save(&db, "key", &[Row::new(DECL, "pytest", "8")], "pass");
    let changed = plan(&|_| "9".into(), &db, vec![case()]).unwrap();
    assert_eq!(
        changed.environment_refusal().unwrap(),
        r#"pytest changed from 8 to 9; 1 units need a run. cjin prove --tool-changed --because "<reason>""#
    );
    assert_eq!(plan(&|_| "8".into(), &db, vec![case()]).unwrap().environment_refusal(), None);
}

#[test]
fn recurring_refusals_have_no_estimate_until_the_reason_or_an_input_changes() {
    use cjin_store::History;
    let db = Memory::default();
    let inputs = [Row::new(WT, "a", "code"), Row::new(WT, "data", "after")];
    db.save_pending("p:a", "edited data", &inputs).unwrap();
    let same = plan(&|r| r.hash.clone(), &db, vec![case()]).unwrap();
    assert_eq!(same.held[0].1, ["edited data"]);
    assert!(same.estimate_ms.is_empty() && same.answered.is_empty() && same.to_run.is_empty());
    for name in ["a", "data"] {
        let next = plan(&|r| if r.name == name { "new".into() } else { r.hash.clone() }, &db, vec![case()]).unwrap();
        assert_eq!(next.retired, ["p:a"]);
        assert_eq!(next.to_run[0].0, case());
    }
}

#[test]
fn only_the_old_unavailable_login_helper_becomes_runnable_again() {
    use cjin_store::History;
    let db = Memory::default();
    for (program, retry) in [
        ("/usr/libexec/path_helper", true),
        ("/usr/libexec/path_helper (cannot prepare traced copy: signing failed)", false),
        ("/usr/sbin/lsof", false),
    ] {
        let reason = format!("p:a: the tracer could not see {program} (Protected). Its reads are unknown.");
        db.save_pending("p:a", &reason, &[Row::new(WT, "a", "code")]).unwrap();
        let next = plan(&|r| r.hash.clone(), &db, vec![case()]).unwrap();
        assert_eq!(!next.to_run.is_empty(), retry);
        assert_eq!(!next.retired.is_empty(), retry);
        assert_eq!(next.held.is_empty(), retry);
    }
}
