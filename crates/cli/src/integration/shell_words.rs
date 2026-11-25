//! The command words of a check that runs a short script, one form per platform: `sh -c` where there is a POSIX
//! shell, `cmd /C` on Windows, which has no `sh` on the limited PATH ccjin runs checks with. A test states both scripts
//! side by side, so each one says the same thing in its own shell.

/// The words that run `unix` with `sh -c`, or on Windows `windows` with `cmd /C`. Each script is one word: Rust
/// quotes a word with spaces as one `"..."` argument, and `cmd /C` strips that one pair of outer quotes, so a cmd
/// script must not quote its own text (`echo speed=100 ops`, not `echo "speed=100 ops"`).
///
/// A check file takes the words as `run = {:?}`: for scripts of printable characters the debug form of a list of
/// strings is a TOML array of basic strings, a backslash and a double quote escaped as TOML escapes them.
pub(crate) fn shell_words(unix: &str, windows: &str) -> Vec<String> {
    let (shell, flag, script) = if cfg!(windows) { ("cmd", "/C", windows) } else { ("sh", "-c", unix) };
    vec![shell.to_owned(), flag.to_owned(), script.to_owned()]
}
