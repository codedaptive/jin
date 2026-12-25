use cjin_ting::{NotReady, NotYetWhy, NOT_ASKED_PAST_DEADLINE};

pub(crate) fn no_answer_state(state: &NotReady) -> bool {
    match state {
        NotReady::Silent(_) | NotReady::NotYet(NotYetWhy::Silent(_)) => true,
        NotReady::Failed(message) => message == NOT_ASKED_PAST_DEADLINE,
        _ => false,
    }
}
