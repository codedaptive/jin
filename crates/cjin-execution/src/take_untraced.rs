pub fn take_untraced(unseen: &mut Vec<String>) -> Vec<(String, String)> {
    let mut causes: Vec<(String, String)> = Vec::new();
    unseen.retain(|entry| {
        let Some((program, reason)) = cjin_tracer::cannot_start_parts(entry) else { return true };
        if !causes.iter().any(|(p, r)| p == program && r == reason) {
            causes.push((program.to_owned(), reason.to_owned()));
        }
        false
    });
    causes
}
