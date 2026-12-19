use crate::{parse_not_yet::parse_not_yet, CliTing};
use cjin_ting::TingError;
use std::collections::BTreeSet;
use std::time::Instant;

pub(crate) fn checkpoint(ting: &CliTing, window: Option<Instant>, left_out: &BTreeSet<String>) -> Result<Option<TingError>, TingError> {
    let top = ting.top.to_string_lossy();
    let (status, stdout, stderr) = ting.call(&["checkpoint", "--json", &top], None, window)?;
    if let Some(why) = parse_not_yet(&stdout).map_err(TingError::Other)? {
        return Ok(Some(TingError::NotYet { folder: ting.top.clone(), why }));
    }
    if stderr.contains("Ting not initialized in ") {
        return Err(TingError::NoIndex(ting.top.clone()));
    }
    if status.code() == Some(2) {
        return Ok(None);
    }
    let value: serde_json::Value = serde_json::from_str(&stdout)
        .map_err(|_| checkpoint_fault(status, &stdout, &stderr))?;
    Ok(crate::still_behind::still_behind(&value, status.success(), left_out).map(|reasons| {
        TingError::Other(format!(
            "{reasons}; still behind after asking Ting to catch up (ccting sync) for up to {} s",
            ting.catch_up.as_secs()
        ))
    }))
}

fn checkpoint_fault(status: std::process::ExitStatus, stdout: &str, stderr: &str) -> TingError {
    if !status.success() {
        return TingError::Other(format!("{status}: {}", stderr.trim()));
    }
    if stdout.trim().is_empty() {
        return TingError::Other("ccting checkpoint --json answered nothing where JSON was asked".into());
    }
    TingError::Other(format!("ccting checkpoint --json answered plain text where JSON was asked: {}",
        stdout.lines().next().unwrap_or_default().trim()))
}
