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
