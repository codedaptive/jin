// codechi:test zut
use super::super::*;
use cjin_cases::TestKind;
use store_memory::Memory;

#[test]
fn untracked_runs_count_in_order_but_only_clean_runs_are_saved() {
    let [first, clean, last] = ["A", "B", "C"].map(|name| TestCase {
        id: format!("p:pair.py::{name}"), runner: "p".into(),
        kind: TestKind::Pytest { node: format!("pair.py::{name}") },
    });
    let db = Memory::default();
    let mut report = Report::default();
    let runs = [(&first, "pass"), (&clean, "pass"), (&last, "fail")]
        .into_iter().map(|(case, outcome)| Completed {
            case, why: &[], tests_left: vec![], run: TestRun {
                started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
                ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(), build_records: Default::default(),
                reason: None, input_gap: usize::from(case != &clean), outcome: outcome.into(),
                why: String::new(), output: String::new(), duration_ms: Some(1), file_duration_ms: None,
                leftovers: if case == &last { vec!["out.txt".into()] } else { vec![] },
                rows: vec![], group: None,
                untracked: if case == &clean { vec![] } else { vec!["a/new.rs".into()] }, fault: None,
            },
        }).collect();
    record(&Launch::default(), &db, &db, "host", &mut report, runs, &mut vec![], (&Latch::default(), &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed)),&|_| (".".to_string(), None));
    let saved = db.observations_of(&[first.id.clone(), clean.id.clone(), last.id.clone()]).unwrap();
    assert_eq!(saved.len(), 1);
    let ((test, _), history) = saved.iter().next().unwrap();
    let [cjin_store::Recorded::Read(newest)] = history.as_slice() else { panic!("{test}: expected one readable record, got {history:?}") };
    assert_eq!(test, &clean.id);
    assert!(!newest.id.is_empty());
    assert_eq!(report.ran.iter().map(|ran| {
        (&ran.case, ran.outcome.as_str(), ran.result_id.as_str())
    }).collect::<Vec<_>>(), [
        (&first, "pass", ""), (&clean, "pass", newest.id.as_str()), (&last, "fail", ""),
    ]);
    assert_eq!(report.findings.len(), 2);
    assert!(report.findings[1].starts_with(&last.id));
    assert!(report.findings[1].contains("out.txt"));
    assert!(report.findings[0].starts_with(&first.id));
    assert_eq!(report.findings[0].matches("a/new.rs").count(), 1);
    assert!(db.findings().unwrap().is_empty());
}
