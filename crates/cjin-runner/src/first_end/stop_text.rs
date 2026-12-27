use crate::StopKind;

pub fn stop_text(kind: StopKind, what: &str) -> String {
    match kind {
        StopKind::Bound => format!("{what} {}, with every process it started. Give a larger --within, or none.", crate::BOUND_STOP),
        StopKind::Refused => crate::refused_by_stop(what),
        StopKind::Ended => crate::told_to_stop(what),
        StopKind::PassedOver => cjin_cases::PASSED_OVER.to_owned(),
    }
}
