use cjin_runner::StopKind;

pub(crate) fn listing_stop(source: &str, error: Option<(&str, Option<StopKind>)>, told: bool) -> Option<(String, StopKind)> {
    match error {
        Some((m, Some(kind @ (StopKind::Refused | StopKind::Ended)))) => Some((m.to_owned(), kind)),
        _ if told => Some((cjin_runner::told_to_stop(&format!("{source} listing")), StopKind::Ended)),
        Some((m, Some(StopKind::Bound))) => Some((m.to_owned(), StopKind::Bound)),
        _ => None,
    }
}
