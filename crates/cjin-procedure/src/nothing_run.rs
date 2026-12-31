use cjin_cases::STORE_NOT_READY_NOTHING_RUN;

pub(crate) fn nothing_run(reason: &str) -> String {
    format!("{STORE_NOT_READY_NOTHING_RUN}{reason}")
}
