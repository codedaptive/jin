use crate::{bounded_listing::bounded_listing, Refused};
use cjin_runner::{MetFault, StopKind};

impl Refused {
    pub(crate) fn record_stop(&mut self, source: String, stop: String, kind: StopKind, fault: Option<MetFault>) {
        self.met_faults.extend(fault);
        self.failed.push(source.clone());
        self.messages.push(format!("{source}: {}", bounded_listing(&stop)));
        self.whole.push(format!("{source}: {stop}"));
        self.stopped = Some((source, bounded_listing(&stop), kind));
        self.stopped_at = crate::work_stopped_at(true);
    }
}
