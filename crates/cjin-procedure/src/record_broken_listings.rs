pub(crate) fn record_broken_listings(refused: &mut cjin_discovery::Refused) {
    for source in &refused.tracer_faulted {
        let prefix = format!("{source}: ");
        let reasons = refused.pending.iter_mut().flat_map(|(_, reasons)| reasons);
        for message in refused.messages.iter_mut().chain(reasons) {
            if let Some(rest) = message.strip_prefix(&prefix) {
                *message = format!("{prefix}{}", cjin_report::bound_message(rest));
            }
        }
    }
}
