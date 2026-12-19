#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopKind {
    Refused,
    Ended,
}

pub fn stop_kind(message: &str) -> Option<StopKind> {
    if !crate::ended_by_stop(message) {
        return None;
    }
    if message.contains(&crate::refused_by_stop("")) {
        return Some(StopKind::Refused);
    }
    Some(StopKind::Ended)
}
