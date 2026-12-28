use crate::store_call::StoreCall;
use cjin_procedure::Proved;
use cjin_report::Report;
use cjin_runner::RunFault;
use cjin_store::History;

pub(super) fn carry(
    proved: &mut Proved,
    attempted: Proved,
    ended: Result<(), RunFault>,
    skip_repeats: bool,
    db: &dyn History,
    call: &StoreCall,
    report: &mut Report,
) -> Result<Proved, RunFault> {
    proved.launched += attempted.launched;
    proved.stopped += attempted.stopped;
    proved.listings_saved += attempted.listings_saved;
    proved.faults = attempted.faults;
    if ended.is_err() && !skip_repeats && !call.unusable() {
        let repeated = call.or_missing(|| super::finish::repeats(db, &proved.faults, report));
        super::late_fault::late_fault(repeated.map_err(RunFault::Failed), report);
    }
    ended.map(|()| Proved {
        launched: proved.launched, stopped: proved.stopped, listings_saved: proved.listings_saved, faults: proved.faults.clone(),
    })
}
