// codechi:test zit
use crate::context::unresolved_tests::unresolved;
use crate::prove::{bound::Bound, ProveArgs};
use crate::store_call::StoreCall;
use ccsrv_db::OpenMode;
use cjin_procedure::Proved;
use cjin_report::Report;
use std::time::Instant;

#[test]
fn a_build_stop_whose_save_the_read_only_store_refuses_keeps_nothing_and_names_the_refusal() {
    let temp = tempfile::tempdir().unwrap();
    let ctx = unresolved(temp.path());
    drop(cjin_store_db::open_store(&ctx.state_folder, &ctx.name, &ctx.repo.id, OpenMode::Write).unwrap());
    let db = cjin_store_db::open_store(&ctx.state_folder, &ctx.name, &ctx.repo.id, OpenMode::ReadOnly).unwrap();
    let args = ProveArgs { plan: false, ..Default::default() };
    let bound = Bound::new(None, Instant::now()).with_stop(|| false);
    let mut report = Report::default();
    let call = StoreCall::new();

    let saved = super::finish_proof::finish_proof(
        &args, &bound, &mut report, &ctx, &db, &call,
        (Proved::default(), None, None, true),
    );

    assert_eq!(saved, Ok(false));
    assert_eq!(report.exit, 1);
    assert_eq!(report.findings, [
        "a write reached a store Jin opened read-only and the store refused it (save_findings).",
        "tool fault: internal; slower path: the tests run by their own tool, without Jin",
    ]);
    assert!(call.refusal().is_some());
}
