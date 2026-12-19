use crate::told_to_stop::told_to_stop;
use cjin_ting::TingError;

pub(crate) fn refuse_after_stop(args: &[&str]) -> Result<(), TingError> {
    match cjin_runner::stop_requested() {
        true => Err(told_to_stop(args)),
        false => Ok(()),
    }
}
