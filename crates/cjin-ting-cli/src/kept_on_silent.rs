use crate::no_answer_state::no_answer_state;
use cjin_ting::NotReady;

pub(crate) fn kept_on_silent(prior: Option<NotReady>, silent: NotReady) -> NotReady {
    prior.filter(|state| !no_answer_state(state)).unwrap_or(silent)
}
