//! `top_level_line`: the one line `git rev-parse --show-toplevel` prints, without its line end.

/// `stdout` less exactly one trailing LF and, on Windows only, then one CR, decoded as lossy UTF-8; nothing else is
/// trimmed. git prints the top level unquoted, then LF, so on POSIX a space, CR or LF before that LF is the last byte
/// of the folder's own name, and dropping it would name a folder that does not exist; a Windows path cannot hold a
/// CR, so there it is line end. The fork's `gitTopLevel` (4fdda779 src/extensions/host/fresh/checkpoint.ts:160-175).
pub(crate) fn top_level_line(stdout: &[u8]) -> String {
    let line = stdout.strip_suffix(b"\n").unwrap_or(stdout);
    let line = if cfg!(windows) { line.strip_suffix(b"\r").unwrap_or(line) } else { line };
    String::from_utf8_lossy(line).into_owned()
}
