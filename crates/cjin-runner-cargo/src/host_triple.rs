use cjin_runner::{run_bounded, tool_fault_lines};

impl super::Cargo<'_> {
    pub(super) fn host_triple(&self, reason: &str) -> Result<String, String> {
        self.cached_host(|| probe(reason))
    }

    fn cached_host(&self, probe: impl FnOnce() -> Result<String, String>) -> Result<String, String> {
        let mut host = self.host.lock().unwrap_or_else(|error| error.into_inner());
        if let Some(host) = &*host {
            return Ok(host.clone());
        }
        Ok(host.insert(probe()?).clone())
    }
}

fn probe(reason: &str) -> Result<String, String> {
    let fault = |cause: &str| tool_fault_lines("rustc", "rustc -vV", cause, "tool-failed");
    let ended = run_bounded(&procio::Cmd { args: vec!["-vV".into()], ..procio::Cmd::new("rustc") })
        .map_err(|cause| if cause.starts_with("4:") { cause } else { fault(&cause) })?;
    let Some(status) = ended.status else { return ended.output("rustc -vV", reason) };
    if status.success() {
        return ended.stdout.lines().find_map(|line| line.strip_prefix("host: "))
            .map(str::to_owned).ok_or_else(|| fault("printed no host: line"));
    }
    let code = status.code().map_or_else(|| status.to_string(), |code| code.to_string());
    let mut cause = format!("exited with {code}");
    if let Some(line) = ended.stderr.lines().rfind(|line| !line.trim().is_empty()) {
        cause.push_str(": ");
        cause.push_str(line);
    }
    Err(fault(&cause))
}

#[cfg(test)]
#[path = "host_triple_tests.rs"]
mod tests;
