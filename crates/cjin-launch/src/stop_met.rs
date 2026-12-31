use cjin_runner::{RunFault, StopKind};
use std::sync::Mutex;

#[derive(Default)]
pub(super) struct StopMet(Mutex<Option<(StopKind, Option<String>)>>);

impl StopMet {
    pub(super) fn record(&self, end: StopKind, message: Option<&str>) {
        let mut met = self.0.lock().unwrap_or_else(|error| error.into_inner());
        if met.is_none() || (end != StopKind::PassedOver && matches!(*met, Some((StopKind::PassedOver, _)))) {
            *met = Some((end, message.map(str::to_owned)));
        }
    }

    pub(super) fn kind(&self) -> Option<StopKind> {
        self.0.lock().unwrap_or_else(|error| error.into_inner()).as_ref().map(|stop| stop.0)
    }

    pub(super) fn fault(&self, kind: StopKind) -> RunFault {
        let mut met = self.0.lock().unwrap_or_else(|error| error.into_inner());
        let message = met.take().and_then(|stop| stop.1).unwrap_or_else(|| match kind {
            StopKind::Refused => cjin_runner::refused_by_stop("the next test run"),
            StopKind::Ended => cjin_runner::told_to_stop("the test run"),
            StopKind::Bound => "the bound passed before the next test run could start".into(),
            StopKind::PassedOver => cjin_cases::PASSED_OVER.into(),
        });
        RunFault::Stopped(kind, message)
    }
}
