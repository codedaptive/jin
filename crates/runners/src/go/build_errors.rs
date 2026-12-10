use super::after_position::after_position;
use super::transcript::transcript;
use crate::text::RunLog;

/// How many of a failed build's errors are kept: the first ones, which caused the rest.
const KEEP: usize = 5;
/// go's progress lines while it resolves modules, which are not errors.
const PROGRESS: &[&str] =
    &["go: downloading", "go: finding", "go: extracting", "go: found", "go: added", "go: upgraded"];
/// The starts of the line go prints for each package's result, which ends a block of compiler errors.
const PACKAGE_LINES: &[&str] = &["FAIL\t", "ok  \t", "?   \t"];

/// The first errors of a `go test` build that failed, or None when it did not fail, read from its `transcript`
/// so plain and `-json` runs read alike. The build failed when a line is a package line
/// `FAIL\t<pkg> [build failed]` or `FAIL\t<pkg> [setup failed]`, or starts `go: ` and is not one of go's progress
/// lines (`go: downloading`, ...). The errors are the lines under each `# <pkg>` header, up to the next `# `
/// header, package line or blank line, trimmed; else the `go: ` lines; else, for each failed package line, the
/// nearest go position line (`<file>.go:<line>:<col>: ...`) above it since the previous package line; else the
/// failed package lines. The first five are kept. Failing tests are not a failed build. One pass over the log,
/// holding at most five of each kind and one pending position line.
pub(crate) fn build_errors(log: &RunLog<'_>) -> Option<Vec<String>> {
    let (mut compiler, mut go_lines, mut positions, mut failed_packages) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut under_header = false;
    let mut pending = None;
    for line in transcript(log) {
        let line = line.trim_end();
        if failed_package(line) {
            keep(&mut failed_packages, line);
        }
        track_position(line, &mut pending, &mut positions);
        if go_error(line) {
            keep(&mut go_lines, line);
        }
        if line.starts_with("# ") {
            under_header = true;
        } else if line.trim().is_empty() || package_line(line) {
            under_header = false;
        } else if under_header {
            keep(&mut compiler, line.trim());
        }
    }
    if failed_packages.is_empty() && go_lines.is_empty() {
        return None;
    }
    [compiler, go_lines, positions, failed_packages].into_iter().find(|errors| !errors.is_empty())
}

/// Adds `line` to `errors` while fewer than `KEEP` are kept.
fn keep(errors: &mut Vec<String>, line: &str) {
    if errors.len() < KEEP {
        errors.push(line.to_string());
    }
}

/// `FAIL\t<pkg> [build failed]` or `FAIL\t<pkg> [setup failed]`.
fn failed_package(line: &str) -> bool {
    line.starts_with("FAIL\t") && (line.ends_with(" [build failed]") || line.ends_with(" [setup failed]"))
}

/// A `go: ` line that is not progress.
fn go_error(line: &str) -> bool {
    line.starts_with("go: ") && !PROGRESS.iter().any(|start| line.starts_with(start))
}

/// At a package line, keeps the `pending` position line when it is a failed package line and clears it; else takes
/// `line` as the pending position when it is a go position line.
fn track_position(line: &str, pending: &mut Option<String>, positions: &mut Vec<String>) {
    if package_line(line) {
        if let Some(position) = pending.take().filter(|_| failed_package(line)) {
            keep(positions, &position);
        }
    } else if after_position(line).is_some() {
        *pending = Some(line.to_string());
    }
}

/// A line go prints for one package's result.
fn package_line(line: &str) -> bool {
    PACKAGE_LINES.iter().any(|start| line.starts_with(start))
}
