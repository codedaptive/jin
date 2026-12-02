/// xcrun's options that take no value and leave it in run mode, from `man xcrun`: `-v/--verbose`, `-n/--no-cache`,
/// `-k/--kill-cache`, `-l/--log`, and `-r/--run` ("This is the default mode").
const FLAGS: &[&str] =
    &["-v", "--verbose", "-n", "--no-cache", "-k", "--kill-cache", "-l", "--log", "-r", "--run"];
/// xcrun's options that take the next word as their value: `--sdk <SDK name>` and `--toolchain`.
const VALUED: &[&str] = &["--sdk", "--toolchain"];

/// What an `xcrun` at `run[at]` starts, read from `man xcrun`: `xcrun [--sdk <SDK name>] <tool name> ... tool
/// arguments ...`, "the name of a tool is required and the tool will be executed with the provided arguments". The
/// listed options are skipped, `--sdk` and `--toolchain` with their value, and the next word is the tool
/// (`xcrun --sdk macosx swift test`). None for `-f/--find` (it prints the tool's path instead of running it), the
/// `--show-*` options (they print), any option the page does not list, or a run that names no tool.
pub(crate) fn xcrun_starts(run: &[String], at: usize) -> Option<usize> {
    let mut next = at + 1;
    loop {
        let word = run.get(next)?.as_str();
        if !word.starts_with('-') {
            return Some(next);
        }
        next += match word {
            _ if FLAGS.contains(&word) => 1,
            _ if VALUED.contains(&word) => 2,
            _ => return None,
        };
    }
}
