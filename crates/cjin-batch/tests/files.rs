//! The worker queue must isolate incomplete launches and keep record batches on file boundaries.
use cjin_batch::Batch;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Report;
use cjin_runner::{RunError, TestRun};
use std::sync::Mutex;
use store_memory::Memory;

fn case(file: &str, index: usize) -> (TestCase, Vec<String>) {
    let node = format!("{file}::test_{index}");
    (TestCase { id: format!("p:{node}"), runner: "p".into(), kind: TestKind::Pytest { node } }, vec![])
}

#[test]
fn a_file_crossing_the_recording_limit_stays_whole() {
    let mut cases: Vec<_> = (0..61).map(|n| case("wide.py", n)).collect();
    cases.insert(1, case("other.py", 1));
    let mut times = vec![1; 62];
    times[1] = 5;
    let batch = Batch::default();
    assert_eq!(batch.recording_prefix(&mut cases, &mut times, 1), 61);
    assert_eq!(cases[61].0.file(), "other.py");
    assert_eq!(times[61], 5);
}

#[test]
fn configured_cases_and_incomplete_file_reports_use_individual_launches() {
    let mut batch = Batch::default();
    batch.per_case.insert("solo.py".into());
    let units = [case("pair.py", 1), case("pair.py", 2), case("solo.py", 1), case("solo.py", 2)];
    let mut report = Report::default();
    let calls = Mutex::new(Vec::new());
    batch.run(&Memory::default(), "test", &units, &mut report, 1, || true, |group| {
        calls.lock().unwrap().push(group.len());
        if group.len() > 1 { return Err(RunError::unknown(&group[0].id)); }
        Ok(vec![passed()])
    }).unwrap();
    assert_eq!(calls.into_inner().unwrap(), [2, 1, 1, 1, 1]);
    assert_eq!(report.ran.len(), 4);
}

fn passed() -> TestRun {
    TestRun {
        input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        imports: vec![], leftovers: vec![], duration_ms: 1, rows: vec![], group: None,
    }
}

#[test]
fn wall_during_a_retry_keeps_a_later_completed_file_with_its_own_id() {
    let cases = [case("a.py", 1), case("a.py", 2), case("b.py", 1)];
    let mut report = Report::default();
    let mut permits = 3;
    let both = std::sync::Barrier::new(2);
    Batch::default().run(&Memory::default(), "host", &cases, &mut report, 2, || {
        permits -= 1;
        permits >= 0
    }, |group| {
        if group.len() == 2 {
            both.wait();
            return Err(RunError::unknown(&group[0].id));
        }
        if group[0].file() == "b.py" { both.wait(); }
        Ok(vec![passed()])
    }).unwrap();
    assert_eq!(report.ran.iter().map(|r| &r.case.id).collect::<Vec<_>>(), [&cases[0].0.id, &cases[2].0.id]);
    assert_eq!(report.pending, [cases[1].clone()]);
}

#[test]
fn an_edit_in_a_file_holds_only_its_reader_and_the_batch_continues() {
    use cjin_rows::{Row, WT};
    use cjin_store::{History, Observations};

    let cases = [case("pair.py", 1), case("pair.py", 2), case("later.py", 1)];
    let reader = &cases[0].0;
    let inputs = vec![Row::new(WT, "input", "after")];
    let db = Memory::default();
    let mut report = Report::default();
    let mut batch = Batch::default();
    let calls = Mutex::new(Vec::new());
    batch.run(&db, "host", &cases, &mut report, 1, || true, |unit| {
        calls.lock().unwrap().push(unit.len());
        if unit.contains(&reader) {
            return Err(RunError::Pending {
                message: "edited".into(), fault: None, tracer_fault: false, tree_changed: true,
                retry_on_change: Some(inputs.clone()),
            });
        }
        Ok(vec![passed()])
    }).unwrap();

    assert_eq!(calls.into_inner().unwrap(), [2, 1, 1, 1]);
    assert_eq!(batch.refused, 1);
    assert_eq!(report.pending, [(reader.clone(), vec!["edited".into()])]);
    assert_eq!(db.pending_tests().unwrap()[&reader.id], ("edited".into(), inputs));
    assert_eq!(report.ran.iter().map(|r| &r.case.id).collect::<Vec<_>>(), [&cases[1].0.id, &cases[2].0.id]);
    assert_eq!(db.all_observations().unwrap().len(), 2);
}
