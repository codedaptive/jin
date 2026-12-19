use crate::watched_syncs::watched_syncs;

pub(crate) fn join_syncs() {
    if !cjin_runner::stop_requested() {
        return;
    }
    let handles = std::mem::take(&mut watched_syncs().handles);
    let ended = handles.into_iter().map(|handle| handle.join()).filter(|result| matches!(result, Ok(true))).count();
    watched_syncs().ended_on_stop += ended;
}
