use crate::prune_not_done_prefix::PRUNE_NOT_DONE;

pub fn prune_not_done(reason: &str) -> String {
    format!("{PRUNE_NOT_DONE}{reason}; what it did not remove waits for the next prune")
}
