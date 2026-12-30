use super::attach_build_records;
use cjin_runner::{BuildRecords, Ending, RunError, TestRun};
use std::time::{Instant, SystemTime};

#[test]
fn first_clean_member_alone_gets_the_prebuild_before_the_runtime_rebuild() {
    let earlier = BuildRecords {
        reads: vec![("pre".into(), "artifact".into(), vec![])], writes: vec![("pre".into(), vec!["out".into()])],
    };
    let runtime = BuildRecords {
        reads: vec![("runtime".into(), "bin".into(), vec![])], writes: vec![("runtime".into(), vec![])],
    };
    let clock = Instant::now();
    let run = TestRun {
        started: SystemTime::UNIX_EPOCH, started_monotonic: clock,
        ended_at: SystemTime::UNIX_EPOCH, ended_monotonic: clock,
        evidence: Default::default(), leftovers: vec![], input_gap: 0, outcome: "fail".into(), reason: None,
        fault: None, why: String::new(), output: String::new(), duration_ms: None, file_duration_ms: None,
        rows: vec![], group: None, untracked: vec![], build_records: BuildRecords::default(),
    };
    let excluded = TestRun { untracked: vec!["untracked.rs".into()], ..run.clone() };
    let complete = attach_build_records(Ok(vec![excluded.clone(), run.clone(), run.clone()]), earlier.clone(), runtime.clone()).unwrap();
    let partial = RunError::from(Ending::Partial).with_kept(vec![None, Some(excluded.clone()), Some(run.clone()), Some(run.clone())]);
    let partial = attach_build_records(Err(partial), earlier.clone(), runtime.clone()).unwrap_err();
    assert_eq!(partial.kept[0], None);
    for kept in [&complete[1], partial.kept[2].as_ref().unwrap()] {
        assert_eq!(kept.build_records, BuildRecords {
            reads: vec![("pre".into(), "artifact".into(), vec![]), ("runtime".into(), "bin".into(), vec![])],
            writes: vec![("pre".into(), vec!["out".into()]), ("runtime".into(), vec![])],
        });
    }
    assert_eq!(complete[0], excluded);
    assert_eq!(complete[2], run);
    assert_eq!(partial.kept[1].as_ref(), Some(&excluded));
    assert_eq!(partial.kept[3].as_ref(), Some(&run));
    let unkept = RunError::from(Ending::Partial).with_kept(vec![None, Some(excluded)]);
    assert_eq!(attach_build_records(Err(unkept.clone()), earlier, runtime), Err(unkept));
}
