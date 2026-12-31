use crate::preview::preview;
use cjin_ting::NotReady;

pub(crate) fn unknown_form(stdout: &str) -> NotReady {
    NotReady::Incomplete(format!("ccting status gave a state Jin does not know: {}", preview(stdout)))
}
