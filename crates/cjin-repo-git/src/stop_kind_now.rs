use cjin_runner::StopKind;

pub(crate) fn stop_kind_now(stopped: bool, ended_by: Option<StopKind>) -> Option<StopKind> {
    stopped.then(|| ended_by.unwrap_or(StopKind::Ended))
}
