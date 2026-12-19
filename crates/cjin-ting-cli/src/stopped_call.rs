use cjin_ting::TingError;

pub(crate) fn stopped_call(args: &[&str]) -> TingError {
    crate::watched_syncs::watched_syncs().ended_on_stop += 1;
    crate::told_to_stop::told_to_stop(args)
}
