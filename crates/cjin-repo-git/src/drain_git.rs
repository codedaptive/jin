pub(crate) fn drain_git(pipes: cjin_runner::Pipes) -> (Vec<u8>, Vec<u8>) {
    let cjin_runner::Drained { stdout, stderr, held, holders } = pipes.drain();
    if held {
        cjin_runner::held_open_by("git", &holders);
    }
    (stdout, stderr)
}
