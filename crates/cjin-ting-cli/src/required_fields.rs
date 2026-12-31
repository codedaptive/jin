use cjin_ting::NotReady;

pub(crate) fn required_fields(command: &str, fields: &[(&str, bool)], late: &[&str]) -> Result<(), NotReady> {
    let mut missing = Vec::new();
    for &(name, absent) in fields {
        if absent && !late.contains(&name) {
            missing.push(name);
        }
    }
    let mut parts = Vec::new();
    if !late.is_empty() {
        parts.push(format!("did not read in time: {}", late.join(", ")));
    }
    if !missing.is_empty() {
        parts.push(format!("left out: {}", missing.join(", ")));
    }
    if parts.is_empty() {
        return Ok(());
    }
    Err(NotReady::Incomplete(format!("ccting {command} {}", parts.join("; "))))
}
