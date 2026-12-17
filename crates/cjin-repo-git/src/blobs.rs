//! Many blobs read with one git process (ruling 83).
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

/// The bytes of each blob of `ids` that the repository at `top` holds, read by one `git cat-file --batch`; an id that
/// is not a blob id, or that git does not hold as a blob, is left out, and so is every id when git cannot be asked.
/// Nothing is started when no id is a blob id.
pub(crate) fn blobs(top: &Path, ids: &[String]) -> BTreeMap<String, Vec<u8>> {
    let mut wanted: Vec<&String> = ids.iter().filter(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_hexdigit())).collect();
    wanted.sort();
    wanted.dedup();
    if wanted.is_empty() {
        return BTreeMap::new();
    }
    let spawned = Command::new("git").arg("-C").arg(top).args(["cat-file", "--batch"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
    let Ok(mut child) = spawned else { return BTreeMap::new() };
    let asked: String = wanted.iter().map(|id| format!("{id}\n")).collect();
    let mut stdin = child.stdin.take();
    let writer = std::thread::spawn(move || {
        if let Some(stdin) = stdin.as_mut() {
            let _ = stdin.write_all(asked.as_bytes());
        }
    });
    let mut out = BTreeMap::new();
    if let Some(stdout) = child.stdout.take() {
        let mut reader = BufReader::new(stdout);
        for id in &wanted {
            let mut header = String::new();
            if reader.read_line(&mut header).unwrap_or(0) == 0 {
                break;
            }
            let parts: Vec<&str> = header.split_whitespace().collect();
            let [_, kind, size] = parts.as_slice() else { continue };
            let Ok(size) = size.parse::<usize>() else { break };
            let mut bytes = vec![0; size + 1];
            if reader.read_exact(&mut bytes).is_err() {
                break;
            }
            bytes.pop();
            if *kind == "blob" {
                out.insert((*id).clone(), bytes);
            }
        }
    }
    let _ = writer.join();
    let _ = child.wait();
    out
}
