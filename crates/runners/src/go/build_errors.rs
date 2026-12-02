use super::transcript::transcript;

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
/// header, package line or blank line, trimmed; else the `go: ` lines; else the failed package lines. The first
/// five are kept. Failing tests are not a failed build.
pub(crate) fn build_errors(output: &str) -> Option<Vec<String>> {
    let text = transcript(output);
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    let failed_packages: Vec<&str> = lines.iter().copied().filter(|line| failed_package(line)).collect();
    let go_lines: Vec<&str> = lines.iter().copied().filter(|line| go_error(line)).collect();
    if failed_packages.is_empty() && go_lines.is_empty() {
        return None;
    }
    let found = [compiler_errors(&lines), go_lines, failed_packages].into_iter().find(|errors| !errors.is_empty())?;
    Some(found.into_iter().take(KEEP).map(str::to_string).collect())
}

/// `FAIL\t<pkg> [build failed]` or `FAIL\t<pkg> [setup failed]`.
fn failed_package(line: &str) -> bool {
    line.starts_with("FAIL\t") && (line.ends_with(" [build failed]") || line.ends_with(" [setup failed]"))
}

/// A `go: ` line that is not progress.
fn go_error(line: &str) -> bool {
    line.starts_with("go: ") && !PROGRESS.iter().any(|start| line.starts_with(start))
}

/// The lines under each `# <pkg>` header up to the next header, package line or blank line, trimmed.
fn compiler_errors<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    let mut errors = Vec::new();
    let mut under_header = false;
    for line in lines {
        if line.starts_with("# ") {
            under_header = true;
        } else if line.trim().is_empty() || PACKAGE_LINES.iter().any(|start| line.starts_with(start)) {
            under_header = false;
        } else if under_header {
            errors.push(line.trim());
        }
    }
    errors
}
