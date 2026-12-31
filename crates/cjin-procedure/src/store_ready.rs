use crate::nothing_run::nothing_run;
use cjin_discovery::MissingStore;

pub(crate) fn store_ready(missing: &MissingStore) -> Result<(), String> {
    match missing.unusable_reason() {
        Some(reason) => Err(cjin_cases::ToolFault::store_not_ready().error(&nothing_run(&reason))),
        None => Ok(()),
    }
}
