use crate::Ended;

pub fn version_question(
    ended: Result<Ended, String>, tool: &str, asked: &str, stopped: &str, root: &str, reason: &str,
) -> Result<String, String> {
    let cause = match ended {
        Err(e) if crate::passes_through(&e) => return Err(e),
        Err(e) => e,
        Ok(end) => {
            if end.fault.is_some() {
                return Err(crate::cut_text(stopped));
            }
            let Some(status) = end.status else { return end.output(stopped, reason) };
            if status.success() {
                return Ok(end.stdout + &end.stderr);
            }
            let mut cause = crate::exit_cause::exit_cause(&status);
            if let Some(line) = end.stderr.lines().rfind(|line| !line.trim().is_empty()) {
                cause.push_str(": ");
                cause.push_str(line);
            }
            cause
        }
    };
    let shown = if root.is_empty() { "the top" } else { root };
    Err(crate::tool_fault_lines(tool, asked, &format!("{shown}: {cause}"), "tool-failed"))
}

#[cfg(test)]
#[path = "version_question_tests.rs"]
mod tests;
