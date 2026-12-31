use cjin_runner::RunFault;

pub(super) fn listing_stop(refused: &cjin_discovery::Refused, pruned: Option<RunFault>) -> Option<RunFault> {
    if refused.fatal.as_ref().is_some_and(|fatal| fatal.starts_with("1:")) {
        return None;
    }
    refused.stopped.as_ref().map(|(_, text, kind)| RunFault::Stopped(*kind, text.clone())).or(pruned)
}
