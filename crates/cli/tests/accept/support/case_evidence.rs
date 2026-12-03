use std::fs;
use std::path::{Path, PathBuf};

/// Lines kept from the end of each log: enough to hold cargo's own error, short enough for a panic message.
const TAIL_LINES: usize = 30;
/// Characters kept from the end of each log's kept lines, so one long line cannot flood the message.
const TAIL_CHARS: usize = 3000;

/// The tail of every ccjin log in a World: for each `*.log` in a `.jin/logs` folder at any depth under `root`, in
/// path order, a line `== <path relative to root>` then the log's last 30 lines, cut to their last 3000 characters;
/// "" when there is none. A World removes its folder on drop, so for a failing case this is the only place the inner
/// runs' output (cargo's own stdout and stderr among it) is kept. `target` and `.git` folders are not searched, no
/// symlink is followed, and a file that cannot be read is skipped.
///
/// Every line returned, headers included, starts with "| " ("|" for an empty line): the drive's own output, this
/// evidence with it, is read by ccjin's libtest reader, which trims each line, so an inner log's test, summary or
/// binary header lines would otherwise count as the drive's own. A fenced line can never be read as one of them.
pub fn case_evidence(root: &Path) -> String {
    let mut logs = Vec::new();
    find_logs(root, &mut logs);
    logs.sort();
    logs.iter()
        .filter_map(|path| {
            let text = fs::read_to_string(path).ok()?;
            let header = format!("== {}", relative(root, path));
            let kept = tail(&text);
            // split, not lines: lines would drop a kept empty last line.
            let body = kept.split('\n').filter(|_| !kept.is_empty());
            Some(std::iter::once(header.as_str()).chain(body).map(fence).collect::<Vec<_>>().join("\n"))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn fence(line: &str) -> String {
    if line.is_empty() {
        "|".to_string()
    } else {
        format!("| {line}")
    }
}

fn find_logs(dir: &Path, logs: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        let path = entry.path();
        if kind.is_dir() && !matches!(entry.file_name().to_str(), Some("target" | ".git")) {
            find_logs(&path, logs);
        } else if kind.is_file() && is_jin_log(&path) {
            logs.push(path);
        }
    }
}

fn is_jin_log(path: &Path) -> bool {
    let logs = path.parent();
    path.extension().is_some_and(|e| e == "log")
        && logs.and_then(Path::file_name).is_some_and(|n| n == "logs")
        && logs.and_then(Path::parent).and_then(Path::file_name).is_some_and(|n| n == ".jin")
}

fn relative(root: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(root).unwrap_or(path);
    rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

fn tail(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let kept = lines[lines.len().saturating_sub(TAIL_LINES)..].join("\n");
    let extra = kept.chars().count().saturating_sub(TAIL_CHARS);
    kept.chars().skip(extra).collect()
}
