pub fn take_untraced(unseen: &mut Vec<String>) -> Option<String> {
    let mut first = None;
    unseen.retain(|entry| {
        let Some(reason) = cjin_tracer::tracer_cannot_start(entry) else { return true };
        first.get_or_insert_with(|| reason.to_owned());
        false
    });
    first
}
