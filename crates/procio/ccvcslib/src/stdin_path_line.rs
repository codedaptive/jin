//! `stdin_path_line`: one path framed as a line for `git hash-object --stdin-paths`.

/// `path` C-quoted, then LF: `"`, each byte (`"` and `\` preceded by `\`; a byte below 0x20 or 0x7F as `\` and
/// three octal digits; any other byte, UTF-8 included, as it is), `"`. hash-object unquotes a line that begins
/// with `"`, so every name round-trips, even one with a leading `"`, a CR or an LF, which a bare line would mangle.
/// The fork's `stdinPathLine` (4fdda779 src/extensions/host/fresh/checkpoint.ts:123-133).
pub(crate) fn stdin_path_line(path: &[u8]) -> Vec<u8> {
    let mut line = vec![b'"'];
    for &byte in path {
        match byte {
            b'"' | b'\\' => line.extend([b'\\', byte]),
            0..=0x1f | 0x7f => line.extend(format!("\\{byte:03o}").bytes()),
            _ => line.push(byte),
        }
    }
    line.extend([b'"', b'\n']);
    line
}
