//! problem_line: one problem as the line plain text shows.
use super::Problem;

/// The problem as `{file}:{line}:{col}  {what}  {fix}`, two spaces between the parts, no newline.
pub fn problem_line(p: &Problem) -> String {
    format!("{}:{}:{}  {}  {}", p.file, p.line, p.col, p.what, p.fix)
}
