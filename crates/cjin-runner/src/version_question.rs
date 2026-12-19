use crate::Ended;
use cjin_cases::ToolFault;

pub fn version_question(
    ended: Result<Ended, String>, tool: &str, asked: &str, root: &str,
) -> Result<String, String> {
    let cause = match ended {
        Err(e) if e.starts_with("4:") || crate::at_bound(&e) || crate::ended_by_stop(&e) => return Err(e),
        Err(e) => e,
        Ok(end) => {
            let Some(status) = end.status else {
                return end.output(asked, "build-timeout");
            };
            if status.success() {
                return Ok(end.stdout + &end.stderr);
            }
            let mut cause = match status.code() {
                Some(code) => format!("exited with {code}"),
                None => status.to_string(),
            };
            if let Some(line) = end.stderr.lines().rfind(|line| !line.trim().is_empty()) {
                cause.push_str(": ");
                cause.push_str(line);
            }
            cause
        }
    };
    let shown = if root.is_empty() { "the top" } else { root };
    Err(ToolFault::new("tool-failed", format!("{asked} run by hand until it answers, then the same command"))
        .error(&format!("{shown}: {tool} could not answer {asked}: {cause}")))
}
