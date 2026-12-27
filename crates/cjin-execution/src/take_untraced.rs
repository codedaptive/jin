pub fn take_untraced(unseen: &mut Vec<String>) -> Vec<(String, String)> {
    let mut causes: Vec<(String, String)> = Vec::new();
    unseen.retain(|entry| {
        let Some(reason) = cjin_tracer::tracer_cannot_start(entry) else { return true };
        let program = entry.rsplit_once(" (TracerCannotStart").map_or(entry.as_str(), |(program, _)| program);
        if !causes.iter().any(|(p, r)| p == program && r == reason) {
            causes.push((program.to_owned(), reason.to_owned()));
        }
        false
    });
    causes
}
