// codechi:test zut
use crate::context::unresolved_tests::unresolved;
use crate::prove::{bound::Bound, ProveArgs};
use crate::store_call::StoreCall;
use cjin_procedure::Proved;
use cjin_report::Report;
use std::time::Instant;
use store_memory::Memory;

#[test]
fn finish_proof() {
    let temp = tempfile::tempdir().unwrap();
    let args = ProveArgs { plan: true, ..Default::default() };
    for (case, stop, exit) in [("a build failure stop", true, 1), ("no stop", false, 5)] {
        let bound = Bound::new(None, Instant::now()).with_stop(|| true);
        let mut report = Report::default();
        let proved = Proved { launched: 1, stopped: 1, ..Default::default() };
        let saved = super::finish_proof(
            &args, &bound, &mut report, &unresolved(temp.path()), &Memory::default(), &StoreCall::new(),
            (proved, None, None, stop),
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
