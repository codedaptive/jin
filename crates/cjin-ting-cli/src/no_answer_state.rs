use cjin_ting::{NotReady, NotYetWhy};

pub(crate) fn no_answer_state(state: &NotReady) -> bool {
    matches!(state, NotReady::Silent(_) | NotReady::NotYet(NotYetWhy::Silent(_)) | NotReady::NotAsked)
}
