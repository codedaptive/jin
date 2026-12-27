use cjin_runner::StopKind;

pub(crate) fn listing_stop(error: Option<(&str, Option<StopKind>)>) -> Option<(String, StopKind)> {
    match error {
        Some((m, Some(kind @ (StopKind::Refused | StopKind::Ended | StopKind::Bound)))) => Some((m.to_owned(), kind)),
        _ => None,
    }
}
