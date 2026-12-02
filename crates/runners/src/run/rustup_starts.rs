/// What a `rustup` at `run[at]` starts, read from `rustup run --help`:
/// `rustup run [OPTIONS] <TOOLCHAIN> <COMMAND>...`, whose one option is `--install` ("Install the requested
/// toolchain if needed"); the command word follows the toolchain (`rustup run --install nightly cargo build`).
/// None when the word after `rustup` is not `run`, at any other option (`-h`), when the toolchain or the command
/// word starts with `-` (the help does not say how one is read there), or when either is missing.
pub(crate) fn rustup_starts(run: &[String], at: usize) -> Option<usize> {
    if run.get(at + 1)? != "run" {
        return None;
    }
    let toolchain = if run.get(at + 2)? == "--install" { at + 3 } else { at + 2 };
    let command = toolchain + 1;
    let plain = |place: usize| run.get(place).is_some_and(|word| !word.starts_with('-'));
    (plain(toolchain) && plain(command)).then_some(command)
}
