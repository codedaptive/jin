use cjin_ting::{NotReady, NotYetWhy};

pub(crate) fn kept_on_silent(prior: Option<NotReady>, silent: NotReady) -> NotReady {
    match prior {
        None | Some(NotReady::Silent(_) | NotReady::NotYet(NotYetWhy::Silent(_))) => silent,
        Some(state) => state,
    }
}
