use crate::launch_end::LaunchEnd::{self, PassedOver, Stopped};
use cjin_runner::{RunFault, StopKind};
use std::sync::Mutex;

#[derive(Default)]
pub(super) struct StopMet(Mutex<Option<(LaunchEnd, Option<String>)>>);

impl StopMet {
    pub(super) fn record(&self, end: LaunchEnd, message: Option<&str>) {
        let mut met = self.0.lock().unwrap_or_else(|error| error.into_inner());
        if matches!((met.as_ref(), end), (None, _) | (Some((PassedOver, _)), Stopped(_))) {
            *met = Some((end, message.map(str::to_owned)));
        }
    }

    pub(super) fn kind(&self) -> Option<LaunchEnd> {
        self.0.lock().unwrap_or_else(|error| error.into_inner()).as_ref().map(|stop| stop.0)
    }

    pub(super) fn fault(&self, end: LaunchEnd) -> RunFault {
        let mut met = self.0.lock().unwrap_or_else(|error| error.into_inner());
        let message = met.take().and_then(|stop| stop.1).unwrap_or_else(|| match end {
            Stopped(StopKind::Refused) => cjin_runner::refused_by_stop("the next test run"),
            Stopped(StopKind::Ended) => cjin_runner::told_to_stop("the test run"),
            Stopped(StopKind::Bound) => "the bound passed before the next test run could start".into(),
            PassedOver => "the time left did not fit the tests left".into(),
        });
        let kind = match end {
            Stopped(kind) => kind,
            PassedOver => StopKind::Bound,
        };
        RunFault::Stopped(kind, message)
    }
}
