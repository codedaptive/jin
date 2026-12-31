use std::process::{Command, Stdio};

pub(crate) fn lsof_cwd(pid: Option<i32>) -> Result<String, String> {
    let mut lsof = Command::new("lsof");
    lsof.args(["-n", "-P", "-w", "-d", "cwd", "-Fn"]);
    if let Some(pid) = pid {
        lsof.args(["-a", "-p", &pid.to_string()]);
    }
    let output = lsof
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|e| format!("lsof could not be started: {e}"))?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    if pid.is_none() && text.trim().is_empty() {
        return Err("lsof printed nothing for the process list".to_owned());
    }
    Ok(text)
}
