use crate::{bounded_listing::bounded_listing, Refused};

impl Refused {
    pub(crate) fn record_stop(&mut self, source: String, stop: String, fault: Option<cjin_runner::MetFault>) {
        self.met_faults.extend(fault);
        self.failed.push(source.clone());
        self.messages.push(format!("{source}: {}", bounded_listing(&stop)));
        self.whole.push(format!("{source}: {stop}"));
        self.stopped = Some((source, bounded_listing(&stop)));
    }
}
