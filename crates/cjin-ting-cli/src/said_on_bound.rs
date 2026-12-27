use cjin_ting::{NotReady, StopKind};

pub(crate) fn said_on_bound(state: NotReady, said: Option<String>) -> NotReady {
    match state {
        NotReady::Stopped(StopKind::Bound, text, None) => NotReady::Stopped(StopKind::Bound, text, said),
        other => other,
    }
}
