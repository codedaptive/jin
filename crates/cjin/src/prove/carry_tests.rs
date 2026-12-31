// codechi:test zut
use crate::store_call::StoreCall;
use cjin_procedure::Proved;
use cjin_report::Report;
use cjin_runner::{RunFault::{Failed, Stopped}, StopKind::Bound};
use cjin_store::{Faults, History};
use store_memory::Memory;

#[test]
fn carry() {
    for (ended, skip, expected, findings) in [
        (Err(Failed("4:x".into())), false, Err(Failed("4:x".into())), vec!["t gave the same fault on two consecutive attempts. m"]),
        (Err(Failed("4:x".into())), true, Err(Failed("4:x".into())), vec![]),
        (Err(Stopped(Bound, "cut".into())), false, Err(Stopped(Bound, "cut".into())), vec!["t gave the same fault on two consecutive attempts. m"]),
        (Ok(()), false, Ok((3, 1)), vec![]),
    ] {
        let db = Memory::default();
        let mut report = Report::default();
        let mut proved = Proved {
            launched: 1, stopped: 0, listings_saved: 1, faults: Faults::from([("other".into(), "different".into())]),
        };
        let attempted = Proved {
            launched: 2, stopped: 1, listings_saved: 2, faults: Faults::from([("t".into(), "m".into())]),
        };
        db.update_faults(&[], &attempted.faults).unwrap();
        let result = super::carry::carry(&mut proved, attempted, ended, skip, &db, &StoreCall::new(), &mut report);
        let result = result.map(|given| {
            assert_eq!(given.faults, Faults::from([("t".into(), "m".into())]), "skip={skip}");
            assert_eq!(given.listings_saved, 3, "skip={skip}");
            (given.launched, given.stopped)
        });
        assert_eq!(result, expected, "skip={skip}");
        assert_eq!((proved.launched, proved.stopped), (3, 1), "{expected:?} skip={skip}");
        assert_eq!(proved.listings_saved, 3, "{expected:?} skip={skip}");
        assert_eq!(proved.faults, Faults::from([("t".into(), "m".into())]), "{expected:?} skip={skip}");
        assert_eq!(report.findings, findings, "{expected:?} skip={skip}");
    }
}

#[test]
fn carry_already_unusable_does_not_write_repeats() {
    let call = StoreCall::saying(|_| {});
    call.missing("earlier");
    let mut report = Report::default();
    let mut proved = Proved::default();
    let attempted = Proved { faults: Faults::from([("t".into(), "m".into())]), ..Proved::default() };
    let result = super::carry::carry(&mut proved, attempted, Err(Failed("4:x".into())), false, &Refusing, &call, &mut report);
    assert_eq!(result.map(|_| ()), Err(Failed("4:x".into())));
    assert!(report.late_faults.is_empty());
    assert!(report.findings.is_empty());
}

struct Refusing;

impl History for Refusing {
    fn update_faults(&self, _: &[&str], _: &Faults) -> Result<Faults, String> {
        Err("4:database error: lost\ntool fault: store-not-ready; slower path: retry".into())
    }
    fn pending_of(&self, _: &[String]) -> Result<cjin_store::PendingTests, String> { unreachable!() }
    fn save_pending(&self, _: &str, _: &str, _: &[cjin_rows::Row]) -> Result<(), String> { unreachable!() }
    fn clear_pending(&self, _: &[&str]) -> Result<(), String> { unreachable!() }
    fn save_findings(&self, _: &[cjin_store::Finding]) -> Result<(), String> { unreachable!() }
    fn save_invocation(&self, _: &cjin_store::Invocation) -> Result<(), String> { unreachable!() }
    fn findings(&self) -> Result<Vec<(String, String)>, String> { unreachable!() }
    fn start_call(&self, _: &cjin_store::CallStart) -> Result<(), String> { unreachable!() }
    fn close_call(&self, _: Option<&cjin_store::Holder>) -> Result<(), String> { unreachable!() }
    fn hold_answered(&self, _: &[String], _: &[String], _: &[(String, String)]) -> Result<(), String> { unreachable!() }
    fn prune(&self, _: &cjin_store::Prune) -> Result<(), String> { unreachable!() }
    fn prune_all(&self, _: &cjin_store::Prune) -> Result<cjin_store::Pruned, String> { unreachable!() }
    fn read_budget_passed(&self) -> bool { unreachable!() }
    fn read_window(&self, _: std::time::Duration) -> bool { unreachable!() }
    fn prune_after_stop(&self, _: &cjin_store::Prune) -> Result<(), String> { unreachable!() }
    fn unclosed_calls(&self) -> Result<Vec<cjin_store::OpenCall>, String> { unreachable!() }
    fn unread_calls(&self) -> Vec<cjin_store::Unread> { unreachable!() }
}

#[test]
fn carry_keeps_the_ending_and_names_a_failed_repeats_save_late() {
    let told = "Jin was told to stop.";
    for ended in [Err(Stopped(cjin_runner::StopKind::Ended, told.into())), Err(Failed("4:x".into()))] {
        let mut report = Report::default();
        let mut proved = Proved::default();
        let attempted = Proved { faults: Faults::from([("t".into(), "m".into())]), ..Proved::default() };
        let result = super::carry::carry(&mut proved, attempted, ended.clone(), false, &Refusing, &StoreCall::new(), &mut report);
        assert_eq!(result.map(|_| ()), ended, "{ended:?}");
        let late: Vec<_> = report.late_faults.iter().map(|late| late.fault.reason.as_str()).collect();
        assert_eq!(late, vec!["store-not-ready"], "{ended:?}");
        assert_eq!(report.findings, vec!["database error: lost"], "{ended:?}");
    }
}
