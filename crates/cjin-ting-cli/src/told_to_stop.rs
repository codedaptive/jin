use cjin_ting::{StopKind, TingError};

pub(crate) fn told_to_stop(args: &[&str]) -> TingError {
    TingError::Stopped(StopKind::Told, format!(
        "ccting {} was ended because Jin was told to stop, with every process it started; nothing it printed was kept. \
         The same command runs it again.", args.join(" ")
    ))
}
