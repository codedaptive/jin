pub(crate) fn note_held(swift: &str, exited: bool, drained: &cjin_runner::Drained) {
    if drained.held && exited {
        cjin_runner::held_open_by(swift, &drained.holders);
    }
}
