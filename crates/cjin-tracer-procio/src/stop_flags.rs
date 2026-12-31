use procio::Outcome;

pub(super) fn stop_flags(outcome: &Outcome) -> (bool, bool) {
    match outcome {
        Outcome::Told => (true, false),
        Outcome::NotLaunched => (true, true),
        _ => (false, false),
    }
}
