// codechi:test zut
use crate::context::unresolved_tests::unresolved;
use crate::prove::{bound::Bound, ProveArgs};
use crate::store_call::StoreCall;
use cjin_procedure::Proved;
use cjin_report::Report;
use cjin_store::{Faults, History};
use std::time::Instant;
use store_memory::Memory;

#[test]
fn finish_proof() {
    let temp = tempfile::tempdir().unwrap();
    let args = ProveArgs { plan: true, ..Default::default() };
    for (case, build_stop, exit) in [("a build failure stop", true, 1), ("no stop", false, 5)] {
        let bound = Bound::new(None, Instant::now()).with_stop(|| true);
        let mut report = Report::default();
        let proved = Proved { launched: 1, stopped: 1, ..Default::default() };
        let saved = super::finish_proof(
            &args, &bound, &mut report, &unresolved(temp.path()), &Memory::default(), &StoreCall::new(),
            (proved, None, None, build_stop),
        );
        assert_eq!(saved, Ok(false), "{case}");
        assert_eq!(report.exit, exit, "{case}");
        assert_eq!(
            report.findings,
            ["cjin was told to stop: it ended 1 run and launched nothing more; what finished is saved."],
            "{case}"
        );
    }
}

#[test]
fn a_build_stop_names_a_repeated_fault_once() {
    let temp = tempfile::tempdir().unwrap();
    let args = ProveArgs { plan: false, ..Default::default() };
    let bound = Bound::new(None, Instant::now()).with_stop(|| false);
    let db = Memory::default();
    let faults = Faults::from([("t".into(), "m".into())]);
    db.update_faults(&[], &faults).unwrap();
    let mut report = Report::default();
    let saved = super::finish_proof(
        &args, &bound, &mut report, &unresolved(temp.path()), &db, &StoreCall::new(),
        (Proved { faults, ..Default::default() }, None, None, true),
    );
    let repeated = "t gave the same fault on two consecutive attempts. m";
    assert_eq!(saved, Ok(true));
    assert_eq!(report.exit, 1);
    assert_eq!(report.findings, [repeated]);
    assert_eq!(db.findings().unwrap(), [("repeated fault".to_string(), repeated.to_string())]);
}
