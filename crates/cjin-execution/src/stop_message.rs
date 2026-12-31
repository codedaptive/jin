use cjin_runner::StopKind;
use std::time::Duration;

pub fn stop_message(id: &str, ran: Duration, kind: StopKind) -> String {
    match kind {
        StopKind::Refused | StopKind::Ended | StopKind::PassedOver => cjin_runner::stop_text(kind, id),
        StopKind::Bound => cjin_runner::stopped_at_bound(id, ran),
    }
}
